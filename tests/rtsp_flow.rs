//! ANNOUNCE → SETUP → RECORD の状態遷移スモークテスト。

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use rs_sp_display_stream::rtsp;

const SAMPLE_SDP: &str = r#"v=0
o=test 1 0 IN IP4 127.0.0.1
s=test
t=0 0
m=audio 0 RTP/AVP 96
a=rtpmap:96 AppleLossless
"#;

async fn read_one_response(stream: &mut tokio::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 256];
    loop {
        let n = stream.read(&mut tmp).await.unwrap();
        assert!(n > 0, "応答が途中で切れました");
        buf.extend_from_slice(&tmp[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
        assert!(buf.len() < 8192, "応答が大きすぎます");
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn extract_session_id(resp: &str) -> String {
    for line in resp.lines() {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("session:") {
            let v = line.split_once(':').unwrap().1.trim();
            return v.split(';').next().unwrap().trim().to_string();
        }
    }
    panic!("Session ヘッダが見つかりません: {resp:?}");
}

#[tokio::test]
async fn announce_setup_record_sequence() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move { rtsp::run(listener).await });

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();

    stream
        .write_all(b"OPTIONS * RTSP/1.0\r\nCSeq: 0\r\n\r\n")
        .await
        .unwrap();
    let r0 = read_one_response(&mut stream).await;
    assert!(r0.contains("200"), "{r0}");

    let body = SAMPLE_SDP.as_bytes();
    let announce = format!(
        "ANNOUNCE rtsp://127.0.0.1/stream RTSP/1.0\r\n\
         CSeq: 1\r\n\
         Content-Type: application/sdp\r\n\
         Content-Length: {}\r\n\
         \r\n",
        body.len()
    );
    stream.write_all(announce.as_bytes()).await.unwrap();
    stream.write_all(body).await.unwrap();
    let r1 = read_one_response(&mut stream).await;
    assert!(r1.contains("200"), "{r1}");

    stream
        .write_all(
            b"SETUP rtsp://127.0.0.1/stream RTSP/1.0\r\n\
              CSeq: 2\r\n\
              Transport: RTP/AVP/UDP;unicast;mode=record;client_port=6000-6001\r\n\
              \r\n",
        )
        .await
        .unwrap();
    let r2 = read_one_response(&mut stream).await;
    assert!(r2.contains("200"), "{r2}");
    assert!(r2.to_ascii_lowercase().contains("transport:"), "{r2}");
    let sid = extract_session_id(&r2);

    let record = format!(
        "RECORD rtsp://127.0.0.1/stream RTSP/1.0\r\n\
         CSeq: 3\r\n\
         Session: {sid}\r\n\
         \r\n"
    );
    stream.write_all(record.as_bytes()).await.unwrap();
    let r3 = read_one_response(&mut stream).await;
    assert!(r3.contains("200"), "{r3}");

    server.abort();
}
