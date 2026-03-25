use anyhow::Result;
use rs_sp_display_stream::discovery;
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

    let registration =
        discovery::register_airplay_service(&device_name, discovery::DEFAULT_RTSP_PORT).await?;
    info!(
        fullname = %registration.fullname(),
        "Ctrl+C で終了するまで mDNS 公開を維持します"
    );

    // Phase 2: RTSP サーバー起動
    // Phase 3: オーディオパイプライン構築

    tokio::signal::ctrl_c().await?;
    info!("終了します");
    Ok(())
}
