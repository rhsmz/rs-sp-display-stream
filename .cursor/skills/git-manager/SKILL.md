---
name: git-manager
description: >-
  ブランチ管理とコミットの手順を定義する。Phase/Feature ブランチの作成、
  コミットメッセージの作成、マージ操作を行う。Git 操作、ブランチ作成、
  コミット、マージが必要な場合に使用する。
---

# Git マネージャー

## Phase ブランチの作成

```bash
git checkout develop
git pull origin develop
git checkout -b phase/<フェーズ名>
```

## Feature ブランチの作成

```bash
git checkout phase/<フェーズ名>
git checkout -b feature/<機能名>
```

## コミット手順

```bash
# 1. 変更内容の確認
git status
git diff

# 2. ステージング（最小単位で）
git add <ファイル>

# 3. コミット（詳細なメッセージ付き）
git commit -m "feat(scope): 概要

- 詳細1
- 詳細2"
```

### コミットメッセージ例

```
feat(discovery): mDNSサービス公開の基本実装

- ServiceDaemon を使用してサービスを登録
- _raop._tcp.local のサービスタイプで公開
- TXTレコードに基本的な機能情報を設定
```

## マージ手順

```bash
# Feature → Phase
git checkout phase/<フェーズ名>
git merge feature/<機能名>

# マージ後のテスト
cargo test
cargo clippy -- -D warnings

# Phase → develop
git checkout develop
git merge phase/<フェーズ名>
```

## 状態確認

```bash
git branch -a
git log --oneline --graph --all -20
git status
```
