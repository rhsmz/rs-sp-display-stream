//! `SETUP` の `Transport` ヘッダ（RTP/AVP/UDP）の解釈と応答行の生成。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientPorts {
    pub rtp: u16,
    pub rtcp: u16,
}

#[derive(Debug, thiserror::Error)]
pub enum TransportParseError {
    #[error("client_port が見つかりません")]
    MissingClientPort,
    #[error("TCP interleaved のみで UDP ポートがありません")]
    TcpInterleavedOnly,
    #[error("ポートの数値が不正です")]
    BadPort,
}

/// クライアントの `Transport` から `client_port` を読み取る。
///
/// `RTP/AVP/UDP;unicast;mode=record;client_port=6000-6001` 形式を想定。
/// `interleaved` のみの場合は [`TransportParseError::TcpInterleavedOnly`]。
pub fn parse_client_transport(header: &str) -> Result<ClientPorts, TransportParseError> {
    let lower = header.to_ascii_lowercase();
    let has_interleaved = lower.contains("interleaved");

    let mut ports = None;
    for part in header.split(';') {
        let part = part.trim();
        let Some((key, val)) = part.split_once('=') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("client_port") {
            continue;
        }
        let val = val.trim();
        ports = Some(parse_port_pair(val)?);
        break;
    }

    match ports {
        Some(p) => Ok(p),
        None if has_interleaved => Err(TransportParseError::TcpInterleavedOnly),
        None => Err(TransportParseError::MissingClientPort),
    }
}

fn parse_port_pair(val: &str) -> Result<ClientPorts, TransportParseError> {
    if let Some((a, b)) = val.split_once('-') {
        let rtp: u16 = a.trim().parse().map_err(|_| TransportParseError::BadPort)?;
        let rtcp: u16 = b.trim().parse().map_err(|_| TransportParseError::BadPort)?;
        Ok(ClientPorts { rtp, rtcp })
    } else {
        let rtp: u16 = val.parse().map_err(|_| TransportParseError::BadPort)?;
        Ok(ClientPorts {
            rtp,
            rtcp: rtp.checked_add(1).ok_or(TransportParseError::BadPort)?,
        })
    }
}

/// サーバが返す `Transport` 行（UDP ユニキャスト・`mode=record`）。
#[must_use]
pub fn build_server_transport(client: ClientPorts, server: ClientPorts) -> String {
    format!(
        "RTP/AVP/UDP;unicast;mode=record;client_port={}-{};server_port={}-{}",
        client.rtp, client.rtcp, server.rtp, server.rtcp
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_typical_airplay_transport() {
        let h = "RTP/AVP/UDP;unicast;mode=record;client_port=6000-6001";
        let c = parse_client_transport(h).unwrap();
        assert_eq!(
            c,
            ClientPorts {
                rtp: 6000,
                rtcp: 6001
            }
        );
        let line = build_server_transport(
            c,
            ClientPorts {
                rtp: 7000,
                rtcp: 7001,
            },
        );
        assert!(line.contains("server_port=7000-7001"));
    }
}
