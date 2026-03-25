---
name: rust-expert
description: >-
  Cargo を使用した Rust プロジェクトのビルド、テスト、静的解析、フォーマットを行う。
  Rust コードの変更、ビルドエラーの修正、テスト実行、Clippy による品質チェックが必要な場合に使用する。
---

# Rust エキスパート

## ビルド

```bash
# デバッグビルド
cargo build

# リリースビルド（最適化あり）
cargo build --release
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
cargo fmt

# フォーマットチェック（CI用）
cargo fmt -- --check
```

## ドキュメント

```bash
cargo doc --no-deps --open

# ドキュメント内のコード例もテスト
cargo test --doc
```

## 依存関係の管理

```bash
cargo add <クレート名>
cargo update
```

## ワークフロー

コード変更後は以下の順序で実行する:

1. `cargo fmt`
2. `cargo clippy -- -D warnings`
3. `cargo test`
4. 全てパスしたらコミット
