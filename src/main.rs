use anyhow::Result;
use tracing::info;

mod discovery;

#[tokio::main]
async fn main() -> Result<()> {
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

    // Phase 1: mDNS サービス公開
    // discovery::register_airplay_service("MyAirPlay", discovery::DEFAULT_RTSP_PORT).await?;

    // Phase 2: RTSP サーバー起動
    // Phase 3: オーディオパイプライン構築

    info!("終了します");
    Ok(())
}
