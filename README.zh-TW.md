# TV Guard 電視護眼守衛

<p align="center">🌐 <b>語言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**本機優先的兒童電視距離守護系統。** 透過攝影機偵測進入電視近區的人體目標，先語音提醒；寬限期後仍未離開即暫停並遮擋電視，離開後自動恢復播放。

> 無帳號、無訂閱、無遙測、無雲端上傳。預設僅監聽 `127.0.0.1:47831`，影格僅於記憶體中處理。

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![TV Guard 本機控制台](assets/screenshot-dashboard.png)

---

## 為什麼選擇 tv-guard

孩子看電視常不自覺往前靠近，容易加重用眼負擔。TV Guard 使用一般攝影機持續監測電視前方區域：

1. **辨識進入近區的人體**（不只是找人臉，背對、側對、蹲坐或低頭都能偵測）；
2. **先語音提醒**：「小朋友，離電視遠一點」；
3. **寬限期後仍未離開**：暫停播放，並可用主畫面、黑屏/亮度或圖片遮蔽電視；
4. **離開安全距離並穩定一段時間**：自動恢復播放；
5. **全程背景執行、本機優先**：無帳號、無雲端上傳，本機 Web 控制台可即時預覽、標定近區與測試電視控制。

### 為什麼不是「只做人臉偵測」

兒童常背對電視、側坐、蹲在地上或低頭玩玩具，人臉偵測容易大量漏檢。TV Guard 主流程採用**全人體偵測**；僅以人體框與近區幾何關係判定觸發。單張 RGB 畫面無法可靠判斷年齡，預設 `target_mode = "any_person"` 最穩定；`child_height` / `child_ratio` 僅作為可選啟發式選項並標註誤差限制。

---

## 功能

- **YOLOv8n ONNX 全人體偵測**：COCO `person` 類別，支援背對/側對/低頭場景；人臉不作為主判定鏈路。
- **多邊形近區 + 腳點判定**：在畫面上點選 4–8 個點框出電視前危險區，依人體框底部中心判定站位。
- **分級狀態機**：`監控 → 語音提醒 → 暫停/遮擋 → 冷卻 → 恢復`，支援防抖、重複提醒與恢復冷卻。
- **電視/機上盒控制**：Android TV/機上盒 ADB、Roku ECP、通用 HTTP Webhook、任意命令範本（HDMI-CEC/紅外線等）。
- **遮擋模式**：Android 機上盒支援回主畫面、亮度歸零、圖片遮罩；HTTP/命令轉接器可串接遮罩 APK 與智慧家庭情境。
- **中文語音提醒**：Windows SAPI 預先產生 WAV 快取，非同步播放不阻塞偵測。
- **本機 Web 控制台**：即時 MJPEG 預覽、近區編輯、狀態卡、事件流、測試語音/暫停/遮擋/恢復、家長模式。
- **背景執行**：Windows 登入隱藏啟動（工作排程器 + 啟動資料夾回退，已實測）或 Windows 服務（已實作，未獨立實機驗收）；單實例互斥避免重複啟動。
- **故障恢復**：執行強制動作前落盤 `runtime-state.json`，異常結束後重啟自動恢復電視。
- **隱私保護**：預設不錄影、不落地截圖、不上傳、不存人臉；控制台預設僅限本機迴路存取。

---

## 技術棧與架構

