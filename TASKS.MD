# タスクリスト — rs-sp-display-stream

## Phase 1: 環境構築と Discovery (mDNS) 実装

### 環境構築
- [x] Rust ツールチェインのセットアップ確認 (rustup, cargo, clippy, rustfmt)
- [x] `Cargo.toml` に必要な依存クレートを追加
- [x] プロジェクトのモジュール構成を設計・作成
- [x] CI/CD パイプラインの構築 (GitHub Actions)
- [x] 開発用 `.env` / 設定ファイルの準備

### mDNS サービス公開
- [x] mDNS の仕組みと AirPlay のサービスタイプを調査
- [x] `_raop._tcp` サービスの公開実装
- [x] AirPlay 互換の TXT レコード構成
- [x] mDNS サービス公開のユニットテスト作成
- [ ] Apple デバイスからの検出確認 (統合テスト) — `tests/raop_mdns.rs` の `#[ignore]` テストで手動実行可

## Phase 2: RTSP/RTP プロトコル制御の実装

### RTSP サーバー
- [x] RTSP プロトコルの仕様調査 (RFC 2326 + AirPlay 拡張) — `src/rtsp/mod.rs` に参照リンク
- [x] TCP リスナーの実装 (tokio ベース)
- [x] RTSP リクエストパーサーの実装
- [x] RTSP レスポンスビルダーの実装
- [x] OPTIONS メソッドの実装
- [x] ANNOUNCE メソッドの実装 (SDP パース含む) — `rtsp::sdp`
- [x] SETUP メソッドの実装 (トランスポートネゴシエーション) — UDP `client_port` / `server_port`
- [x] RECORD メソッドの実装
- [x] PAUSE メソッドの実装 — 200 + Session（処理は Phase 2 後続で拡張）
- [x] TEARDOWN メソッドの実装
- [x] SET_PARAMETER メソッドの実装 (ボリューム制御等) — 200 スタブ（内容は未解釈）
- [x] GET_PARAMETER メソッドの実装 — 200 スタブ
- [x] RTSP セッション管理 (セッションID、タイムアウト) — 接続単位 Phase + 連番 ID、`timeout` ヘッダのみ表記（実タイムアウトは未実装）
- [x] RTSP サーバーのユニットテスト作成 — `request`/`response`/`sdp`/`transport` ユニット、`tests/rtsp_options.rs`、`tests/rtsp_flow.rs`

### RTP 受信
- [ ] RTP パケットフォーマットの調査
- [ ] UDP ソケットによる RTP パケット受信の実装
- [ ] RTP ヘッダーパーサーの実装
- [ ] シーケンス番号による順序制御
- [ ] ジッターバッファの実装
- [ ] RTP 受信のユニットテスト作成

### 暗号化対応
- [ ] AirPlay の暗号化方式調査 (AES-128-CBC 等)
- [ ] 暗号鍵の交換処理の実装
- [ ] オーディオデータの復号処理の実装
- [ ] 暗号化処理のユニットテスト作成

## Phase 3: オーディオデコードと再生

### デコーダー
- [ ] AirPlay で使用されるコーデック調査 (AAC, ALAC, PCM)
- [ ] AAC デコーダーの統合 (symphonia)
- [ ] ALAC デコーダーの統合
- [ ] デコードパイプラインの実装
- [ ] デコーダーのユニットテスト作成

### オーディオ再生
- [ ] `cpal` によるオーディオデバイス列挙
- [ ] オーディオ出力ストリームの構築
- [ ] サンプルレート変換の実装 (必要に応じて)
- [ ] ボリューム制御の実装
- [ ] オーディオバッファリング (リングバッファ)
- [ ] 再生品質の検証

### エンドツーエンド統合
- [ ] Discovery → RTSP → RTP → Decode → Playback パイプラインの結合
- [ ] Apple デバイスからの実機テスト
- [ ] エラーハンドリングとリカバリの実装
- [ ] 統合テストの作成

## Phase 4: CI/CD とドキュメント整備

### CI/CD
- [ ] GitHub Actions ワークフローの最適化
- [ ] クロスプラットフォームビルド (Windows, macOS, Linux)
- [ ] リリースバイナリの自動生成
- [ ] コードカバレッジの計測と可視化

### ドキュメント
- [ ] README.md の充実 (使い方、ビルド手順、アーキテクチャ)
- [ ] Rustdoc によるAPIドキュメント生成
- [ ] アーキテクチャ図 (Mermaid) の作成
- [ ] CONTRIBUTING.md の作成
- [ ] CHANGELOG.md の運用開始

### 品質
- [ ] 全モジュールの Clippy 警告ゼロ化
- [ ] `cargo fmt` による統一フォーマット
- [ ] ベンチマークテストの作成 (レイテンシ計測)
- [ ] ファジングテストの導入検討
