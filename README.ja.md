<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard テレビ視聴距離ガード" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard テレビ視聴距離ガード</h1>

  <p><b>ローカルファーストの子ども向けテレビ視聴距離ガード · YOLOv8n ONNX 全身検出</b><br />
  近接ゾーンに入るとまず音声でリマインド。猶予時間を過ぎても離れなければテレビを一時停止・ブロックし、離れると自動で再生を再開します。</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.92%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>主な特長</b></a> ·
    <a href="#preview"><b>画面プレビュー</b></a> ·
    <a href="#architecture"><b>アーキテクチャ</b></a> ·
    <a href="#platforms"><b>対応プラットフォーム</b></a> ·
    <a href="#quick-start"><b>クイックスタート</b></a> ·
    <a href="#config"><b>設定と API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>フィードバック</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 最新版をダウンロード</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 Issue を作成</a> ·
    <a href="docs/DEPLOYMENT.md">📖 デプロイガイド</a> ·
    <a href="CHANGELOG.md">📜 変更履歴</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目次</kbd></summary>
  <ul>
  <li><a href="#highlights">主な特長</a></li>
  <li><a href="#preview">画面プレビュー</a></li>
  <li><a href="#architecture">アーキテクチャ</a></li>
  <li><a href="#platforms">対応プラットフォーム</a></li>
  <li><a href="#quick-start">クイックスタート</a></li>
  <li><a href="#config">設定と API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">フィードバック</a></li>
  <li><a href="#contributors-trends">コントリビューターとトレンド</a></li>
  </ul>
</details>

---

> [!TIP]
> **プライバシー最優先 · クラウド送信ゼロ**  
> アカウント・サブスクリプション・テレメトリ・クラウド送信は一切ありません。デフォルトでは `127.0.0.1:47831` のみで待ち受け、映像フレームはメモリ上でのみ処理されます。顔認識や個人プロファイルの生成は行いません。

---

<a id="highlights"></a>
## ✨ 主な特長

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 YOLOv8n 全身検出</h3>
      <p>顔だけでなく COCO の <code>person</code> クラスを検出。後ろ向き・横向き・しゃがみ・うつむき姿勢でも近接ゾーンへの進入を確実に捉えます。Windows では DirectML GPU アクセラレーションを優先し、障害時は自動で CPU にフォールバックします。</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 ポリゴン近接ゾーン + 段階的ステートマシン</h3>
      <p>管理画面で 4〜8 点をクリックして危険ゾーンを定義し、バウンディングボックスの下端中央（足元点）で判定。<code>監視 → 音声リマインド → 一時停止/ブロック → クールダウン → 再開</code> を厳密に実行します。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 マルチアダプター TV 制御・ブロック</h3>
      <p>Android TV / ボックス（ADB）、Roku ECP、汎用 HTTP Webhook、コマンドテンプレート（HDMI-CEC / IR）に対応。ホーム画面遷移、輝度ゼロ化、ローカルのブロック画像表示が可能です。</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ 低遅延シングルスロット + 障害自動復旧</h3>
      <p>最新フレーム1枚のみ保持するシングルスロットでキュー遅延を回避。ブラウザ未視聴時は MJPEG エンコードを停止します。強制制御前に <code>runtime-state.json</code> を永続化し、異常再起動時もテレビを自動復帰させます。</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ 画面プレビュー

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="TV Guard ローカル Web ダッシュボード" />
      <br /><sub><b>ローカル Web ダッシュボード</b> · ライブ MJPEG プレビュー / 近接ゾーン校正 / 保護者モード / イベントログ</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="ブロック画面サンプル" />
      <br /><sub><b>ブロック画面サンプル</b> · Android ボックス <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> デフォルトは `http://127.0.0.1:47831` です。`0.0.0.0` で待ち受ける場合は `web.auth_token` の設定が必須で、未設定の場合は起動を拒否します。

---

<a id="architecture"></a>
## 🏗️ アーキテクチャ

**検出・制御パイプライン**

```mermaid
flowchart LR
    Cam["カメラ取得 (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX 全身検出 + IoU トラッキング"]
    Det --> Zone["近接ゾーン判定 (足元点 / 重なり率)"]
    Zone --> FSM["ステートマシン (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["音声リマインド (Windows SAPI)"]
    FSM --> TV["TV 制御 (ADB / Roku / HTTP / Command)"]
    FSM --> Web["ローカル Web 管理画面 (MJPEG / API / 校正)"]
```

**6-Crate 並列 Cargo Workspace & DDD レイヤードアーキテクチャ**

