# Git マネージャースキル

## 概要

ブランチ管理とコミットの手順を定義したスキル。  
`git_rules.md` のルールに従い、一貫したGit操作を行う。

## Phase ブランチの作成

```bash
# develop ブランチから Phase ブランチを作成
git checkout develop
git pull origin develop
git checkout -b phase/1-discovery
```

## Feature ブランチの作成

```bash
# Phase ブランチから Feature ブランチを作成
git checkout phase/1-discovery
git checkout -b feature/mdns-service
```

## コミット手順

```bash
# 1. 変更内容の確認
git status
git diff

# 2. ステージング（最小単位で）
git add src/discovery.rs

# 3. コミット（詳細なメッセージ付き）
git commit -m "feat(discovery): mDNSサービス公開の基本実装

- ServiceDaemon を使用してサービスを登録
- _raop._tcp.local のサービスタイプで公開
- TXTレコードに基本的な機能情報を設定"
```

## マージ手順

```bash
# 1. マージ先ブランチに移動
git checkout phase/1-discovery

# 2. Feature ブランチをマージ
git merge feature/mdns-service

# 3. マージ後のテスト
cargo test
cargo clippy -- -D warnings

# 4. Phase 完了時は develop にマージ
git checkout develop
git merge phase/1-discovery
```

## 状態確認

```bash
# ブランチ一覧
git branch -a

# コミット履歴（グラフ表示）
git log --oneline --graph --all -20

# 現在のブランチと状態
git status
```
