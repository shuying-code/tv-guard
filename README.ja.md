# TV Guard（子どものテレビ視聴距離ガード）

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**ローカルファーストの子ども向けテレビ視聴距離ガードシステム。** カメラでテレビ前の近接ゾーンに入った人体を検出し、まず音声で注意。猶予時間を過ぎても離れなければ再生を一時停止・画面遮蔽し、安全距離に戻ると自動再開します。

> アカウント不要・サブスク不要・テレメトリなし・クラウドアップロードなし。既定では `127.0.0.1:47831` のみで待ち受け、映像フレームはメモリ内でのみ処理します。

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![TV Guard ローカルダッシュボード](assets/screenshot-dashboard.png)

---

## tv-guard を選ぶ理由

子どもがテレビに近づきすぎると目の負担が増えます。TV Guard は一般的なカメラでテレビ前を常時見守ります：

1. **近接ゾーン内の人体を検出**（顔だけでなく、後ろ向き・横向き・しゃがみ・うつむきにも対応）
2. **まず音声でリマインド**
3. **猶予時間後も離れない場合**：一時停止し、ホーム画面・輝度ゼロ・遮蔽画像で画面をブロック
4. **安全距離に戻り安定したら**：自動で再生を再開
5. **バックグラウンド動作・ローカルファースト**：Web ダッシュボードで映像確認・ゾーン設定・TV 制御テストが可能

---

## 機能

- **YOLOv8n ONNX 全身検出**：COCO `person` クラスを使用。顔検出を主経路にしないため見逃しを軽減。
- **ポリゴン近接ゾーン + 足元判定**：4〜8 点で危険ゾーンを囲み、バウンディングボックス下端中央で位置判定。
- **段階的ステートマシン**：`Monitoring → Warning → Enforcing → Cooldown → Monitoring`。
- **TV / セットトップボックス制御**：Android TV/Box ADB、Roku ECP、HTTP Webhook、コマンドテンプレート（HDMI-CEC / IR など）。
- **画面遮蔽モード**：ホーム画面、輝度ゼロ、画像表示（`assets/block-screen.png`）。
- **音声リマインド**：Windows SAPI で WAV キャッシュを事前生成し非同期再生。
- **ローカル Web コンソール**：MJPEG ライブ表示、ゾーン編集、状態カード、イベントログ、保護者モード、制御テスト。
- **バックグラウンド実行**：Windows 非表示ログオン起動（実機検証済）または Windows サービス；単一インスタンス排他。
- **障害復旧**：強制アクション前に `runtime-state.json` を保存し、異常終了後の再起動時に TV を自動復元。
- **プライバシー保護**：既定で録画・保存・アップロード・顔特徴保存なし。

---

## 技術スタックとアーキテクチャ

| レイヤー | 技術 / 説明 |
|---|---|
| 推論エンジン | `ort 2.0.0-rc.15`（ONNX Runtime + Windows `directml`）、`models/yolov8n.onnx` |
| カメラ取得 | `nokhwa 0.10.11`（Windows MSMF USB）、`ffmpeg`（RTSP）、Mock |
| 画像処理 | `image 0.25`（PNG/JPEG、オーバーレイ） |
| Web フレームワーク | `axum 0.8` + `async-stream 0.3`（REST API、MJPEG） |
| 非同期ランタイム | `tokio 1.54` |
| HTTP クライアント | `reqwest 0.12`（`rustls-tls`） |
| 設定 / ログ | `serde` / `toml 0.9` / `clap 4.5` / `tracing` |
| Windows 連携 | `windows-service 0.8.1`、`windows-sys 0.61`（SAPI、JobObject、Mutex） |
| コンテナ（任意） | `Dockerfile`（ヘッドレス RTSP/Mock） |

**6-Crate 並列 Cargo Workspace & DDD 4層アーキテクチャ**