| 層 | 技術 / 說明 |
|---|---|
| 推論引擎 | `ort 2.0.0-rc.15`（ONNX Runtime + Windows `directml` GPU 加速），模型 `models/yolov8n.onnx` |
| 攝影機擷取 | `nokhwa 0.10.11`（Windows MSMF USB）、`ffmpeg` 子行程（RTSP）、Mock |
| 影像處理 | `image 0.25`（PNG/JPEG 編解碼與疊加） |
| Web 框架 | `axum 0.8` + `async-stream 0.3`（REST API、MJPEG 串流、控制台託管） |
| 非同步執行期 | `tokio 1.54`（多執行緒、定時、行程、網路、檔案、信號） |
| HTTP 用戶端 | `reqwest 0.12`（`rustls-tls`，Webhook / Roku ECP） |
| 設定與序列化 | `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| 並行與基礎工具 | `parking_lot 0.12`、`chrono 0.4`、`rand 0.8`、`sha2 0.10`、`anyhow`、`async-trait` |
| 日誌 | `tracing` / `tracing-subscriber` / `tracing-appender` |
| Windows 系統整合 | `windows-service 0.8.1`、`windows-sys 0.61`（SAPI 音訊播放、JobObject、單實例互斥） |
| 容器（可選） | `Dockerfile`（無頭 RTSP/Mock 映像） |

**6-Crate 並行 Cargo Workspace & DDD 四層架構**

```text
tv-guard-app (組合根 / 應用編排 / CLI 入口)
      │
      ├──► tvg-interfaces-web   (介面層：Axum HTTP 路由、API 與 MJPEG 控制台)
      ├──► tvg-infra-vision     (基礎設施層：YOLOv8n ONNX / DirectML 推論與 NMS)
      ├──► tvg-infra-camera     (基礎設施層：MSMF USB / FFmpeg RTSP / Mock 擷取)
      └──► tvg-infra-actuators  (基礎設施層：ADB / Roku / HTTP / Command / SAPI / 疊加 / 服務 / 單實例)
                    │
                    ▼
              tvg-domain (領域層：config / event / frame / geometry / policy / state / tracker / traits)
```

### 工作流程

```text
攝影機擷取（MSMF USB / FFmpeg RTSP / Mock）
        │
        ▼
YOLOv8n ONNX 全人體偵測 → IoU 軌跡平滑
        │
        ▼
近區多邊形判斷（腳點 / 重疊比例）→ 穩定觸發
        │
        ▼
狀態機：Monitoring → Warning → Enforcing → Cooldown → Monitoring
        │              │            │
        │              │            └─ ADB / Roku / HTTP / Command 恢復
        │              └─ 中文語音提醒（SAPI）
        └─ Web 控制台狀態 / 事件 / 近區標定
```

### 暫停與畫面遮擋

除了發送暫停鍵，TV Guard 還可以用本機圖片遮蔽電視：

![遮擋畫面範例](assets/block-screen.png)

- Android 機上盒：`block_mode = "image"` 顯示 `assets/block-screen.png`（需 ROM 支援 `file://` URI，失敗自動回退 Home）；
- Android 機上盒：`block_mode = "home"` / `"brightness"` 回主畫面或黑屏；
- HTTP / 命令轉接器：可呼叫遮罩 APK、智慧家庭情境或 HDMI-CEC 切換輸入。

### 效能設計

- **只處理最新影格**：單槽最新影格快取，偵測較慢時自動丟棄舊影格，避免延遲累積。
- **推論限頻**：`detection.interval_ms` 控制偵測頻率（預設 100ms，約 10 FPS）。
- **Windows GPU 加速**：`execution_provider = "auto"` 啟動時實測 DirectML 與 CPU 延遲，優先 GPU 並在異常時自動回退 CPU。
- **預覽按需編碼**：MJPEG 預覽於獨立執行緒執行，無瀏覽器觀看時不做疊加與 JPEG 編碼。
- **零整影格複製前處理**：重用輸入緩衝直接完成 letterbox + 正規化。

### 為什麼按 Crate（套件）劃分 —— Cargo Workspace 多 Crate 並行

在 Rust 中，**Cargo Workspace 多 Crate 並行**是優化編譯速度與可維護性最通用、投資報酬率（ROI）最高的做法。Cargo 的併發排程與增量快取單位是 **Crate**（而非單一 `.rs` 檔案）：單一 Crate 內前端型別檢查與借用檢查為單執行緒，修改任一檔案就會重編整包；拆成寬扁 DAG 的 Workspace 後，下游 Crate 只要上游產出 `.rmeta` 中繼資料就能並行編譯，無須等待 LLVM 程式碼產生。搭配 `default-members = ["crates/tv-guard-app"]`、`[target.'cfg(...)'.dependencies]` 條件依賴與分層設定（`[profile.dev]` 的 `debug = "line-tables-only"` 與依賴 `opt-level = 2`、`[profile.release-fast]`、以及 `[profile.release]` 的 `lto = "thin"` 即 `thin LTO`），冷編譯與增量開發效率都能明顯提升。

