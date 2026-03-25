//! mDNS サービスディスカバリモジュール
//!
//! AirPlay の `_raop._tcp` サービスを mDNS で公開し、
//! Apple デバイスからこのレシーバーを検出可能にする。
//!
//! # AirPlay Discovery の仕組み
//!
//! 1. レシーバーは `_raop._tcp.local` サービスを mDNS (port 5353) で公開
//! 2. サービス名は `<MAC>@<DeviceName>` の形式（MAC は 12 桁の 16 進大文字）
//! 3. TXT レコードに対応機能 (コーデック、暗号化等) を記載
//! 4. Apple デバイスは mDNS ブラウジングでレシーバーを発見
//!
//! 参考: [Unofficial AirPlay Specification — Service Discovery](https://openairplay.github.io/airplay-spec/service_discovery.html)

use anyhow::{Context, Result};
use mdns_sd::{ServiceDaemon, ServiceInfo};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use tracing::{debug, info};

/// AirPlay サービスのデフォルト RTSP ポート
pub const DEFAULT_RTSP_PORT: u16 = 7000;

/// mDNS で公開する AirPlay サービスのサービスタイプ
pub const RAOP_SERVICE_TYPE: &str = "_raop._tcp.local.";

/// `_raop._tcp` 登録を保持するハンドル。ドロップ時に登録解除とデーモン終了を試みる。
pub struct RaopRegistration {
    daemon: ServiceDaemon,
    fullname: String,
}

impl RaopRegistration {
    /// 登録したサービスのフルネーム（例: `AABBCCDDEEFF@名前._raop._tcp.local.`）
    #[must_use]
    pub fn fullname(&self) -> &str {
        &self.fullname
    }
}

impl Drop for RaopRegistration {
    fn drop(&mut self) {
        let name = self.fullname.to_lowercase();
        if let Ok(rx) = self.daemon.unregister(&name) {
            let _ = rx.recv();
        }
        if let Ok(rx) = self.daemon.shutdown() {
            let _ = rx.recv();
        }
    }
}

/// AirPlay (RAOP) 互換の TXT レコード（[非公式仕様](https://openairplay.github.io/airplay-spec/service_discovery.html) に準拠）。
///
/// `et` は第 3 者デバイスでよく使われる `0`（無暗号化）と `4`（MFiSAP）を宣言する。
#[must_use]
pub fn raop_txt_properties() -> &'static [(&'static str, &'static str)] {
    &[
        ("txtvers", "1"),
        ("ch", "2"),
        ("cn", "0,1,2,3"),
        ("da", "true"),
        ("et", "0,4"),
        ("md", "0,1,2"),
        ("pw", "false"),
        ("sv", "false"),
        ("sr", "44100"),
        ("ss", "16"),
        ("tp", "UDP"),
        ("vn", "65537"),
        ("vs", "130.14"),
        ("am", "RsSpDisplayStream1,1"),
        ("sf", "0x4"),
    ]
}

/// mDNS で RAOP サービスを公開する。
///
/// ブロッキング処理は `spawn_blocking` 内で行う（`ServiceDaemon` の生成はスレッドを起こすため）。
///
/// # Arguments
///
/// * `device_name` - クライアントに表示されるスピーカー名（インスタンス名の `@` 以降）
/// * `port` - RTSP サーバーのポート番号
///
/// # Errors
///
/// mDNS デーモンの生成またはサービス登録に失敗した場合。
pub async fn register_airplay_service(device_name: &str, port: u16) -> Result<RaopRegistration> {
    let name = device_name.to_string();
    tokio::task::spawn_blocking(move || register_raop_blocking(&name, port))
        .await
        .context("mDNS 登録タスクの結合に失敗")?
}

fn register_raop_blocking(device_name: &str, port: u16) -> Result<RaopRegistration> {
    let display = normalize_display_name(device_name);
    let instance = format!("{}@{}", pseudo_device_id_hex(device_name), display);
    let host_label = mdns_host_label(&display);
    let host_name = format!("{host_label}.local.");

    let mdns = ServiceDaemon::new().context("mDNS ServiceDaemon の生成に失敗")?;

    let service_info = ServiceInfo::new(
        RAOP_SERVICE_TYPE,
        &instance,
        &host_name,
        "",
        port,
        raop_txt_properties(),
    )
    .map_err(|e| anyhow::anyhow!("ServiceInfo の構築に失敗: {e}"))?
    .enable_addr_auto();

    let fullname = service_info.get_fullname().to_string();
    debug!(%fullname, %host_name, port, "RAOP サービスを登録します");

    mdns.register(service_info)
        .map_err(|e| anyhow::anyhow!("mDNS 登録に失敗: {e}"))?;

    info!(%fullname, "mDNS (_raop._tcp) の公開に成功しました");
    Ok(RaopRegistration {
        daemon: mdns,
        fullname,
    })
}

/// 表示名を空でない文字列に正規化する。
fn normalize_display_name(device_name: &str) -> String {
    let t = device_name.trim();
    if t.is_empty() {
        "rs-sp-display-stream".to_string()
    } else {
        t.replace('@', " ")
    }
}

/// RAOP インスタンス用の 12 桁 16 進 ID（実 MAC が無い環境では `device_name` から決定的に生成）。
fn pseudo_device_id_hex(device_name: &str) -> String {
    let mut h = DefaultHasher::new();
    device_name.hash(&mut h);
    format!("{:012X}", h.finish() & 0xFFFF_FFFF_FFFF)
}

/// SRV ターゲット用ホストラベル（`.local.` 前置前）。英数字とハイフンのみ、最大 63 オクテット。
fn mdns_host_label(display_name: &str) -> String {
    let mut s: String = display_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    s = s.trim_matches('-').to_string();
    if s.is_empty() {
        s = "rsp-stream".into();
    }
    if s.len() > 63 {
        s.truncate(63);
        while s.ends_with('-') {
            s.pop();
        }
        if s.is_empty() {
            s = "rsp-stream".into();
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert_eq!(DEFAULT_RTSP_PORT, 7000);
        assert!(RAOP_SERVICE_TYPE.contains("_raop._tcp"));
    }

    #[test]
    fn pseudo_device_id_is_twelve_hex_uppercase() {
        let id = pseudo_device_id_hex("test");
        assert_eq!(id.len(), 12);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(pseudo_device_id_hex("test"), pseudo_device_id_hex("test"));
    }

    #[test]
    fn mdns_host_label_sanitizes() {
        assert_eq!(mdns_host_label("My Speaker"), "my-speaker");
        assert_eq!(mdns_host_label("  "), "rsp-stream");
    }

    #[test]
    fn raop_service_info_builds_with_addr_auto() {
        let display = normalize_display_name("Unit Test");
        let instance = format!("{}@{display}", pseudo_device_id_hex("Unit Test"));
        let host = format!("{}.local.", mdns_host_label(&display));
        let info = ServiceInfo::new(
            RAOP_SERVICE_TYPE,
            &instance,
            &host,
            "",
            7000,
            raop_txt_properties(),
        )
        .expect("valid ServiceInfo")
        .enable_addr_auto();
        assert!(info.is_addr_auto());
        assert_eq!(info.get_port(), 7000);
        assert_eq!(info.get_property_val_str("txtvers"), Some("1"), "txtvers");
        assert_eq!(info.get_property_val_str("cn"), Some("0,1,2,3"), "cn");
        assert!(info.get_fullname().contains("_raop._tcp"));
    }
}