```text
tv-guard-app (コンポジションルート / オーケストレーション / CLI)
      │
      ├──► tvg-interfaces-web   (インターフェース層：Axum ルート、API、MJPEG)
      ├──► tvg-infra-vision     (インフラ層：YOLOv8n ONNX / DirectML 推論・NMS)
      ├──► tvg-infra-camera     (インフラ層：MSMF / RTSP / Mock カメラ)
      └──► tvg-infra-actuators  (インフラ層：ADB / Roku / HTTP / Command / SAPI / サービス)
                    │
                    ▼
              tvg-domain (ドメイン層：config / event / frame / geometry / policy / state / tracker / traits)
```

![遮蔽画面の例](assets/block-screen.png)

### Crate 分割の理由 — Cargo Workspace によるマルチ Crate 並列ビルド

Rust において **Cargo Workspace によるマルチ Crate 並列ビルド**は、ビルド速度と保守性を高めるうえで最も一般的かつ ROI の高い手法です。Cargo の並列化と増分キャッシュの単位は **Crate**（`.rs` ファイル単位ではない）です。単一 Crate 内ではフロントエンドの型チェック・借用チェックがシングルスレッドで走り、1 ファイルの変更で Crate 全体が再ビルドされます。広くフラットな DAG 構成の Workspace に分割すると、下流 Crate は上流の `.rmeta` メタデータ生成直後に並列コンパイルできます（LLVM コード生成を待つ必要なし）。さらに `default-members = ["crates/tv-guard-app"]`、`[target.'cfg(...)'.dependencies]`、階層プロファイル（`[profile.dev]` の `debug = "line-tables-only"` と依存 `opt-level = 2`、`[profile.release-fast]`、`[profile.release]` の `lto = "thin"` / `thin LTO`）を組み合わせて最適化しています。

従来の `tv-guard` は 5 つの異種ネイティブ/非同期スタック（`ort` DirectML、`nokhwa` MSMF、`reqwest`、`axum 0.8`、`windows-service`/`windows-sys`）と旧 `domain/state.rs -> infrastructure` 逆依存を 1 ユニットに抱えていました。現在は 6 つの Workspace メンバー（`default-members = ["crates/tv-guard-app"]`）へ明確に分離しています。

```mermaid
flowchart BT
    subgraph L0["L0: 純ドメイン 幾何 / ポリシー / 設定 (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: 4並列 ハードウェア / 推論 / Web レイヤー"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: デーモンループ & CLI シェル (default-members)"]
        tv_guard_app["tv-guard-app<br/>bin: tv-guard · clap + macOS build.rs"]
    end

    tvg_domain --> tvg_infra_vision
    tvg_domain --> tvg_infra_camera
    tvg_domain --> tvg_infra_actuators
    tvg_domain --> tvg_interfaces_web

    tvg_infra_vision --> tv_guard_app
    tvg_infra_camera --> tv_guard_app
    tvg_infra_actuators --> tv_guard_app
    tvg_interfaces_web --> tv_guard_app
```

| レイヤー / Crate | 隔離する重依存・境界 | 直接的メリット |
|---|---|---|
| `crates/tvg-domain`（ドメイン層） | TOML 設定スキーマ、`config.example.toml`、幾何・ゾーン判定・IoU 追跡・イベント/状態モデル・ハードウェア trait（重依存ゼロ） | 旧 `domain/state.rs -> infrastructure` 逆依存を解消。約 1s で `.rmeta` を出力し、サブ秒のオフライン単体テストが可能 |
| `crates/tvg-infra-vision`（インフラ層） | YOLOv8n ONNX 検出器。`ort`、`[target.'cfg(windows)'.dependencies]` `directml`、`image` | カメラ・アクチュエータ・Web と 4 並列コンパイル |
| `crates/tvg-infra-camera`（インフラ層） | MSMF/RTSP/Mock 取得。`[target.'cfg(windows)'.dependencies]` `nokhwa`（`input-msmf`） | Linux Docker / macOS RTSP/Mock ビルドをクリーンに維持しつつ並列化 |
| `crates/tvg-infra-actuators`（インフラ層） | ADB/Roku/HTTP/Command 制御、SAPI 音声、オーバーレイ、Windows サービス、単一インスタンス。`reqwest`、`cfg(windows)` `windows-service`/`windows-sys` | 推論・カメラ・Web と並列ビルド、OS 依存を Windows に限定 |
| `crates/tvg-interfaces-web`（インターフェース層） | `axum 0.8`、`async-stream`、埋め込み `assets/dashboard.html`、REST API / MJPEG | 3 つのインフラ Crate と 4 並列ビルド |
| `crates/tv-guard-app`（pkg & bin: `tv-guard`） | メインループ統合、`clap` CLI、macOS `clang_rt.osx` 用 `build.rs` | `DirectML.dll` 出力と `Dockerfile` を変更なしで維持 |

