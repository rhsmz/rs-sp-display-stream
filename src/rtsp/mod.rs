//! RTSP (RAOP / AirTunes) 制御モジュール。
//!
//! # 仕様参照
//!
//! - [RFC 2326 — Real Time Streaming Protocol](https://datatracker.ietf.org/doc/html/rfc2326)
//! - AirPlay の RTSP 拡張・メソッド一覧: [Unofficial AirPlay Specification](https://openairplay.github.io/airplay-spec/)
//!
//! Phase 2 では TCP 受信、リクエスト構文解析、`OPTIONS` / `ANNOUNCE`(SDP) / `SETUP`(UDP) /
//! `RECORD` 等の基本応答、および接続単位のセッション状態を提供する。

pub mod handler;
pub mod request;
pub mod response;
pub mod sdp;
pub mod transport;

mod server;

pub use request::{
    MAX_BODY_BYTES, MAX_HEADER_SECTION_BYTES, ParseError, RtspRequest, read_rtsp_request,
    write_all_flush,
};
pub use response::{
    PUBLIC_METHODS, SERVER_PRODUCT, announce_ok, bad_request, build_response,
    method_not_valid_in_state, not_implemented, options_ok, server_error, session_not_found,
    session_state_ok, setup_ok, teardown_ok, unsupported_transport,
};
pub use sdp::{AudioMedia, SdpParseError, SdpSession, parse_sdp};
pub use server::{run, serve};
pub use transport::{
    ClientPorts, TransportParseError, build_server_transport, parse_client_transport,
};
