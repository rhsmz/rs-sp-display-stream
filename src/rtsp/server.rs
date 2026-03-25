//! Tokio ベースの RTSP TCP サーバー。

use std::net::SocketAddr;

use tokio::net::{TcpListener, TcpStream};
use tracing::{info, warn};

use super::request::{read_rtsp_request, write_all_flush};
use super::response;

/// 既にバインド済みの [`TcpListener`] で接続を受け付ける（終了しない）。
///
/// mDNS でポートを広告する前に、呼び出し側で `TcpListener::bind` を完了させること。
pub async fn run(listener: TcpListener) -> std::io::Result<()> {
    let addr = listener.local_addr()?;
    info!(%addr, "RTSP (RAOP) で接続待ちを開始しました");

    loop {
        let (stream, peer) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_client(stream, peer).await {
                warn!(%peer, error = %e, "RTSP クライアント処理が I/O エラーで終了");
            }
        });
    }
}

/// `0.0.0.0:port` にバインドしてから [`run`] する。
pub async fn serve(port: u16) -> std::io::Result<()> {
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await?;
    run(listener).await
}

async fn handle_client(mut stream: TcpStream, peer: SocketAddr) -> std::io::Result<()> {
    loop {
        match read_rtsp_request(&mut stream).await {
            Ok(Ok(req)) => {
                let resp = match req.method.as_str() {
                    "OPTIONS" => response::options_ok(req.cseq()),
                    _ => response::not_implemented(req.cseq(), &req.method),
                };
                write_all_flush(&mut stream, &resp).await?;
            }
            Ok(Err(e)) => {
                warn!(%peer, error = %e, "RTSP リクエストの構文が不正です");
                let resp = response::bad_request(None);
                let _ = write_all_flush(&mut stream, &resp).await;
                break;
            }
            Err(e) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    break;
                }
                return Err(e);
            }
        }
    }
    Ok(())
}
