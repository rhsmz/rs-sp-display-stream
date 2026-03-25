---
name: api-spec-generator
description: >-
  OpenAPI (Swagger) 形式で内部 API やプロトコル仕様を記述する。
  AirPlay の RTSP メソッドを REST 風に文書化する。
  API 仕様書の作成、RTSP エンドポイントのドキュメント化が必要な場合に使用する。
---

# API 仕様書生成

## 使い方

1. 各 RTSP メソッドの実装前に、対応するエンドポイントの仕様を記述する
2. 実装完了後、実際の動作と仕様の整合性を確認する
3. 仕様変更があった場合は、ドキュメントを先に更新してから実装する

## RTSP API 定義テンプレート

OpenAPI 3.0.3 形式で定義する。詳細なテンプレートは [rtsp-api-template.yaml](rtsp-api-template.yaml) を参照。

### 基本構造

```yaml
openapi: "3.0.3"
info:
  title: "rs-sp-display-stream RTSP API"
  description: "AirPlay レシーバーの RTSP プロトコルインターフェース仕様"
  version: "0.1.0"

paths:
  /<METHOD>:
    <http-verb>:
      summary: "メソッドの概要"
      description: "詳細説明"
      responses:
        "200":
          description: "成功レスポンス"
```

### 主要エンドポイント

| メソッド | 概要 |
|---------|------|
| OPTIONS | サーバーがサポートするメソッド一覧の取得 |
| ANNOUNCE | セッションメディア情報の通知 (SDP) |
| SETUP | トランスポートパラメータのネゴシエーション |
| RECORD | ストリーミング開始 |
| SET_PARAMETER | パラメータ設定（ボリューム等） |
| TEARDOWN | セッション終了 |
