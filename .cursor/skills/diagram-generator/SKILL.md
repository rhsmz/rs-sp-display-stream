---
name: diagram-generator
description: >-
  Mermaid 記法を使用してプロジェクトの各種図（コンポーネント図、アーキテクチャ図、
  シーケンス図、クラス図、要件図）を作成・更新する。
  ドキュメント用の図の作成や更新が必要な場合に使用する。
---

# ダイアグラム生成

Mermaid 記法でプロジェクトの各種図を作成する。
テンプレートは実装の進捗に合わせて更新し、ドキュメント（README.md 等）に埋め込んで使用する。

## コンポーネント図

```mermaid
graph TD
    A[Apple Device] -->|mDNS| B[Discovery Module]
    A -->|RTSP| C[Control Module]
    A -->|RTP| D[Streaming Module]
    D --> E[Decode Module]
    E --> F[Playback Module]
    F --> G[Audio Output]
```

## アーキテクチャ図

```mermaid
flowchart TB
    subgraph Network["ネットワーク層"]
        mDNS["mDNS\n(Service Discovery)"]
        RTSP["RTSP Server\n(Session Control)"]
        RTP["RTP Receiver\n(Audio Stream)"]
    end

    subgraph Processing["処理層"]
        Decrypt["Decryptor\n(AES-128-CBC)"]
        Decode["Decoder\n(AAC/ALAC)"]
        Buffer["Ring Buffer\n(ジッター吸収)"]
    end

    subgraph Output["出力層"]
        Playback["Audio Playback\n(cpal)"]
        Speaker["スピーカー"]
    end

    mDNS --> RTSP
    RTSP --> RTP
    RTP --> Decrypt
    Decrypt --> Decode
    Decode --> Buffer
    Buffer --> Playback
    Playback --> Speaker
```

## ネットワークシーケンス図

```mermaid
sequenceDiagram
    participant C as Apple Device
    participant S as AirPlay Receiver

    C->>S: mDNS Query (_raop._tcp)
    S->>C: mDNS Response (TXT records)
    C->>S: RTSP OPTIONS
    S->>C: 200 OK (supported methods)
    C->>S: RTSP ANNOUNCE (SDP)
    S->>C: 200 OK
    C->>S: RTSP SETUP (transport)
    S->>C: 200 OK (server port)
    C->>S: RTSP RECORD
    S->>C: 200 OK
    C->>S: RTP Audio Packets (UDP)
    Note over S: デコード & 再生
    C->>S: RTSP TEARDOWN
    S->>C: 200 OK
```

## クラス図

```mermaid
classDiagram
    class AirPlayReceiver {
        -discovery: DiscoveryService
        -rtsp_server: RtspServer
        -audio_pipeline: AudioPipeline
        +start() Result
        +stop() Result
    }

    class DiscoveryService {
        -daemon: ServiceDaemon
        -service_name: String
        +register() Result
        +unregister() Result
    }

    class RtspServer {
        -listener: TcpListener
        -sessions: HashMap
        +listen() Result
        +handle_request() Result
    }

    class AudioPipeline {
        -decoder: Decoder
        -player: AudioPlayer
        +process_packet() Result
    }

    AirPlayReceiver --> DiscoveryService
    AirPlayReceiver --> RtspServer
    AirPlayReceiver --> AudioPipeline
```

## 要件図

```mermaid
graph LR
    subgraph 機能要件
        F1[mDNS サービス公開]
        F2[RTSP セッション制御]
        F3[RTP ストリーム受信]
        F4[オーディオデコード]
        F5[オーディオ再生]
    end

    subgraph 非機能要件
        N1[低レイテンシ < 200ms]
        N2[メモリ安全性]
        N3[クロスプラットフォーム]
        N4[ゼロクラッシュ]
    end

    F1 --> F2
    F2 --> F3
    F3 --> F4
    F4 --> F5
```
