//! RAOP / RTSP `ANNOUNCE` で送られる [SDP](https://datatracker.ietf.org/doc/html/rfc4566) の最小パース。
//!
//! オーディオメディア行と `rtpmap` を抽出し、ストリーム種別の判定に使う。

use std::collections::HashMap;

/// パース済み SDP（オーディオに関する情報中心）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SdpSession {
    pub version: u32,
    pub session_name: Option<String>,
    pub audio: AudioMedia,
}

/// `m=audio` 行と、そのブロック内の `a=rtpmap`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioMedia {
    /// `m=audio` のポート（0 は「任意」指定の例が多い）
    pub port: u16,
    pub protocol: String,
    pub payload_types: Vec<u8>,
    /// ペイロード型 → エンコーディング名（例: `AppleLossless`, `L16`）
    pub rtpmap: HashMap<u8, String>,
}

#[derive(Debug, thiserror::Error)]
pub enum SdpParseError {
    #[error("v= 行が無いか不正です")]
    MissingOrBadVersion,
    #[error("m=audio 行が見つかりません")]
    MissingAudio,
    #[error("m=audio 行の形式が不正です: {0}")]
    BadAudioLine(String),
    #[error("a=rtpmap の形式が不正です: {0}")]
    BadRtpMap(String),
}

/// SDP テキストをパースする。
pub fn parse_sdp(text: &str) -> Result<SdpSession, SdpParseError> {
    let mut version = None;
    let mut session_name = None;
    let mut audio: Option<AudioMedia> = None;
    let mut in_audio_block = false;

    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        if line.starts_with("m=audio ") {
            in_audio_block = true;
            audio = Some(parse_m_audio(line)?);
            continue;
        }
        if line.starts_with("m=") {
            in_audio_block = false;
            continue;
        }
        if line.starts_with("v=") {
            let v = line
                .strip_prefix("v=")
                .and_then(|s| s.parse().ok())
                .ok_or(SdpParseError::MissingOrBadVersion)?;
            version = Some(v);
            continue;
        }
        if line.starts_with("s=") {
            session_name = Some(line.strip_prefix("s=").unwrap_or("").to_string());
            continue;
        }
        if in_audio_block {
            if let Some(a) = audio.as_mut() {
                if let Some(rest) = line.strip_prefix("a=rtpmap:") {
                    let (pt, enc) = parse_rtpmap_line(rest)?;
                    a.rtpmap.insert(pt, enc);
                }
            }
        }
    }

    let version = version.ok_or(SdpParseError::MissingOrBadVersion)?;
    let audio = audio.ok_or(SdpParseError::MissingAudio)?;

    Ok(SdpSession {
        version,
        session_name,
        audio,
    })
}

fn parse_m_audio(line: &str) -> Result<AudioMedia, SdpParseError> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(SdpParseError::BadAudioLine(line.to_string()));
    }
    if parts[0] != "m=audio" {
        return Err(SdpParseError::BadAudioLine(line.to_string()));
    }
    let port: u16 = parts[1]
        .parse()
        .map_err(|_| SdpParseError::BadAudioLine(line.to_string()))?;
    let protocol = parts[2].to_string();
    let mut payload_types = Vec::new();
    for p in parts.iter().skip(3) {
        let Ok(pt) = p.parse::<u8>() else {
            continue;
        };
        payload_types.push(pt);
    }
    if payload_types.is_empty() {
        return Err(SdpParseError::BadAudioLine(line.to_string()));
    }
    Ok(AudioMedia {
        port,
        protocol,
        payload_types,
        rtpmap: HashMap::new(),
    })
}

fn parse_rtpmap_line(rest: &str) -> Result<(u8, String), SdpParseError> {
    let (pt_str, enc_part) = rest
        .split_once(' ')
        .ok_or_else(|| SdpParseError::BadRtpMap(rest.to_string()))?;
    let pt: u8 = pt_str
        .trim()
        .parse()
        .map_err(|_| SdpParseError::BadRtpMap(rest.to_string()))?;
    let enc_name = enc_part
        .split('/')
        .next()
        .unwrap_or(enc_part)
        .trim()
        .to_string();
    Ok((pt, enc_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"v=0
o=iTunes 3673439927 0 IN IP4 127.0.0.1
s=cstream
c=IN IP4 192.168.1.100
t=0 0
m=audio 0 RTP/AVP 96
a=rtpmap:96 AppleLossless
a=fmtp:96 352 0 16 40 10 14 2 255 0 0 44100
"#;

    #[test]
    fn parse_sample_raop_sdp() {
        let s = parse_sdp(SAMPLE).unwrap();
        assert_eq!(s.version, 0);
        assert_eq!(s.session_name.as_deref(), Some("cstream"));
        assert_eq!(s.audio.port, 0);
        assert!(s.audio.protocol.contains("RTP/AVP"));
        assert!(s.audio.payload_types.contains(&96));
        assert_eq!(
            s.audio.rtpmap.get(&96).map(String::as_str),
            Some("AppleLossless")
        );
    }
}