**増分ビルドとクロスプラットフォームの利点**

- **Web 変更時は重依存をスキップ**：`assets/dashboard.html` や Web API の編集では ONNX とカメラ系 Crate を再ビルドしません。
- **高速なアルゴリズムテスト**：`cargo test -p tvg-domain` でハードウェアなしに幾何・判定・追跡ロジックをサブ秒で検証できます。
- **クリーンなクロスプラットフォーム CI**：厳密な `cfg(windows)` 分離により、Linux Docker と macOS CI が安定して通ります。
- **既存ワークフロー互換**：`default-members = ["crates/tv-guard-app"]` により、`DirectML.dll` 出力や `Dockerfile` の互換性を保ちます。

---

## Web コンソール

既定 `http://127.0.0.1:47831`（`assets/dashboard.html`）。状態確認、MJPEG プレビュー、4〜8 点ポリゴン編集、保護者モード、音声/一時停止/遮蔽/再開テスト、イベント履歴表示。`0.0.0.0` で公開する場合は `web.auth_token` が必須です。

---

## 対応プラットフォーム

| プラットフォーム | 状態 | カメラ | 音声 | バックグラウンド | 備考 |
|---|---|---|---|---|---|
| **Windows x64** | ✅ 実機検証済 | MSMF USB / RTSP / Mock | SAPI | ログオン起動 / Windows サービス | 推奨環境（`DirectML.dll`・モデル同梱） |
| **macOS（Apple Silicon arm64）** | ✅ CI ビルド | RTSP / Mock | なし | なし | `ffmpeg` が必要、Intel x86_64 未提供 |
| **Linux x64** | ✅ CI ビルド | RTSP / Mock | なし | なし | `ffmpeg` が必要、systemd 等で運用可 |
| **Docker**（任意） | CI ビルド | RTSP / Mock | なし | コンテナ管理 | ヘッドレス RTSP/Mock 専用 |

---

## ビルド

**Rust 1.92+**（`edition = "2024"`）が必要です。

```powershell
# Windows (MSVC)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, macOS 13.4+)
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian/Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

---

## ビルド済み / クロスプラットフォーム成果物

- **Releases**：<https://github.com/shuying-code/tv-guard/releases>
- **統一リリースワークフロー**：`.github/workflows/release.yml`（`Release Build`）は手動実行（`vXX.XX.XX` 自動インクリメント）とタグプッシュで Windows x64 / macOS arm64 / Linux x64 成果物と GHCR イメージ、`SHA256SUMS.txt` を並列生成します。

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

---

## 使い方

```powershell
.\tv-guard.exe probe-camera --grab probe.png
Copy-Item config.example.toml config.toml
.\tv-guard.exe run --config config.toml
```

バックグラウンド起動：`install-startup`（USB 推奨）/ `install-service`（RTSP 向け管理者権限）。macOS/Linux は `backend = "rtsp"` または `"mock"` と `[voice] enabled = false` を設定して起動します。

---

## 設定

`config.example.toml` を参照（`[app]`、`[camera]`、`[detection]`、`[zone]`、`[calibration]`、`[policy]`、`[voice]`、`[tv]`、`[web]`、`[logging]`、`[privacy]`）。

主な環境変数：`TV_GUARD_LOG`（ログレベル上書き）、`TV_GUARD_BENCH_IMAGE`（ベンチマーク画像）、`LOCALAPPDATA` / `APPDATA` / `USERPROFILE`、`MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`、`CC`。

---

## ワークスペースとデータディレクトリ

| プラットフォーム | 既定パス |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard`（`events.jsonl`、`voice\`、`runtime-state.json`） |
| Linux / macOS | `[app].data_dir` に絶対パスを指定 |
| Docker | `/data/config.toml` |

---

## API 概要

既定 `http://127.0.0.1:47831`。`web.auth_token` 設定時は `Authorization: Bearer <token>`（`/api/stream.mjpg` は `?token=<token>`）。

