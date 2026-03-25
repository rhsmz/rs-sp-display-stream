//! 接続単位の RTSP 状態遷移（ANNOUNCE → SETUP → RECORD 等）。

use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::net::UdpSocket;
use tracing::{debug, info, warn};

use super::request::RtspRequest;
use super::response;
use super::sdp;
use super::transport;

static SESSION_COUNTER: AtomicU64 = AtomicU64::new(1);

/// RTP/RTCP 用にバインド済みの UDP と RTSP セッション ID。
pub struct StreamingSession {
    pub id: String,
    pub rtp: UdpSocket,
    pub rtcp: UdpSocket,
}

enum Phase {
    Init,
    Announced {
        sdp: sdp::SdpSession,
    },
    Streaming {
        sdp: sdp::SdpSession,
        stream: StreamingSession,
    },
}

/// 1 TCP 接続あたりの RAOP 状態。
pub struct ClientRtspState {
    phase: Phase,
}

impl ClientRtspState {
    #[must_use]
    pub fn new() -> Self {
        Self { phase: Phase::Init }
    }

    pub async fn dispatch(&mut self, req: RtspRequest) -> Vec<u8> {
        match req.method.as_str() {
            "OPTIONS" => response::options_ok(req.cseq()),
            "ANNOUNCE" => self.handle_announce(req),
            "SETUP" => self.handle_setup(req).await,
            "RECORD" => self.handle_record(req),
            "PAUSE" => self.handle_pause(req),
            "FLUSH" => self.handle_flush(req),
            "TEARDOWN" => self.handle_teardown(req),
            "SET_PARAMETER" => self.handle_set_parameter(req),
            "GET_PARAMETER" => self.handle_get_parameter(req),
            _ => response::not_implemented(req.cseq(), &req.method),
        }
    }

    fn handle_announce(&mut self, req: RtspRequest) -> Vec<u8> {
        let text = match std::str::from_utf8(&req.body) {
            Ok(t) => t,
            Err(_) => return response::bad_request(req.cseq()),
        };
        match sdp::parse_sdp(text) {
            Ok(parsed) => {
                debug!(rtpmap = ?parsed.audio.rtpmap, "ANNOUNCE: SDP を受理");
                self.phase = Phase::Announced { sdp: parsed };
                response::announce_ok(req.cseq())
            }
            Err(e) => {
                warn!(error = %e, "ANNOUNCE: SDP パース失敗");
                response::bad_request(req.cseq())
            }
        }
    }

    async fn handle_setup(&mut self, req: RtspRequest) -> Vec<u8> {
        let sdp_session = match std::mem::replace(&mut self.phase, Phase::Init) {
            Phase::Announced { sdp } => sdp,
            Phase::Streaming { sdp, stream } => {
                self.phase = Phase::Streaming { sdp, stream };
                return response::method_not_valid_in_state(req.cseq());
            }
            p @ Phase::Init => {
                self.phase = p;
                return response::method_not_valid_in_state(req.cseq());
            }
        };

        let transport_hdr = match req.transport() {
            Some(t) => t,
            None => {
                self.phase = Phase::Announced { sdp: sdp_session };
                return response::bad_request(req.cseq());
            }
        };

        let client_ports = match transport::parse_client_transport(transport_hdr) {
            Ok(p) => p,
            Err(transport::TransportParseError::TcpInterleavedOnly) => {
                self.phase = Phase::Announced { sdp: sdp_session };
                return response::unsupported_transport(req.cseq());
            }
            Err(_) => {
                self.phase = Phase::Announced { sdp: sdp_session };
                return response::bad_request(req.cseq());
            }
        };

        let rtp = match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await {
            Ok(s) => s,
            Err(e) => {
                warn!(error = %e, "RTP の UDP バインド失敗");
                self.phase = Phase::Announced { sdp: sdp_session };
                return response::server_error(req.cseq());
            }
        };
        let rtcp = match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await {
            Ok(s) => s,
            Err(e) => {
                warn!(error = %e, "RTCP の UDP バインド失敗");
                self.phase = Phase::Announced { sdp: sdp_session };
                return response::server_error(req.cseq());
            }
        };

        let server_rtp = match rtp.local_addr() {
            Ok(a) => a.port(),
            Err(e) => {
                warn!(error = %e, "RTP ローカルアドレス取得失敗");
                self.phase = Phase::Announced { sdp: sdp_session };
                return response::server_error(req.cseq());
            }
        };
        let server_rtcp = match rtcp.local_addr() {
            Ok(a) => a.port(),
            Err(e) => {
                warn!(error = %e, "RTCP ローカルアドレス取得失敗");
                self.phase = Phase::Announced { sdp: sdp_session };
                return response::server_error(req.cseq());
            }
        };

        let server_ports = transport::ClientPorts {
            rtp: server_rtp,
            rtcp: server_rtcp,
        };

        let id = SESSION_COUNTER.fetch_add(1, Ordering::Relaxed).to_string();
        let transport_reply = transport::build_server_transport(client_ports, server_ports);

        info!(
            session = %id,
            rtp_port = server_rtp,
            rtcp_port = server_rtcp,
            "SETUP: UDP トランスポートを割り当てました"
        );

        self.phase = Phase::Streaming {
            sdp: sdp_session,
            stream: StreamingSession {
                id: id.clone(),
                rtp,
                rtcp,
            },
        };

        response::setup_ok(req.cseq(), &id, &transport_reply)
    }

    fn handle_record(&self, req: RtspRequest) -> Vec<u8> {
        self.require_streaming(&req)
            .map(|s| response::session_state_ok(req.cseq(), &s.id))
            .unwrap_or_else(|v| v)
    }

    fn handle_pause(&self, req: RtspRequest) -> Vec<u8> {
        self.require_streaming(&req)
            .map(|s| response::session_state_ok(req.cseq(), &s.id))
            .unwrap_or_else(|v| v)
    }

    fn handle_flush(&self, req: RtspRequest) -> Vec<u8> {
        self.require_streaming(&req)
            .map(|s| response::session_state_ok(req.cseq(), &s.id))
            .unwrap_or_else(|v| v)
    }

    fn handle_set_parameter(&self, req: RtspRequest) -> Vec<u8> {
        self.require_streaming(&req)
            .map(|s| response::session_state_ok(req.cseq(), &s.id))
            .unwrap_or_else(|v| v)
    }

    fn handle_get_parameter(&self, req: RtspRequest) -> Vec<u8> {
        self.require_streaming(&req)
            .map(|s| response::session_state_ok(req.cseq(), &s.id))
            .unwrap_or_else(|v| v)
    }

    fn handle_teardown(&mut self, req: RtspRequest) -> Vec<u8> {
        let old = std::mem::replace(&mut self.phase, Phase::Init);
        match old {
            Phase::Init | Phase::Announced { .. } => response::teardown_ok(req.cseq()),
            Phase::Streaming { sdp, stream } => {
                if req.session_id() != Some(stream.id.as_str()) {
                    self.phase = Phase::Streaming { sdp, stream };
                    return response::session_not_found(req.cseq());
                }
                response::teardown_ok(req.cseq())
            }
        }
    }

    fn require_streaming(&self, req: &RtspRequest) -> Result<&StreamingSession, Vec<u8>> {
        let Phase::Streaming { stream, .. } = &self.phase else {
            return Err(response::method_not_valid_in_state(req.cseq()));
        };
        if req.session_id() != Some(stream.id.as_str()) {
            return Err(response::session_not_found(req.cseq()));
        }
        Ok(stream)
    }
}

impl Default for ClientRtspState {
    fn default() -> Self {
        Self::new()
    }
}
