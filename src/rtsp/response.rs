//! RTSP 応答の組み立て。
//!
//! RAOP クライアントは `CSeq` のエコーと `Server` 識別子を期待することが多い。

/// AirTunes 互換のサーバ文字列（TXT の `vs` と整合させる場合あり）。
pub const SERVER_PRODUCT: &str = "AirTunes/130.14";

/// `OPTIONS` に対して返す `Public` 一覧（RAOP でよく使われるメソッド）。
pub const PUBLIC_METHODS: &str = "ANNOUNCE, SETUP, RECORD, PAUSE, FLUSH, TEARDOWN, OPTIONS, SET_PARAMETER, GET_PARAMETER, POST, GET";

/// RTSP/1.0 応答をバイト列にエンコードする。
#[must_use]
pub fn build_response(code: u16, reason: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(format!("RTSP/1.0 {code} {reason}\r\n").as_bytes());
    for (k, v) in headers {
        out.extend_from_slice(format!("{k}: {v}\r\n").as_bytes());
    }
    if !body.is_empty() {
        out.extend_from_slice(format!("Content-Length: {}\r\n", body.len()).as_bytes());
    }
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(body);
    out
}

/// `OPTIONS *` 用の 200 応答。
#[must_use]
pub fn options_ok(cseq: Option<&str>) -> Vec<u8> {
    let mut headers: Vec<(&str, &str)> = Vec::new();
    if let Some(v) = cseq {
        headers.push(("CSeq", v));
    }
    headers.push(("Server", SERVER_PRODUCT));
    headers.push(("Public", PUBLIC_METHODS));
    build_response(200, "OK", &headers, &[])
}

/// 構文エラー等に対する 400。
#[must_use]
pub fn bad_request(cseq: Option<&str>) -> Vec<u8> {
    let mut headers: Vec<(&str, &str)> = vec![("Server", SERVER_PRODUCT)];
    if let Some(v) = cseq {
        headers.push(("CSeq", v));
    }
    build_response(400, "Bad Request", &headers, &[])
}

/// 未実装メソッド用 501。
#[must_use]
pub fn not_implemented(cseq: Option<&str>, method: &str) -> Vec<u8> {
    let mut headers: Vec<(&str, &str)> = vec![("Server", SERVER_PRODUCT)];
    if let Some(v) = cseq {
        headers.push(("CSeq", v));
    }
    let body = format!("RTSP method '{method}' is not implemented.");
    build_response(501, "Not Implemented", &headers, body.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_contains_public_and_cseq() {
        let b = options_ok(Some("3"));
        let s = String::from_utf8(b).unwrap();
        assert!(s.starts_with("RTSP/1.0 200 OK\r\n"));
        assert!(s.contains("CSeq: 3\r\n"));
        assert!(s.contains("Public:"));
        assert!(s.contains("OPTIONS"));
    }
}