```mermaid
flowchart BT
    subgraph L0["L0: 純粋ドメイン幾何 / ポリシー / 設定 (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: 4 並列 ハードウェア / ビジョン / Web 層"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: デーモンメインループ & CLI エントリ"]
        tv_guard_app["tv-guard-app (bin: tv-guard)"]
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

### 技術スタック概要

| レイヤー | 技術 / 説明 |
|---|---|
| 推論エンジン | `ort 2.0.0-rc.15`（ONNX Runtime + Windows `directml` GPU 加速）、モデル `models/yolov8n.onnx` |
| カメラ取得 | `nokhwa 0.10.11`（Windows MSMF USB）、`ffmpeg` サブプロセス（RTSP）、Mock |
| 画像処理 | `image 0.25`（PNG/JPEG エンコード・デコード、オーバーレイ） |
| Web フレームワーク | `axum 0.8` + `async-stream 0.3`（REST API、MJPEG ストリーム、管理画面配信） |
| 非同期ランタイム | `tokio 1.54`（マルチスレッド、タイマー、プロセス、通信、ファイル、シグナル） |
| HTTP / シリアライズ | `reqwest 0.12`（`rustls-tls`）、`serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| システム連携 | `windows-service 0.8.1`、`windows-sys 0.61`（SAPI 音声再生、JobObject、単一インスタンス排他） |
| コンテナ（任意） | `Dockerfile`（ヘッドレス RTSP/Mock イメージ） |

<details>
<summary><b>🧩 Crate 分割の詳細とディレクトリ構成を展開</b></summary>

| レイヤー / Crate | 分離した重い依存・境界 | 直接のメリット |
|---|---|---|
| `crates/tvg-domain` | TOML 設定、幾何、近接ポリシー、IoU トラッカー、イベント/状態モデルと trait | ハードウェア/ネットワーク依存ゼロでサブ秒の `cargo test -p tvg-domain` |
| `crates/tvg-infra-vision` | YOLOv8n ONNX 検出器。`ort`、`cfg(windows)` `directml`、`image` を隔離 | カメラ・アクチュエータ・Web と 4 並列ビルド可能 |
| `crates/tvg-infra-camera` | MSMF/RTSP/Mock 取得。`cfg(windows)` `nokhwa` を隔離 | Linux Docker / macOS RTSP/Mock ビルドに Windows 依存が混入しない |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command、SAPI、オーバーレイ、Windows サービス、単一インスタンス | プラットフォーム固有 API を Windows に厳格限定 |
| `crates/tvg-interfaces-web` | `axum 0.8`、`async-stream`、埋め込み `assets/dashboard.html`、MJPEG ストリーム | Web 改修時に ONNX やカメラの再コンパイルが不要 |
| `crates/tv-guard-app` | メインループ制御、`clap` CLI、macOS `clang_rt.osx` `build.rs` | `DirectML.dll` 出力や `Dockerfile` との互換性を維持 |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             ドメイン層：config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       インフラ層：YOLOv8n ONNX / DirectML 推論と NMS
│  ├─ tvg-infra-camera/       インフラ層：MSMF / RTSP / Mock カメラ取得
│  ├─ tvg-infra-actuators/    インフラ層：ADB / Roku / HTTP / Command、SAPI、オーバーレイ、Windows サービス、単一インスタンス
│  ├─ tvg-interfaces-web/     インターフェース層：Axum ローカル Web 管理画面、HTTP API、MJPEG プレビュー
│  └─ tv-guard-app/           起動エントリとオーケストレーション（main.rs / app.rs / build.rs）
├─ models/                    YOLOv8n モデル（yolov8n.onnx、AGPL-3.0）と MODEL_LICENSE.md
├─ assets/                    dashboard.html、ダッシュボード画面、ブロック画像
├─ docs/                      設計、デプロイ、API、対応範囲、検証、フィードバック、リリースノート
├─ scripts/                   モデル取得、ブロック画像生成、音声テスト、自動起動・ADB 設定スクリプト
├─ .github/workflows/         統合リリースワークフロー（release.yml）
├─ config.example.toml        設定サンプル（config.demo.toml / config.docker.toml も同梱）
├─ Dockerfile                 ヘッドレス RTSP/Mock イメージビルド
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 対応プラットフォームと配布物

