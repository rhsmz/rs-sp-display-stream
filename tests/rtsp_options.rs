//! RTSP `OPTIONS` のスモークテスト。

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use rs_sp_display_stream::rtsp;

#[tokio::test]
async fn options_returns_200_with_public() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    let server = tokio::spawn(async move { rtsp::run(listener).await });

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    stream
        .write_all(b"OPTIONS * RTSP/1.0\r\nCSeq: 42\r\n\r\n")
        .await
        .unwrap();

    let mut buf = vec![0u8; 1024];
    let n = stream.read(&mut buf).await.unwrap();
    let text = String::from_utf8_lossy(&buf[..n]);
    assert!(text.contains("RTSP/1.0 200"), "応答: {text:?}");
    assert!(text.contains("CSeq: 42"), "応答: {text:?}");
    assert!(text.contains("Public:"), "応答: {text:?}");

    server.abort();
}
