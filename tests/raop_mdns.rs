//! LAN 上のマルチキャストが有効な環境・実機クライアント向けの手動検証用。
//!
//! ```text
//! cargo test --test raop_mdns -- --ignored --nocapture
//! ```

use rs_sp_display_stream::discovery;

#[tokio::test]
#[ignore = "マルチキャスト環境と Apple デバイスでの手動確認用"]
async fn register_raop_briefly() -> anyhow::Result<()> {
    let registration =
        discovery::register_airplay_service("IntegrationTestSpeaker", discovery::DEFAULT_RTSP_PORT)
            .await?;
    eprintln!("登録済み: {}", registration.fullname());
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    Ok(())
}
