<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard 電視護眼守衛" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard 電視護眼守衛</h1>

  <p><b>本地優先的兒童電視距離守護系統 · YOLOv8n ONNX 全人體偵測</b><br />
  進入電視近區先語音提醒；寬限期後仍未離開就暫停並遮擋電視，離開後自動恢復播放。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.92%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>核心亮點</b></a> ·
    <a href="#preview"><b>介面預覽</b></a> ·
    <a href="#architecture"><b>架構設計</b></a> ·
    <a href="#platforms"><b>平台與下載</b></a> ·
    <a href="#quick-start"><b>快速開始</b></a> ·
    <a href="#config"><b>設定與 API</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>意見回饋</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 下載最新版</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/DEPLOYMENT.md">📖 部署指南</a> ·
    <a href="CHANGELOG.md">📜 更新日誌</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目錄導覽</kbd></summary>
  <ul>
  <li><a href="#highlights">核心亮點</a></li>
  <li><a href="#preview">介面預覽</a></li>
  <li><a href="#architecture">架構設計</a></li>
  <li><a href="#platforms">平台與下載</a></li>
  <li><a href="#quick-start">快速開始</a></li>
  <li><a href="#config">設定與 API</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">意見回饋</a></li>
  <li><a href="#contributors-trends">貢獻者與趨勢</a></li>
  </ul>
</details>

---

> [!TIP]
> **隱私優先 · 零雲端上傳**  
> 無帳號、無訂閱、無遙測、無雲端上傳。預設只監聽 `127.0.0.1:47831`，視訊影格只在記憶體中處理，不做人臉辨識、不建立身分檔案。

---

<a id="highlights"></a>
## ✨ 核心亮點

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 YOLOv8n 全人體偵測</h3>
      <p>偵測 COCO <code>person</code> 類別而非僅人臉——背對、側對、蹲坐或低頭也能可靠識別進入近區的孩子；Windows 優先使用 DirectML GPU 加速，異常時自動回退 CPU。</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 多邊形近區 + 分級狀態機</h3>
      <p>在主控台畫面點選 4–8 個點圍出危險區，依人體框底部中心（腳點）判定；嚴格執行 <code>監控 → 語音提醒 → 暫停/遮擋 → 冷卻 → 恢復</code>。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 多轉接器電視控制與遮擋</h3>
      <p>支援 Android TV / 電視盒 ADB、Roku ECP、通用 HTTP Webhook、指令範本（HDMI-CEC / 紅外線）；可返回主畫面、亮度歸零或顯示本地遮擋圖片。</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ 零延遲單槽 + 故障自動恢復</h3>
      <p>單槽最新影格快取避免排隊延遲；無瀏覽器觀看時不做 MJPEG 編碼；強制動作前落盤 <code>runtime-state.json</code>，異常重啟後自動恢復電視。</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>
## 🖼️ 介面預覽

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="TV Guard 本地 Web 主控台" />
      <br /><sub><b>本地 Web 主控台</b> · 即時 MJPEG 預覽 / 近區標定 / 家長模式 / 事件流</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="遮擋畫面範例" />
      <br /><sub><b>遮擋畫面範例</b> · Android 電視盒 <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> 預設連線 `http://127.0.0.1:47831`；若改為 `0.0.0.0` 監聽，必須設定 `web.auth_token`，否則程式將拒絕啟動。

---

<a id="architecture"></a>
## 🏗️ 架構設計

**偵測與執行流程**

```mermaid
flowchart LR
    Cam["攝影機擷取 (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX 全人體偵測 + IoU 追蹤"]
    Det --> Zone["近區多邊形判斷 (腳點 / 重疊比例)"]
    Zone --> FSM["狀態機 (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["中文語音提醒 (Windows SAPI)"]
    FSM --> TV["電視控制 (ADB / Roku / HTTP / Command)"]
    FSM --> Web["本地 Web 主控台 (MJPEG / API / 標定)"]
```

**6-Crate 並行 Cargo Workspace & DDD 四層架構**