`tv-guard` 原本將 5 套異質原生/非同步堆疊（`ort` DirectML、`nokhwa` MSMF、`reqwest`、`axum 0.8`、`windows-service`/`windows-sys`）放在同一個編譯單元，並存在 `domain/state.rs -> infrastructure` 舊反向依賴。現在的 6 個 Workspace 成員（`default-members = ["crates/tv-guard-app"]`）明確隔離這些邊界：

```mermaid
flowchart BT
    subgraph L0["L0: 純領域幾何 / 策略 / 設定 (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: 4 路硬體 / 視覺 / Web 並行編譯層"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: 守護主迴圈與 CLI 入口 (default-members)"]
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

| 層 / Crate | 隔離的重依賴或解耦邊界 | 直接效益 |
|---|---|---|
| `crates/tvg-domain`（領域層） | 集中 TOML 設定結構、`config.example.toml`、幾何、近區策略、IoU 追蹤器、事件/狀態模型與硬體 trait；零硬體/網路重依賴 | 打破 `domain/state.rs -> infrastructure` 反向依賴，約 1s 產出 `.rmeta`，支援亞秒級離線演算法單元測試 |
| `crates/tvg-infra-vision`（基礎設施層） | YOLOv8n ONNX 偵測器；隔離 `ort`、`[target.'cfg(windows)'.dependencies]` `directml` 與 `image` | 與攝影機、執行器、Web 4 路並行編譯，推論改動不波及其他層 |
| `crates/tvg-infra-camera`（基礎設施層） | MSMF/RTSP/Mock 擷取；隔離 `[target.'cfg(windows)'.dependencies]` `nokhwa`（`input-msmf`） | 與其他 3 個外圍 Crate 並行；Linux Docker / macOS RTSP/Mock 建置維持乾淨 |
| `crates/tvg-infra-actuators`（基礎設施層） | ADB/Roku/HTTP/Command 電視控制、SAPI 音訊、疊加、Windows 服務、單實例；隔離 `reqwest` 與 `cfg(windows)` `windows-service`/`windows-sys` | 與推論、攝影機、Web 並行；Windows 系統 API 嚴格隔離 |
| `crates/tvg-interfaces-web`（介面層） | 隔離 `axum 0.8`、`async-stream`、內嵌 `assets/dashboard.html`、REST API 與 MJPEG 串流 | 與 3 個基礎設施 Crate 4 路並行，解耦前端與硬體 |
| `crates/tv-guard-app`（套件與執行檔：`tv-guard`） | 主迴圈編排、`clap` CLI、macOS `clang_rt.osx` `build.rs` | 維持 `DirectML.dll` 輸出與 `Dockerfile` 零改動相容 |

**增量與跨平台建置效益**

- **修改 Web 略過重依賴**：編輯 `assets/dashboard.html` 或 Web API 僅重編 `tvg-interfaces-web` 與 `tv-guard-app`，略過 ONNX 與攝影機 Crate。
- **純演算法離線快測**：執行 `cargo test -p tvg-domain` 即可在亞秒內驗證幾何、策略、IoU 追蹤與狀態機。
- **跨平台 CI 乾淨穩定**：嚴格的 `cfg(windows)` 隔離讓 Linux Docker 與 macOS CI 不受 Windows 專屬依賴影響。
- **零改動相容既有流程**：`default-members = ["crates/tv-guard-app"]` 維持預設建置入口，並相容 `DirectML.dll` 與 `Dockerfile`。

---

## Web 控制台

預設 `http://127.0.0.1:47831`（前端位於 `assets/dashboard.html`）：