[最新 Release](https://github.com/shuying-code/tv-guard/releases) からダウンロードできます（`SHA256SUMS.txt` 同梱）：

| プラットフォーム | 状態 | カメラ | 音声 / バックグラウンド | ビルド済み配布物 |
|---|---|---|---|---|
| **Windows x64** | ✅ 実機検証済み（ログオン起動） | MSMF USB（実機）/ RTSP / Mock | SAPI / ログオン起動またはサービス | `tv-guard-v*-win64.zip`（`DirectML.dll`・モデル同梱） |
| **macOS（Apple Silicon arm64）** | ✅ CI ビルド | RTSP（`ffmpeg` 必要）/ Mock | SAPI なし / Windows サービスなし | `tv-guard-v*-macos-arm64.tar.gz`（Intel 未提供） |
| **Linux x64** | ✅ CI ビルド | RTSP（`ffmpeg` 必要）/ Mock | SAPI なし / systemd 利用可 | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker**（任意） | CI ビルド | RTSP / Mock | 音声なし / USB なし | `ghcr.io/shuying-code/tv-guard:latest` |

> 本バージョンでは Linux V4L2 / macOS AVFoundation のネイティブ USB バックエンドは未対応です。macOS/Linux 配布物は RTSP/Mock 運用およびプロトコル検証向けです。

---

<a id="quick-start"></a>
## 🚀 クイックスタート

### Windows ビルド済みパッケージ

```powershell
# 1. USB カメラを確認しテストフレームを保存
.\tv-guard.exe probe-camera --grab probe.png

# 2. 設定ファイルをコピー・編集（最低限 [camera] と [[tv.targets]] を変更）
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. デーモンを起動して http://127.0.0.1:47831 を開く
.\tv-guard.exe run --config config.toml

# 4. バックグラウンド実行（USB はログオン時バックグラウンド起動を推奨、RTSP はサービス可）
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   （管理者権限）
# アンインストール：.\tv-guard.exe uninstall-startup  または  .\tv-guard.exe uninstall-service
```

### Docker（ヘッドレス RTSP / Mock）

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ マルチプラットフォームソースビルドと Android TV ADB 設定例を展開</b></summary>

**Rust 1.92+**（`edition = "2024"`）が必要です。モデルがない場合は `scripts/download-model.ps1` を実行してください。

```powershell
# Windows (MSVC、Visual Studio Build Tools が必要)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, macOS 13.4+ が必要)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Android TV / TV ボックス（ADB）設定例

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "リビングTVボックス"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE。効かない場合は 85（再生/一時停止トグル）
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

**Roku ECP**、**HTTP Webhook**（Home Assistant / Node-RED / ESP32）、**コマンドテンプレート**（HDMI-CEC / IR CLI）、**Mock** アダプターにも対応しており、制御失敗時は 10 秒ごとに自動リトライします。

</details>

---

<a id="config"></a>
## ⚙️ 設定と API

<details>
<summary><b>設定セクション・環境変数・データディレクトリ・Web API を展開</b></summary>

### 設定セクション（`config.example.toml`）

| セクション | 説明 |
|---|---|
| `[app]` | インスタンス名、データディレクトリ、起動時アーム、ログレベル |
| `[camera]` | `msmf` / `rtsp` / `mock`、デバイス番号、解像度、FPS、`ffmpeg_path` |
| `[detection]` | モデルパス、信頼度、NMS、スレッド数、間隔、`execution_provider`（`auto` / `cpu` / `directml`） |
| `[zone]` | 正規化近接ゾーンポリゴン、足元点判定、重なり閾値 |
| `[calibration]` | 地面ホモグラフィ、カメラ高、垂直視野角、成人参照ボックス |
| `[policy]` | 対象モード（`any_person` / `child_height` / `child_ratio`）、トリガー/猶予/解除/クールダウン時間 |
| `[voice]` | SAPI 音声パラメータと文言（非 Windows では `enabled = false`、`engine = "none"` が必須） |
| `[tv]` | 複数 TV アダプター配列（`android_adb` / `http` / `command` / `roku` / `mock`） |
| `[web]` | バインドアドレス、ポート（デフォルト `47831`）、認証トークン |
| `[logging]` / `[privacy]` | ログ出力先（デフォルト `logs`）、レベル。`retain_days` / `save_snapshots` は予約フィールド |

主な環境変数：`TV_GUARD_LOG`、`TV_GUARD_BENCH_IMAGE`、`LOCALAPPDATA` / `APPDATA` / `USERPROFILE`、`MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`、`CC`。

データディレクトリ：Windows のデフォルトは `%LOCALAPPDATA%\tv-guard`。Linux / macOS では `[app].data_dir` に絶対パスを明示してください。Docker は `/data/config.toml`。

### Web API（デフォルト `http://127.0.0.1:47831`）

`web.auth_token` が設定されている場合、`/` と `/api/stream.mjpg` 以外は `Authorization: Bearer <token>` が必要です。`/api/stream.mjpg` は `?token=<token>` を使用します。

| メソッド | エンドポイント | 説明 |
|---|---|---|
| `GET` | `/` | Web 管理画面（`assets/dashboard.html`） |
| `GET` | `/api/status` | システム状態（ステートマシン、アーム、カメラ、検出器、FPS、推論時間、TV 健全性、近接ゾーン） |
| `GET` | `/api/config` | マスク済み実行時設定 |
| `GET` | `/api/events?limit=50` | 直近イベントの JSON 配列 |
| `GET` | `/api/stream.mjpg` | ライブ MJPEG ストリーム（近接ゾーン・検出枠オーバーレイ付き） |
| `POST` | `/api/arm` / `/api/disarm` | アーム / ディスアーム（強制制御中はテレビを復帰） |
| `POST` | `/api/parent` / `/api/parent/clear` | 保護者モード開始（`{"minutes": 30}`）/ 解除 |
| `POST` | `/api/zone` | 近接ゾーンポリゴンを `config.toml` に保存 |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | 音声 / 一時停止 / ブロック / 再開テスト |

詳細は [docs/API.md](docs/API.md) を参照してください。

</details>

---

<a id="verification"></a>
## 🧪 検証とプライバシー

- **Windows 実機検証**：ユニットテスト 25 件通過。実 USB/MSMF カメラで「近接トリガー → 音声リマインド → 一時停止/ブロック → 離脱後再開」の全工程を確認。ログオン隠し起動、単一インスタンス排他、失敗時 10 秒リトライを検証済み。
- **未検証範囲**：Android TV ボックス ADB、Roku、HTTP Webhook、HDMI-CEC、RTSP カメラは実機環境での検証が必要です。
- **プライバシー**：映像フレームはメモリ内のみ処理し、デフォルトで録画・撮影・送信を行いません。顔認識や embedding 保存はなく、デフォルトではループバックのみ待ち受けます。

---

<a id="faq"></a>
## ❓ よくある質問

<details>
<summary><b>「子どもかどうか」を判定できますか？なぜ顔認識を使わないのですか？</b></summary>
単一の RGB 画像から年齢を確実に推定できないため、デフォルトの <code>any_person</code> が最も安定します（<code>child_height</code> / <code>child_ratio</code> はヒューリスティックです）。全身検出なら後ろ向き・横向き・うつむき・しゃがみも検出でき、顔特徴量を保存する必要もありません。
</details>

<details>
<summary><b>Windows サービスモードで USB カメラが見えないのはなぜですか？</b></summary>
Windows サービスは Session 0 で動作するため、一部 USB カメラはセッションを跨いでアクセスできません。USB カメラには <code>install-startup</code>、RTSP にはサービスモードを推奨します。
</details>

<details>
<summary><b>macOS / Linux で USB カメラを直接使用できますか？</b></summary>
本バージョンでは不可です。macOS/Linux 配布物は RTSP/Mock 向けで、MSMF/SAPI/Windows サービスを含みません。
</details>

<details>
<summary><b>Android ボックスで一時停止キーが効かない場合は？</b></summary>
<code>pause_keycode = 85</code> を試すか、<code>cmd media_session dispatch pause/play</code> のコマンドテンプレートに切り替えてください。
</details>

<details>
<summary><b>モデルは商用利用できますか？</b></summary>
コードは MIT ライセンスですが、<code>models/yolov8n.onnx</code> は Ultralytics YOLOv8n 由来で AGPL-3.0 です。商用配布前にライセンスを確認するか互換モデルへ差し替えてください。詳細は <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a> をご覧ください。
</details>

---

<a id="docs"></a>
## 📚 ドキュメントとライセンス

<details>
<summary><b>ドキュメント一覧を展開</b></summary>

| ファイル | 内容 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 全体アーキテクチャ、検出/距離判定、ゾーン校正、TV アダプター、ステートマシン、プライバシー、障害復旧 |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | カメラ設置、ADB、ゾーン校正、バックグラウンド実行、検証チェックリスト |
| [docs/API.md](docs/API.md) | Web API リファレンス |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows / macOS / Linux / Docker の対応範囲と既知の制限 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows 実機検証結果、テスト内容、未検証範囲 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 リリースノート |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n モデルライセンス説明（AGPL-3.0） |

</details>

<a id="community"></a>
## 🤝 コントリビューションとフィードバック

不具合報告やご要望は [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose) へお寄せください。投稿前に [フィードバックガイド](docs/FEEDBACK.md) をご確認ください。

- 📜 [変更履歴](CHANGELOG.md) · 🤝 [コントリビューションガイド](CONTRIBUTING.md) · 🔐 [セキュリティポリシー](SECURITY.md) · ⚖️ [行動規範](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 コントリビューターとトレンド

<a href="https://github.com/shuying-code/tv-guard/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/tv-guard" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/tv-guard&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/tv-guard&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/tv-guard&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/tv-guard&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ <b>TV Guard</b> がお子さまの目の健康づくりに役立ったら、ぜひ Star をお願いします！</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">その他のオープンソース (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ トップへ戻る</a>)</p>