```mermaid
flowchart BT
    subgraph L0["L0: 純領域幾何 / 策略 / 設定 (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: 4 路硬體 / 視覺 / Web 並行編譯層"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: 守護主迴圈與 CLI 入口"]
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

### 技術堆疊總覽

| 層級 | 技術 / 說明 |
|---|---|
| 推論引擎 | `ort 2.0.0-rc.15`（ONNX Runtime + Windows `directml` GPU 加速），模型 `models/yolov8n.onnx` |
| 攝影機擷取 | `nokhwa 0.10.11`（Windows MSMF USB）、`ffmpeg` 子行程（RTSP）、Mock |
| 影像處理 | `image 0.25`（PNG/JPEG 編解碼、疊加） |
| Web 框架 | `axum 0.8` + `async-stream 0.3`（REST API、MJPEG 串流、主控台託管） |
| 非同步執行時期 | `tokio 1.54`（多執行緒、定時、行程、網路、檔案、訊號） |
| HTTP / 序列化 | `reqwest 0.12`（`rustls-tls`）、`serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| 系統整合 | `windows-service 0.8.1`、`windows-sys 0.61`（SAPI 音訊播放、JobObject、單一執行個體互斥） |
| 容器（可選） | `Dockerfile`（無頭 RTSP/Mock 映像檔） |

<details>
<summary><b>🧩 展開檢視 Crate 拆分細節與專案目錄結構</b></summary>

| 層級 / Crate | 隔離的重相依或解耦邊界 | 直接效益 |
|---|---|---|
| `crates/tvg-domain` | TOML 設定、幾何、近區策略、IoU 軌跡追蹤、事件/狀態模型與 trait | 零硬體/網路重相依，支援亞秒級 `cargo test -p tvg-domain` |
| `crates/tvg-infra-vision` | YOLOv8n ONNX 偵測器；隔離 `ort`、`cfg(windows)` `directml`、`image` | 與攝影機、執行器、Web 4 路並行編譯 |
| `crates/tvg-infra-camera` | MSMF/RTSP/Mock 擷取；隔離 `cfg(windows)` `nokhwa` | Linux Docker / macOS RTSP/Mock 建置乾淨無 Windows 相依 |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command、SAPI、疊加、Windows 服務、單一執行個體 | 平台系統 API 嚴格限定在 Windows |
| `crates/tvg-interfaces-web` | `axum 0.8`、`async-stream`、內嵌 `assets/dashboard.html`、MJPEG 串流 | 修改 Web 跳過 ONNX 與攝影機重編 |
| `crates/tv-guard-app` | 主迴圈編排、`clap` CLI、macOS `clang_rt.osx` `build.rs` | 保持 `DirectML.dll` 輸出與 `Dockerfile` 零改動相容 |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             領域層：config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       基礎設施層：YOLOv8n ONNX / DirectML 推論與 NMS
│  ├─ tvg-infra-camera/       基礎設施層：MSMF / RTSP / Mock 攝影機擷取
│  ├─ tvg-infra-actuators/    基礎設施層：ADB / Roku / HTTP / Command、SAPI、疊加、Windows 服務、單一執行個體
│  ├─ tvg-interfaces-web/     介面層：Axum 本地 Web 主控台、HTTP API 與 MJPEG 預覽
│  └─ tv-guard-app/           啟動入口與編排（main.rs / app.rs / build.rs）
├─ models/                    YOLOv8n 模型（yolov8n.onnx，AGPL-3.0）與 MODEL_LICENSE.md
├─ assets/                    dashboard.html、主控台截圖、遮擋畫面
├─ docs/                      設計、部署、API、平台邊界、驗收、回饋與發佈說明
├─ scripts/                   模型下載、遮擋圖產生、語音測試、啟動項與 ADB 設定指令碼
├─ .github/workflows/         統一發佈工作流程（release.yml）
├─ config.example.toml        設定範例（另含 config.demo.toml / config.docker.toml）
├─ Dockerfile                 無頭 RTSP/Mock 映像檔建置
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

<a id="platforms"></a>
## 💻 支援的平台與產物