- **狀態卡**：布防狀態、攝影機、偵測器、FPS、推論耗時、電視轉接器健康度；
- **即時預覽**：MJPEG 串流 + 近區多邊形 + 偵測框疊加；
- **近區標定**：4–8 點多邊形拖曳編輯並寫入 `config.toml`；
- **控制與自檢**：布防/撤防、家長模式、測試語音/暫停/遮擋/恢復；
- **事件流**：最近狀態變化與錯誤紀錄。

若改為 `0.0.0.0` 監聽，必須設定 `web.auth_token`，否則拒絕啟動。

---

## 支援的平台

| 平台 | 狀態 | 攝影機 | 語音 | 背景執行 | 說明 |
|---|---|---|---|---|---|
| **Windows x64** | ✅ 實機驗證（登入啟動）；Windows 服務未獨立驗收 | MSMF USB（實機）/ RTSP / Mock | SAPI 中文 | 登入啟動（已實測）/ Windows 服務（已實作） | 推薦家用平台，Release 含 `tv-guard.exe` + `DirectML.dll` + 模型 |
| **macOS（Apple Silicon arm64）** | ✅ CI 建置 | RTSP / Mock | 無（SAPI 僅 Windows） | 無 Windows 服務 | **不含原生 MSMF USB、SAPI、Windows 服務**；RTSP 需 `ffmpeg`；未提供 Intel x86_64 預編包 |
| **Linux x64** | ✅ CI 建置 | RTSP / Mock | 無（SAPI 僅 Windows） | 無 Windows 服務 | **不含原生 MSMF USB、SAPI、Windows 服務**；RTSP 需 `ffmpeg`；可用 systemd 託管 |
| **Docker**（可選） | CI 建置（未實機執行） | RTSP / Mock | 無音訊 | 容器編排 | 僅限無頭 RTSP/Mock；**無 USB、無音訊、無 Windows 服務** |

---

## 建置

需要 **Rust 1.92+**（`edition = "2024"`）。模型位於 `models/yolov8n.onnx`；缺失時可執行 `scripts/download-model.ps1`。

### Windows（MSVC）

```powershell
# 需 Visual Studio Build Tools（含 C++ 與 Windows SDK）
cargo build --release
```

### macOS（Apple Silicon arm64，macOS 13.4+）

```bash
xcode-select --install
export MACOSX_DEPLOYMENT_TARGET=13.4
export RUSTFLAGS="-C link-arg=-mmacosx-version-min=13.4"
cargo build --release
```

