//! RTSP (RAOP / AirTunes) 制御モジュール。
//!
//! # 仕様参照
//!
//! - [RFC 2326 — Real Time Streaming Protocol](https://datatracker.ietf.org/doc/html/rfc2326)
//! - AirPlay の RTSP 拡張・メソッド一覧: [Unofficial AirPlay Specification](https://openairplay.github.io/airplay-spec/)
//!
//! Phase 2 では TCP 受信、リクエスト構文解析、`OPTIONS` 応答および未実装メソッドの 501 を提供する。

pub mod request;
pub mod response;

mod server;

pub use request::{
    MAX_BODY_BYTES, MAX_HEADER_SECTION_BYTES, ParseError, RtspRequest, read_rtsp_request,
    write_all_flush,
};
pub use response::{
    PUBLIC_METHODS, SERVER_PRODUCT, bad_request, build_response, not_implemented, options_ok,
};
pub use server::{run, serve};