前往 [最新 Release](https://github.com/shuying-code/tv-guard/releases) 下載（含 `SHA256SUMS.txt`）：

| 平台 | 狀態 | 攝影機 | 語音 / 背景執行 | 預編譯產物 |
|---|---|---|---|---|
| **Windows x64** | ✅ 實機驗證（登入啟動） | MSMF USB（實機）/ RTSP / Mock | SAPI 中文 / 登入啟動或服務 | `tv-guard-v*-win64.zip`（含 `DirectML.dll` 與模型） |
| **macOS（Apple Silicon arm64）** | ✅ CI 建置 | RTSP（需 `ffmpeg`）/ Mock | 無 SAPI / 無 Windows 服務 | `tv-guard-v*-macos-arm64.tar.gz`（未提供 Intel） |
| **Linux x64** | ✅ CI 建置 | RTSP（需 `ffmpeg`）/ Mock | 無 SAPI / 可用 systemd | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker**（可選） | CI 建置 | RTSP / Mock | 無音訊 / 無 USB | `ghcr.io/shuying-code/tv-guard:latest` |

> 本版本不新增 Linux V4L2 / macOS AVFoundation 原生 USB 後端；macOS/Linux 產物面向 RTSP/Mock 部署與通訊協定聯調。

---

<a id="quick-start"></a>
## 🚀 快速開始

### Windows 預編譯包

```powershell
# 1. 檢查 USB 攝影機並擷取影格
.\tv-guard.exe probe-camera --grab probe.png

# 2. 複製並編輯設定（至少修改 [camera] 與 [[tv.targets]]）
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. 啟動守護行程並開啟 http://127.0.0.1:47831
.\tv-guard.exe run --config config.toml

# 4. 背景執行（USB 攝影機建議登入隱藏啟動；RTSP 可安裝為 Windows 服務）
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   （系統管理員）
# 移除：.\tv-guard.exe uninstall-startup  或  .\tv-guard.exe uninstall-service
```

### Docker（無頭 RTSP / Mock）

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ 展開檢視多平台原始碼建置與 Android TV ADB 設定範例</b></summary>

需要 **Rust 1.92+**（`edition = "2024"`）。模型缺失時可執行 `scripts/download-model.ps1`。

```powershell
# Windows (MSVC，需 Visual Studio Build Tools)
cargo build --release
```

```bash
# macOS (Apple Silicon arm64, 需 macOS 13.4+)
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get update && sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

#### Android TV / 電視盒（ADB）設定範例

```powershell
adb connect 192.168.1.23:5555
adb devices
```

```toml
[[tv.targets]]
type = "android_adb"
name = "客廳電視盒"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE；無效可改 85（播放/暫停切換）
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

同時支援 **Roku ECP**、**HTTP Webhook**（Home Assistant / Node-RED / ESP32）、**指令範本**（HDMI-CEC / 紅外線 CLI）與 **Mock** 轉接器，控制失敗每 10 秒自動重試。

</details>

---

<a id="config"></a>
## ⚙️ 設定與 API

<details>
<summary><b>展開檢視設定區段、環境變數、資料目錄與 Web API 端點</b></summary>

### 設定區段（`config.example.toml`）

| 區段 | 說明 |
|---|---|
| `[app]` | 執行個體名稱、資料目錄、啟動即布防、記錄檔等級 |
| `[camera]` | `msmf` / `rtsp` / `mock`、裝置序號、解析度、影格率、`ffmpeg_path` |
| `[detection]` | 模型路徑、信心值、NMS、執行緒數、偵測間隔、`execution_provider`（`auto` / `cpu` / `directml`） |
| `[zone]` | 正規化近區多邊形、腳點判定、重疊閾值 |
| `[calibration]` | 地面單應性、攝影機高度、垂直視場角、成人參考框 |
| `[policy]` | 目標模式（`any_person` / `child_height` / `child_ratio`）、觸發/寬限/清空/冷卻時間 |
| `[voice]` | SAPI 語音參數與提醒文案（非 Windows 須設 `enabled = false`、`engine = "none"`） |
| `[tv]` | 多目標電視轉接器陣列（`android_adb` / `http` / `command` / `roku` / `mock`） |
| `[web]` | 監聽位址、連接埠（預設 `47831`）、存取 Token |
| `[logging]` / `[privacy]` | 記錄檔目錄（預設 `logs`）、等級；`retain_days` / `save_snapshots` 為預留欄位 |

常用環境變數：`TV_GUARD_LOG`、`TV_GUARD_BENCH_IMAGE`、`LOCALAPPDATA` / `APPDATA` / `USERPROFILE`、`MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`、`CC`。

資料目錄：Windows 預設 `%LOCALAPPDATA%\tv-guard`；Linux / macOS 需在 `[app].data_dir` 明確填寫絕對路徑；Docker 為 `/data/config.toml`。

### Web API（預設 `http://127.0.0.1:47831`）

若設定了 `web.auth_token`，除 `/` 與 `/api/stream.mjpg` 外需攜帶 `Authorization: Bearer <token>`；`/api/stream.mjpg` 使用 `?token=<token>`。

| 方法 | 端點 | 說明 |
|---|---|---|
| `GET` | `/` | Web 主控台頁面（`assets/dashboard.html`） |
| `GET` | `/api/status` | 系統狀態（狀態機、布防、攝影機、偵測器、FPS、推論耗時、電視健康度、近區多邊形） |
| `GET` | `/api/config` | 脫敏後的執行設定 |
| `GET` | `/api/events?limit=50` | 最近事件 JSON 陣列 |
| `GET` | `/api/stream.mjpg` | 即時 MJPEG 視訊串流（疊加近區與偵測框） |
| `POST` | `/api/arm` / `/api/disarm` | 布防 / 撤防（強制執行中則恢復電視） |
| `POST` | `/api/parent` / `/api/parent/clear` | 進入（`{"minutes": 30}`）/ 退出家長模式 |
| `POST` | `/api/zone` | 將近區多邊形儲存至 `config.toml` |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | 測試語音 / 暫停 / 遮擋 / 恢復 |

完整說明見 [docs/API.md](docs/API.md)。

</details>

---

<a id="verification"></a>
## 🧪 驗收與隱私

- **Windows 實機驗證**：25 個單元測試通過；真實 USB/MSMF 攝影機跑通「近區觸發 → 語音提醒 → 暫停/遮擋 → 離開恢復」完整鏈路；登入隱藏啟動、單一執行個體互斥、失敗 10 秒重試已實測。
- **未實機驗證**：Android TV 電視盒 ADB、Roku、HTTP Webhook、HDMI-CEC、RTSP 攝影機需依實際裝置聯調。
- **隱私**：影格只在記憶體中處理，預設不錄影不截圖不上傳；不做人臉辨識不存 embedding；預設僅監聽本機迴環位址。

---

<a id="faq"></a>
## ❓ 常見問題

<details>
<summary><b>能判斷「這是不是兒童」嗎？為什麼不用人臉辨識？</b></summary>
單張 RGB 影像無法可靠判斷年齡，預設 <code>any_person</code> 最穩（<code>child_height</code> / <code>child_ratio</code> 為啟發式）。全人體偵測能識別背對、側對、低頭和蹲坐的孩子，也避免擷取人臉特徵。
</details>

<details>
<summary><b>Windows 服務模式為什麼看不到 USB 攝影機？</b></summary>
Windows 服務執行於 Session 0，部分 USB 攝影機無法跨工作階段存取；家用 USB 請用 <code>install-startup</code>，RTSP 再使用服務模式。
</details>

<details>
<summary><b>macOS / Linux 能直接使用 USB 攝影機嗎？</b></summary>
本版本不能。macOS/Linux 產物面向 RTSP/Mock，不含 MSMF/SAPI/Windows 服務。
</details>

<details>
<summary><b>Android 電視盒暫停鍵無效怎麼辦？</b></summary>
嘗試 <code>pause_keycode = 85</code>，或改用 <code>cmd media_session dispatch pause/play</code> 指令範本。
</details>

<details>
<summary><b>模型可以商用嗎？</b></summary>
程式碼為 MIT；<code>models/yolov8n.onnx</code> 來自 Ultralytics YOLOv8n，採用 AGPL-3.0。商業散佈前請確認模型授權或替換為授權相容的模型，詳見 <a href="models/MODEL_LICENSE.md">models/MODEL_LICENSE.md</a>。
</details>

---

<a id="docs"></a>
## 📚 文件與授權

<details>
<summary><b>展開檢視完整文件索引</b></summary>

| 檔案 | 內容 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 整體架構、偵測/距離判定、近區標定、電視適配、狀態機、隱私與故障恢復 |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | 攝影機擺放、ADB、近區標定、背景執行與驗收清單 |
| [docs/API.md](docs/API.md) | Web API 介面 |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows / macOS / Linux / Docker 支援邊界與已知限制 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows 實機驗收、測試結果與未驗證邊界 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用回饋指南 |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 發佈說明 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n 模型授權說明（AGPL-3.0） |

</details>

<a id="community"></a>
## 🤝 參與貢獻與回饋

歡迎前往 [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose) 回報問題，提交前請先閱讀 [使用回饋指南](docs/FEEDBACK.md)。

- 📜 [更新日誌](CHANGELOG.md) · 🤝 [貢獻指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行為準則](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 貢獻者與趨勢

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
  <p>⭐ 如果 <b>TV Guard</b> 守護了你家孩子的用眼健康，歡迎點一顆 Star 支持！</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多開源專案 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回頂部</a>)</p>
