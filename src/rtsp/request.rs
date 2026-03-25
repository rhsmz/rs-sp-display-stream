//! RTSP リクエストの構文解析。
//!
//! [RFC 2326](https://datatracker.ietf.org/doc/html/rfc2326) のリクエスト行・ヘッダ形式に従う。
//! RAOP (AirTunes) は本文を伴うメソッド（`ANNOUNCE` の SDP 等）があるため、`Content-Length` に応じて本文を読み取る。

use std::collections::HashMap;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tracing::debug;

/// 1 リクエスト分の先頭行・ヘッダ・本文（あれば）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtspRequest {
    pub method: String,
    pub uri: String,
    pub version: String,
    /// キーは小文字に正規化
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl RtspRequest {
    /// `CSeq` ヘッダの値（なければ `None`）。
    #[must_use]
    pub fn cseq(&self) -> Option<&str> {
        self.headers.get("cseq").map(String::as_str)
    }

    /// `Session` ヘッダの ID 部分（`;timeout=...` の前まで）。
    #[must_use]
    pub fn session_id(&self) -> Option<&str> {
        self.headers
            .get("session")
            .and_then(|v| v.split(';').next().map(str::trim))
    }

    /// `Transport` ヘッダ全文。
    #[must_use]
    pub fn transport(&self) -> Option<&str> {
        self.headers.get("transport").map(String::as_str)
    }
}

/// 先頭行・ヘッダの合計サイズ上限（バイト）。超過時は拒否する。
pub const MAX_HEADER_SECTION_BYTES: usize = 16 * 1024;

/// 本文の上限（バイト）。Phase 2 初期は SDP 程度を想定。
pub const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("リクエスト先頭行が UTF-8 として解釈できない")]
    Utf8(#[from] std::str::Utf8Error),
    #[error("リクエスト先頭行の形式が不正")]
    BadRequestLine,
    #[error("ヘッダ行の形式が不正: {0}")]
    BadHeaderLine(String),
    #[error("Content-Length が数値として解釈できない")]
    BadContentLength,
    #[error("Content-Length が上限を超過 ({got} > {max})")]
    ContentLengthTooLarge { got: usize, max: usize },
}

/// ヘッダ終端まで読み取り、`Content-Length` があれば続けて本文を読む。
pub async fn read_rtsp_request<R>(
    reader: &mut R,
) -> std::io::Result<Result<RtspRequest, ParseError>>
where
    R: AsyncRead + Unpin,
{
    let (header_bytes, mut remainder) =
        read_until_double_crlf(reader, MAX_HEADER_SECTION_BYTES).await?;
    let header_text = match std::str::from_utf8(&header_bytes) {
        Ok(t) => t,
        Err(e) => return Ok(Err(e.into())),
    };

    let mut req = match parse_header_section(header_text) {
        Ok(r) => r,
        Err(e) => return Ok(Err(e)),
    };

    let len = match content_length(&req.headers) {
        Ok(n) => n,
        Err(e) => return Ok(Err(e)),
    };
    if len > MAX_BODY_BYTES {
        return Ok(Err(ParseError::ContentLengthTooLarge {
            got: len,
            max: MAX_BODY_BYTES,
        }));
    }

    let mut body = vec![0u8; len];
    if len > 0 {
        let take = remainder.len().min(len);
        body[..take].copy_from_slice(&remainder[..take]);
        remainder.drain(..take);
        if take < len {
            reader.read_exact(&mut body[take..]).await?;
        }
        if !remainder.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "本文の直後に余分なバイトが続いています",
            ));
        }
    }

    debug!(
        method = %req.method,
        uri = %req.uri,
        body_len = body.len(),
        "RTSP リクエストを読み取りました"
    );

    if len == 0 && !remainder.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "ヘッダ直後に本文なしで余分なバイトがあります（パイプライン未対応）",
        ));
    }

    req.body = body;
    Ok(Ok(req))
}

/// ヘッダ終端までのバイト列と、その直後に同じ読み取りで得られた余り（次の本文の先頭など）。
async fn read_until_double_crlf<R>(
    reader: &mut R,
    max: usize,
) -> std::io::Result<(Vec<u8>, Vec<u8>)>
where
    R: AsyncRead + Unpin,
{
    let mut buf = Vec::new();
    let mut chunk = [0u8; 512];
    loop {
        if buf.len() > max {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "RTSP ヘッダが大きすぎます",
            ));
        }
        let n = reader.read(&mut chunk).await?;
        if n == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "RTSP ヘッダの途中で接続が閉じました",
            ));
        }
        buf.extend_from_slice(&chunk[..n]);
        if find_double_crlf(&buf).is_some() {
            break;
        }
    }

    let end = find_double_crlf(&buf).expect("just found");
    let after = buf.split_off(end + 4);
    Ok((buf, after))
}

fn find_double_crlf(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_header_section(text: &str) -> Result<RtspRequest, ParseError> {
    let mut lines = text.split("\r\n");
    let start = lines.next().ok_or(ParseError::BadRequestLine)?;
    let mut sp = start.split_whitespace();
    let method = sp.next().ok_or(ParseError::BadRequestLine)?.to_string();
    let uri = sp.next().ok_or(ParseError::BadRequestLine)?.to_string();
    let version = sp.next().ok_or(ParseError::BadRequestLine)?.to_string();

    let mut headers = HashMap::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err(ParseError::BadHeaderLine(line.to_string()));
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim().to_string();
        headers.insert(name, value);
    }

    Ok(RtspRequest {
        method,
        uri,
        version,
        headers,
        body: Vec::new(),
    })
}

fn content_length(headers: &HashMap<String, String>) -> Result<usize, ParseError> {
    let Some(raw) = headers.get("content-length") else {
        return Ok(0);
    };
    raw.trim()
        .parse::<usize>()
        .map_err(|_| ParseError::BadContentLength)
}

/// ストリームに生の RTSP 応答を書き込む。
pub async fn write_all_flush<W>(writer: &mut W, data: &[u8]) -> std::io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    writer.write_all(data).await?;
    writer.flush().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_options_star() {
        let text = "OPTIONS * RTSP/1.0\r\nCSeq: 0\r\nUser-Agent: Test\r\n\r\n";
        let r = parse_header_section(text).unwrap();
        assert_eq!(r.method, "OPTIONS");
        assert_eq!(r.uri, "*");
        assert_eq!(r.version, "RTSP/1.0");
        assert_eq!(r.headers.get("cseq").map(String::as_str), Some("0"));
        assert_eq!(
            r.headers.get("user-agent").map(String::as_str),
            Some("Test")
        );
    }

    #[test]
    fn content_length_parsed() {
        let mut h = HashMap::new();
        h.insert("content-length".into(), " 12 ".into());
        assert_eq!(content_length(&h).unwrap(), 12);
    }
}
