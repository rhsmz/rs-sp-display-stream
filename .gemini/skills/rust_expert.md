# Rust エキスパートスキル

## 概要

Cargo を使用した Rust プロジェクトのビルド、テスト、静的解析を行うスキル。

## ビルド

```bash
# デバッグビルド
cargo build

# リリースビルド（最適化あり）
cargo build --release

# ビルドエラーの詳細表示
cargo build 2>&1 | head -50
```

## テスト

```bash
# 全テスト実行
cargo test

# 特定のテストを実行
cargo test <テスト名>

# テスト出力を表示
cargo test -- --nocapture

# 特定モジュールのテスト
cargo test <モジュール名>::
```

## 静的解析 (Clippy)

```bash
# Clippy 実行（警告をエラーとして扱う）
cargo clippy -- -D warnings

# 特定のリントを許可する場合
cargo clippy -- -D warnings -A clippy::too_many_arguments
```

## フォーマット

```bash
# コードフォーマット
cargo fmt

# フォーマットチェック（CI用）
cargo fmt -- --check
```

## ドキュメント

```bash
# ドキュメント生成
cargo doc --no-deps --open

# ドキュメント内のコード例もテスト
cargo test --doc
```

## 依存関係の管理

```bash
# 依存関係の追加
cargo add <クレート名>

# 依存関係の更新
cargo update

# 未使用の依存関係を検出
cargo +nightly udeps
```

## ワークフロー

1. コード変更後、まず `cargo fmt` を実行
2. `cargo clippy -- -D warnings` で静的解析
3. `cargo test` で全テスト通過を確認
4. 全てパスしたらコミット
