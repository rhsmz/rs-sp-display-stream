# コーディングスタイルガイド

## Rustdoc コメント

### 全ての公開アイテムにドキュメントコメントを付与する

```rust
/// TCP リスナーを起動し、RTSP クライアントからの接続を待機する。
///
/// # Arguments
///
/// * `addr` - バインドするソケットアドレス（例: `0.0.0.0:554`）
///
/// # Returns
///
/// 接続を受け付けた `TcpStream` と接続元アドレスのペア。
///
/// # Errors
///
/// ソケットのバインドまたはリッスンに失敗した場合、エラーを返す。
///
/// # Examples
///
/// ```rust
/// let (stream, addr) = start_listener("0.0.0.0:554").await?;
/// ```
pub async fn start_listener(addr: &str) -> Result<(TcpStream, SocketAddr)> {
    // ...
}
```

### モジュールレベルのドキュメント

各 `.rs` ファイルの先頭にモジュールの目的と概要を記述する。

```rust
//! RTSP プロトコル制御モジュール
//!
//! AirPlay クライアントとの RTSP セッションを管理する。
//! RFC 2326 をベースに、AirPlay 固有の拡張メソッドに対応。
```

## 命名規則

- 変数・関数: `snake_case`
- 型・トレイト: `PascalCase`
- 定数: `SCREAMING_SNAKE_CASE`
- モジュール: `snake_case`
- 意味のある名前をつけ、略語は最小限にする

## エラーハンドリング

- ライブラリ境界では `thiserror` で型付きエラーを定義
- アプリケーション層では `anyhow` を使用
- `unwrap()` / `expect()` はテストコード内のみで使用可

## フォーマット

- `cargo fmt` に完全に準拠する
- 手動でのフォーマット調整は行わない
- CI でフォーマットチェックを強制

## Clippy

- `cargo clippy -- -D warnings` で警告をゼロに保つ
- 正当な理由がある場合のみ `#[allow(...)]` を使用し、理由をコメントで記載

## テスト

- 公開関数には対応するユニットテストを作成
- テスト関数名は `test_<対象関数>_<シナリオ>` 形式
- `#[tokio::test]` を非同期テストに使用
