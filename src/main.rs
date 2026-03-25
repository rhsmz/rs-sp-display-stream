use std::net::SocketAddr;

use anyhow::Result;
use rs_sp_display_stream::{discovery, rtsp};
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    info!("rs-sp-display-stream を起動しています...");
    info!(
        "AirPlay レシーバーの初期化中 (RTSP port: {})...",
        discovery::DEFAULT_RTSP_PORT
    );
    info!("サービスタイプ: {}", discovery::RAOP_SERVICE_TYPE);

    let device_name =
        std::env::var("RS_SP_DEVICE_NAME").unwrap_or_else(|_| "rs-sp-display-stream".to_string());

    let rtsp_port = discovery::DEFAULT_RTSP_PORT;
    let rtsp_addr = SocketAddr::from(([0, 0, 0, 0], rtsp_port));
    let rtsp_listener = TcpListener::bind(rtsp_addr).await?;
    let rtsp_bound = rtsp_listener.local_addr()?;
    info!(addr = %rtsp_bound, "RTSP ソケットのバインドが完了しました");

    let rtsp_task = tokio::spawn(async move {
        if let Err(e) = rtsp::run(rtsp_listener).await {
            tracing::error!(error = %e, "RTSP リスナーが異常終了しました");
        }
    });

    let registration = discovery::register_airplay_service(&device_name, rtsp_port).await?;
    info!(
        fullname = %registration.fullname(),
        "Ctrl+C で終了するまで mDNS と RTSP を維持します"
    );

    // Phase 3: オーディオパイプライン構築

    tokio::signal::ctrl_c().await?;
    info!("終了します");
    rtsp_task.abort();
    Ok(())
}
