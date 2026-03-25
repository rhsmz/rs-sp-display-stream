# API 仕様書生成スキル

## 概要

OpenAPI (Swagger) 形式で内部 API やプロトコル仕様を記述するスキル。  
AirPlay の RTSP メソッドを REST 風に文書化する。

## RTSP API 定義テンプレート

```yaml
openapi: "3.0.3"
info:
  title: "rs-sp-display-stream RTSP API"
  description: "AirPlay レシーバーの RTSP プロトコルインターフェース仕様"
  version: "0.1.0"

paths:
  /OPTIONS:
    options:
      summary: "サーバーがサポートするメソッド一覧の取得"
      description: |
        クライアントが接続時に最初に送信するリクエスト。
        サーバーは対応する RTSP メソッドを返す。
      responses:
        "200":
          description: "サポートメソッド一覧"
          headers:
            Public:
              schema:
                type: string
                example: "ANNOUNCE, SETUP, RECORD, PAUSE, FLUSH, TEARDOWN, OPTIONS, SET_PARAMETER, GET_PARAMETER"

  /ANNOUNCE:
    post:
      summary: "セッションメディア情報の通知"
      description: |
        クライアントがストリーミングするメディアの詳細（SDP形式）を送信する。
        コーデック情報、暗号化鍵などが含まれる。
      requestBody:
        content:
          application/sdp:
            schema:
              type: string
              example: |
                v=0
                o=iTunes <session-id> 0 IN IP4 <client-ip>
                s=iTunes
                c=IN IP4 <receiver-ip>
                t=0 0
                m=audio 0 RTP/AVP 96
                a=rtpmap:96 AppleLossless
      responses:
        "200":
          description: "メディア情報を受理"

  /SETUP:
    post:
      summary: "トランスポートパラメータのネゴシエーション"
      description: |
        オーディオデータの転送に使用する UDP ポートなどを決定する。
      parameters:
        - name: Transport
          in: header
          required: true
          schema:
            type: string
            example: "RTP/AVP/UDP;unicast;interleaved=0-1;mode=record;control_port=6001;timing_port=6002"
      responses:
        "200":
          description: "トランスポートパラメータ確定"
          headers:
            Transport:
              schema:
                type: string
                example: "RTP/AVP/UDP;unicast;mode=record;server_port=6000;control_port=6001;timing_port=6002"

  /RECORD:
    post:
      summary: "ストリーミング開始"
      description: "SETUP 完了後にクライアントがオーディオストリーミングの開始を要求する。"
      responses:
        "200":
          description: "ストリーミングを開始"

  /TEARDOWN:
    post:
      summary: "セッション終了"
      description: "ストリーミングセッションを終了し、リソースを解放する。"
      responses:
        "200":
          description: "セッションを終了"

  /SET_PARAMETER:
    post:
      summary: "パラメータ設定"
      description: "ボリューム制御などのパラメータをサーバーに設定する。"
      requestBody:
        content:
          text/parameters:
            schema:
              type: string
              example: "volume: -20.0"
      responses:
        "200":
          description: "パラメータを適用"
```

## 使い方

1. 各 RTSP メソッドの実装前に、対応するエンドポイントの仕様を記述する
2. 実装完了後、実際の動作と仕様の整合性を確認する
3. 仕様変更があった場合は、ドキュメントを先に更新してから実装する