- `GET /`、`/api/status`、`/api/config`、`/api/events?limit=50`、`/api/stream.mjpg`
- `POST /api/arm`、`/api/disarm`、`/api/parent`、`/api/parent/clear`、`/api/zone`
- `POST /api/test/voice`、`/api/test/pause`、`/api/test/block`、`/api/test/resume`

詳細は [docs/API.md](docs/API.md)。

---

## プロジェクト構成

**6-Crate 並列 Cargo Workspace**：

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/
│  ├─ tvg-infra-vision/
│  ├─ tvg-infra-camera/
│  ├─ tvg-infra-actuators/
│  ├─ tvg-interfaces-web/
│  └─ tv-guard-app/
├─ models/                yolov8n.onnx (AGPL-3.0) & MODEL_LICENSE.md
├─ assets/                dashboard.html、スクリーンショット、遮蔽画像
├─ docs/                  設計・運用・API・プラットフォーム・検証・フィードバック
├─ scripts/               補助スクリプト
├─ .github/workflows/     release.yml
├─ config.example.toml    設定サンプル
└─ Dockerfile
```

---

## 検証

Windows 実機でユニットテスト 25 件通過、USB/MSMF による一連の動作とバックグラウンド機能を確認済。macOS/Linux は CI で RTSP/Mock ビルドを確認。ADB / Roku / HTTP / HDMI-CEC / 実 RTSP カメラは環境ごとの実機検証が必要です。

---

## よくある質問（FAQ）

- **子どもかどうか判定できますか？** 単一 RGB 画像では年齢を確実に判定できません。既定の `any_person` を推奨します。
- **なぜ顔認識を使わないのですか？** 後ろ向き・低姿勢で見逃しやすいため、全身検出を採用しています。
- **Windows サービスで USB カメラが見えません**：Session 0 の制約のため `install-startup` を利用してください。
- **商用利用できますか？** コードは MIT ですが、`models/yolov8n.onnx` は Ultralytics YOLOv8n（AGPL-3.0）です。

---

## フィードバック（Issues）

<https://github.com/shuying-code/tv-guard/issues/new/choose>（提出前に **[docs/FEEDBACK.md](docs/FEEDBACK.md)** をご一読ください）。

---

## 更新概要

- **6-Crate 並列アーキテクチャ（v0.2.0）**、`release.yml` への統合リリースワークフロー化、最新フレーム単槽化・DirectML 自動ベンチマーク、全 Rust ソースの中国語行コメント追加、10 言語 README 整備。詳細は [CHANGELOG.md](CHANGELOG.md)。

---

## ドキュメント

| ファイル | 内容 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 全体設計・アーキテクチャ |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | デプロイ・運用手順 |
| [docs/API.md](docs/API.md) | Web API リファレンス |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | プラットフォーム対応範囲 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | 検証結果 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 リリースノート |
| [CHANGELOG.md](CHANGELOG.md) | 変更履歴 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | コントリビューションガイド |
| [SECURITY.md](SECURITY.md) | セキュリティポリシー |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行動規範 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | モデルライセンス |

---

## ライセンス

コード：[MIT](LICENSE)。モデル：`models/yolov8n.onnx`（Ultralytics YOLOv8n, AGPL-3.0）→ [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md)。