### Linux（Debian/Ubuntu）

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config ffmpeg
cargo build --release
```

---

## 預編譯 / 跨平台產物

- **Releases**：<https://github.com/shuying-code/tv-guard/releases>
- **Windows x64**：`tv-guard-v*-win64.zip`
- **macOS arm64**：`tv-guard-v*-macos-arm64.tar.gz`（RTSP/Mock）
- **Linux x64**：`tv-guard-v*-linux-x64.tar.gz`（RTSP/Mock）
- **SHA256SUMS**：每個 Release 自動附上 `SHA256SUMS.txt`
- **統一發布工作流**：`.github/workflows/release.yml`（`Release Build`）支援手動觸發（自動遞增 `vXX.XX.XX` 標籤）與 `vXX.XX.XX` 標籤觸發，並行建置三平台產物與 GHCR 映像並產出 `SHA256SUMS.txt`。

### 容器映像（GHCR，無頭 RTSP 可選）

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

---

## 使用

### Windows 快速開始

```powershell
.\tv-guard.exe probe-camera --grab probe.png
Copy-Item config.example.toml config.toml
notepad config.toml
.\tv-guard.exe run --config config.toml
```

開啟 <http://127.0.0.1:47831> 標定 4–8 點近區並測試語音/暫停/遮擋/恢復。背景執行：

```powershell
.\tv-guard.exe install-startup --config config.toml   # USB 攝影機推薦
.\tv-guard.exe install-service --config config.toml   # RTSP 攝影機（系統管理員）
.\tv-guard.exe uninstall-startup
.\tv-guard.exe uninstall-service
```

### macOS / Linux（RTSP / Mock）

```bash
cp config.example.toml config.toml
# 設定 backend = "rtsp"、rtsp_url 與 [voice] enabled = false
cargo build --release
./target/release/tv-guard run --config config.toml
```

### Android TV / 電視盒（ADB）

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
pause_keycode = 127
play_keycode = 126
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

亦支援 **Roku（ECP）**、**HTTP Webhook**、**命令範本（HDMI-CEC / 紅外線）** 與 **Mock** 轉接器；控制失敗每 10 秒自動重試。

---

## 設定

完整範例見 `config.example.toml`（另有 `config.demo.toml`、`config.docker.toml`）：

| 段落 | 說明 |
|---|---|
| `[app]` | 實例名稱、資料目錄、啟動即布防、日誌等級 |
| `[camera]` | `msmf` / `rtsp` / `mock`、裝置序號、解析度、FPS、`ffmpeg_path` |
| `[detection]` | 模型路徑、信心值、NMS、執行緒數、偵測間隔、`execution_provider` |
| `[zone]` | 正規化近區多邊形、腳點判定、重疊閾值 |
| `[calibration]` | 地面單應性、相機高度、垂直視場角、成人參考框 |
| `[policy]` | 目標模式、觸發/寬限/清空/冷卻時間 |
| `[voice]` | SAPI 語音參數與提醒文案（非 Windows 須關閉） |
| `[tv]` | 多目標電視轉接器陣列 |
| `[web]` | 監聽位址、連接埠（預設 `47831`）、存取 Token |
| `[logging]` | 日誌目錄、等級；`retain_days` 為預留欄位 |
| `[privacy]` | `save_snapshots` 為預留欄位 |

**常用環境變數**：

| 變數 | 說明 |
|---|---|
| `TV_GUARD_LOG` | 覆寫 `[logging].level` 日誌等級 |
| `TV_GUARD_BENCH_IMAGE` | 指定手動效能基準測試圖片路徑 |
| `LOCALAPPDATA` / `APPDATA` / `USERPROFILE` | Windows 預設資料目錄與啟動資料夾解析 |
| `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS` | macOS 本機建置目標版本 `13.4` |
| `CC` | macOS `build.rs` 輔助編譯器（預設 `clang`） |

---

## 工作區與資料目錄

| 平台 | 預設路徑 |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard`（依序回退 `%APPDATA%` / `%USERPROFILE%`） |
| Linux / macOS | 需於 `[app].data_dir` 填寫絕對路徑 |
| Docker | `/data/config.toml`（掛載卷） |

日誌預設寫入工作目錄下的 `logs/`。

---

## API 概覽

預設 `http://127.0.0.1:47831`。設定 `web.auth_token` 後，除 `/` 與 `/api/stream.mjpg` 外須帶 `Authorization: Bearer <token>`；`/api/stream.mjpg` 使用 `?token=<token>`。

| 方法 | 端點 | 說明 |
|---|---|---|
| `GET` | `/` | Web 控制台 |
| `GET` | `/api/status` | 系統狀態 |
| `GET` | `/api/config` | 脫敏後的執行設定 |
| `GET` | `/api/events?limit=50` | 最近事件陣列 |
| `GET` | `/api/stream.mjpg` | 即時 MJPEG 串流 |
| `POST` | `/api/arm` / `/api/disarm` | 布防 / 撤防 |
| `POST` | `/api/parent` / `/api/parent/clear` | 進入 / 退出家長模式 |
| `POST` | `/api/zone` | 儲存近區多邊形 |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | 測試語音/暫停/遮擋/恢復 |

詳見 [docs/API.md](docs/API.md)。

---

## 專案結構

已拆分為 **6-Crate 並行 Cargo Workspace**（DDD 四層架構）：

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             領域層：config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       基礎設施層：YOLOv8n ONNX / DirectML 推論與 NMS
│  ├─ tvg-infra-camera/       基礎設施層：MSMF / RTSP / Mock 攝影機擷取
│  ├─ tvg-infra-actuators/    基礎設施層：ADB / Roku / HTTP / Command / SAPI / 疊加 / 服務 / 單實例
│  ├─ tvg-interfaces-web/     介面層：Axum 本機 Web 控制台、HTTP API 與 MJPEG
│  └─ tv-guard-app/           啟動入口與編排（main.rs / app.rs / build.rs）
├─ models/                    YOLOv8n 模型（AGPL-3.0）與 MODEL_LICENSE.md
├─ assets/                    dashboard.html、控制台截圖、遮擋畫面
├─ docs/                      設計、部署、API、平台、驗收、回饋與發布說明
├─ scripts/                   模型下載、遮擋圖、語音、啟動項與 ADB 腳本
├─ .github/workflows/         統一發布工作流（release.yml）
├─ config.example.toml        設定範例
├─ Dockerfile                 無頭 RTSP/Mock 容器建置
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## 驗收

- **Windows 實機驗證**：25 個單元測試全數通過；真實 USB/MSMF 攝影機完成完整閉環。
- **Mock 全鏈路**：狀態機閉環驗證通過。
- **Windows 背景能力**：登入隱藏啟動、單實例互斥、控制失敗 10 秒重試已實測。
- **跨平台建置**：GitHub Actions 完成 Windows / macOS / Linux release 建置與校驗和。

---

## 常見問題（FAQ）

**Q：能判斷「這是不是兒童」嗎？** 不能可靠判斷年齡，預設 `any_person` 最穩定。
**Q：為什麼不用人臉辨識？** 背對、側對、低頭容易漏檢；全人體偵測更可靠且不收集人臉特徵。
**Q：Windows 服務模式為何看不到 USB 攝影機？** 服務位於 Session 0，USB 請改用 `install-startup`。
**Q：macOS/Linux 能直接用 USB 攝影機嗎？** 本版本不行，僅支援 RTSP/Mock。
**Q：Android 電視盒暫停鍵無效？** 嘗試 `pause_keycode = 85` 或改用 `cmd media_session dispatch pause/play`。
**Q：模型可以商用嗎？** 程式碼為 MIT；`models/yolov8n.onnx` 為 AGPL-3.0。

---

## 問題回饋（Issues）

歡迎至 <https://github.com/shuying-code/tv-guard/issues/new/choose> 回報，提交前請閱讀 **[docs/FEEDBACK.md](docs/FEEDBACK.md)**。

---

## 更新摘要

- **6-Crate 並行架構（v0.2.0）**：拆分為 `tvg-domain`、`tvg-infra-vision`、`tvg-infra-camera`、`tvg-infra-actuators`、`tvg-interfaces-web`、`tv-guard-app`。
- **統一發布流程**：整合為 `.github/workflows/release.yml`（`Release Build`），支援自動遞增 `vXX.XX.XX` 標籤、三平台產物、GHCR 映像與 `SHA256SUMS.txt`。
- **效能最佳化與逐行中文註解**：最新影格單槽排程、DirectML 自動基準、全部 Rust 原始碼補充中文註解與 10 種語言 README。
- 詳見 [CHANGELOG.md](CHANGELOG.md)。

---

## 文件

| 檔案 | 內容 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 總體架構與設計 |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | 部署與驗收清單 |
| [docs/API.md](docs/API.md) | Web API 介面 |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | 平台支援邊界 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows 實機驗收 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用回饋指南 |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 發布說明 |
| [CHANGELOG.md](CHANGELOG.md) | 版本更新紀錄 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 貢獻指南 |
| [SECURITY.md](SECURITY.md) | 安全策略 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行為準則 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n 模型授權說明 |

---

## 授權

程式碼：[MIT](LICENSE)。模型：`models/yolov8n.onnx` 為 Ultralytics YOLOv8n（AGPL-3.0），詳見 [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md)。
