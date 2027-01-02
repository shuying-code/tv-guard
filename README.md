<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard 电视护眼守卫" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
# TV Guard 电视护眼守卫

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**本地优先的儿童电视距离守护系统。** 摄像头检测进入电视近区的人体目标，先语音提醒；宽限期后仍未离开就暂停并遮挡电视，离开后自动恢复播放。

> 无账号、无订阅、无遥测、无云端上传。默认只监听 `127.0.0.1:47831`，视频帧只在内存中处理。

<p>
  <a href="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![TV Guard 本地控制台](assets/screenshot-dashboard.png)

---

## 为什么选择 tv-guard

孩子看电视频繁往前凑，距离过近会加重用眼负担。TV Guard 用一台普通摄像头持续观察电视前方区域：

1. **识别进入近区的人体**（不是只找人脸，背对、侧对、蹲坐或低头镜头也能检测）；
2. **先语音提醒**：“小朋友，离电视远一点”；
3. **宽限期后仍不离开**：暂停播放，并可用主页、黑屏/亮度或图片遮住电视；
4. **离开安全距离并稳定一段时间**：自动恢复播放；
5. **全程后台运行、本地优先**：无账号、无云端上传，本地 Web 控制台可看画面、标定近区、测试电视控制。

### 为什么不是“只做人脸检测”

儿童经常背对电视、侧坐、蹲在地上或低头玩玩具，人脸检测会大量漏检。TV Guard 的主链路是 **全人体检测**；只有人体框 + 近区几何关系参与触发。单张 RGB 画面无法可靠判断年龄，默认 `target_mode = "any_person"` 最稳；`child_height` / `child_ratio` 仅作为可选启发式，并明确标注误差与局限。

---

## 功能

- **YOLOv8n ONNX 全人体检测**：COCO `person` 类，支持背对/侧对/低头场景；人脸不作为主判定链路。
- **多边形近区 + 脚点判定**：在画面上点选 4–8 个点围出电视前危险区，按人体框底部中心判定站位。
- **分级状态机**：`监控 → 语音提醒 → 暂停/遮挡 → 冷却 → 恢复`，支持防抖、重复提醒和恢复冷却。
- **电视/盒子控制**：Android TV/盒子 ADB、Roku ECP、通用 HTTP Webhook、任意命令模板（HDMI-CEC/红外等）。
- **遮挡模式**：Android 盒子支持回主页、亮度置零、图片遮罩；HTTP/命令适配器可对接遮罩 APK、智能家居场景。
- **中文语音提醒**：Windows SAPI 预生成 WAV 缓存，异步播放，不阻塞检测。
- **本地 Web 控制台**：实时 MJPEG 预览、近区编辑、状态卡、事件流、测试语音/暂停/遮挡/恢复、家长模式。
- **后台运行**：Windows 登录隐藏启动（计划任务 + 启动文件夹回退，已实测）或 Windows 服务（已实现，未独立实机验收）；单实例互斥避免双开。
- **故障恢复**：执行强制动作前落盘 `runtime-state.json`，异常退出后重启自动恢复电视。
- **隐私保护**：默认不录像、不落盘、不上传、不存人脸；控制台默认仅回环访问。

---

## 技术栈与架构

| 层 | 技术 / 说明 |
|---|---|
| 推理引擎 | `ort 2.0.0-rc.15`（ONNX Runtime + Windows `directml` GPU 加速），模型 `models/yolov8n.onnx` |
| 摄像头采集 | `nokhwa 0.10.11`（Windows MSMF USB）、`ffmpeg` 子进程（RTSP）、Mock |
| 图像处理 | `image 0.25`（PNG/JPEG 编解码、叠加） |
| Web 框架 | `axum 0.8` + `async-stream 0.3`（REST API、MJPEG 流、控制台托管） |
| 异步运行时 | `tokio 1.54`（多线程、定时、进程、网络、文件、信号） |
| HTTP 客户端 | `reqwest 0.12`（`rustls-tls`，Webhook / Roku ECP） |
| 配置与序列化 | `serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| 并发与基础工具 | `parking_lot 0.12`、`chrono 0.4`、`rand 0.8`、`sha2 0.10`、`anyhow`、`async-trait` |
| 日志 | `tracing` / `tracing-subscriber` / `tracing-appender` |
| Windows 系统集成 | `windows-service 0.8.1`、`windows-sys 0.61`（SAPI 音频播放、JobObject、单实例互斥） |
| 容器（可选） | `Dockerfile`（无头 RTSP/Mock 镜像） |

**6-Crate 并行 Cargo Workspace & DDD 四层架构**

```text
tv-guard-app (组合根 / 应用编排 / CLI 入口)
      │
      ├──► tvg-interfaces-web   (接口层：Axum HTTP 路由、API 与 MJPEG 控制台)
      ├──► tvg-infra-vision     (基础设施层：YOLOv8n ONNX / DirectML 推理与 NMS)
      ├──► tvg-infra-camera     (基础设施层：MSMF USB / FFmpeg RTSP / Mock 采集)
      └──► tvg-infra-actuators  (基础设施层：ADB / Roku / HTTP / Command / SAPI / 叠加 / 服务 / 单实例)
                    │
                    ▼
              tvg-domain (领域层：config / event / frame / geometry / policy / state / tracker / traits)
```

### 工作流程

```text
摄像头采集（MSMF USB / FFmpeg RTSP / Mock）
        │
        ▼
YOLOv8n ONNX 全人体检测 → IoU 轨迹平滑
        │
        ▼
近区多边形判断（脚点 / 重叠比例）→ 稳定触发
        │
        ▼
状态机：Monitoring → Warning → Enforcing → Cooldown → Monitoring
        │              │            │
        │              │            └─ ADB / Roku / HTTP / Command 恢复
        │              └─ 中文语音提醒（SAPI）
        └─ Web 控制台状态 / 事件 / 近区标定
```

### 暂停与画面遮挡

除了发送暂停键，TV Guard 还可以用一张本地画面遮住电视，避免孩子继续盯着节目：

![遮挡画面示例](assets/block-screen.png)

- Android 盒子：`block_mode = "image"` 调用图片查看器显示 `assets/block-screen.png`；依赖 ROM 对 `file://` URI 的访问支持，失败自动回退 Home；
- Android 盒子：`block_mode = "home"` / `"brightness"` 回主页或黑屏；
- HTTP / 命令适配器：可调用已安装的遮罩 APK、智能家居场景或 HDMI-CEC 切换输入。

### 性能设计

- **只处理最新帧**：摄像头帧写入单槽最新帧缓存，检测慢时旧帧直接丢弃，不排队、不累积延迟。
- **推理限频**：`detection.interval_ms` 控制检测频率（默认 100ms，约 10 FPS），避免无意义的高频推理。
- **Windows GPU 加速**：默认 `execution_provider = "auto"`，启动时实测 DirectML 与 CPU 的推理延迟，优先 GPU；初始化失败或 DirectML 明显过慢时自动回退 CPU。
- **预览按需编码**：MJPEG 预览由独立线程编码；没有浏览器观看时完全不做叠加与 JPEG 编码。
- **零整帧拷贝预处理**：复用输入缓冲，直接完成 letterbox + 归一化，减少每帧内存分配。

### 为什么按 Crate（包）划分 —— Cargo Workspace 多 Crate 并行

在 Rust 中，**Cargo Workspace 多 Crate 并行**是优化编译速度与可维护性最通用、投入产出比（ROI）最高的工程方案。Cargo 的并发调度与增量缓存粒度是 **Crate**（而非单个 `.rs` 文件）：在单 Crate 项目中，前端类型检查与借用检查为单线程执行，任一文件改动都会触发整包重编；拆成宽扁 DAG 的 Workspace 后，下游 Crate 只需等待上游产出 `.rmeta` 元数据即可并行编译，无需等待 LLVM 代码生成。结合 `default-members = ["crates/tv-guard-app"]`、`[target.'cfg(...)'.dependencies]` 条件依赖以及分层编译配置（`[profile.dev]` 使用 `debug = "line-tables-only"` 并对依赖开启 `opt-level = 2`、快速发布档 `[profile.release-fast]`、正式发布档 `[profile.release]` 使用 `lto = "thin"` 即 `thin LTO`），冷编译与增量开发体验都能显著提升。

`tv-guard` 此前把 5 套异构原生/异步依赖栈（`ort` DirectML、`nokhwa` MSMF、`reqwest`、`axum 0.8`、`windows-service`/`windows-sys`）混在单一编译单元中，并存在 `domain/state.rs -> infrastructure` 的旧反向依赖。当前 6 个 Workspace 成员（`default-members = ["crates/tv-guard-app"]`）按如下边界拆分：

```mermaid
flowchart BT
    subgraph L0["L0: 纯领域几何 / 策略 / 配置 (~1s .rmeta)"]
        tvg_domain["tvg-domain<br/>config / geometry / policy / tracker / traits"]
    end

    subgraph L1["L1: 4 路硬件 / 视觉 / Web 并行编译层"]
        tvg_infra_vision["tvg-infra-vision<br/>ort + cfg(windows) DirectML"]
        tvg_infra_camera["tvg-infra-camera<br/>cfg(windows) nokhwa MSMF / RTSP"]
        tvg_infra_actuators["tvg-infra-actuators<br/>reqwest + cfg(windows) SAPI/Service"]
        tvg_interfaces_web["tvg-interfaces-web<br/>axum 0.8 + dashboard.html"]
    end

    subgraph L2["L2: 守护主循环与 CLI 入口 (default-members)"]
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

| 层 / Crate | 隔离的重依赖或解耦边界 | 直接收益 |
|---|---|---|
| `crates/tvg-domain`（领域层） | 集中 TOML 配置模式、`config.example.toml`、几何、近区策略、IoU 轨迹跟踪、事件/状态模型与硬件 trait；零硬件/网络重依赖 | 消除 `domain/state.rs -> infrastructure` 反向依赖，约 1s 产出 `.rmeta`，支持亚秒级离线算法单测 |
| `crates/tvg-infra-vision`（基础设施层） | YOLOv8n ONNX 检测器；隔离 `ort`、`[target.'cfg(windows)'.dependencies]` `directml` 与 `image` | 与相机、执行器、Web 4 路并行编译；改动推理实现不影响其他层 |
| `crates/tvg-infra-camera`（基础设施层） | MSMF/RTSP/Mock 采集；隔离 `[target.'cfg(windows)'.dependencies]` `nokhwa`（`input-msmf`） | 与其他 3 个外围 Crate 并行；Linux Docker / macOS RTSP/Mock 构建保持干净无 Windows 依赖 |
| `crates/tvg-infra-actuators`（基础设施层） | ADB/Roku/HTTP/Command 电视控制、SAPI 音频、叠加、Windows 服务、单实例；隔离 `reqwest` 与 `cfg(windows)` `windows-service`/`windows-sys` | 与推理、相机、Web 并行；平台系统 API 严格限定在 Windows |
| `crates/tvg-interfaces-web`（接口层） | 隔离 `axum 0.8`、`async-stream`、内嵌 `assets/dashboard.html`、REST API 与 MJPEG 流 | 与 3 个基础设施 Crate 4 路并行；Web 迭代与底层硬件解耦 |
| `crates/tv-guard-app`（包与二进制：`tv-guard`） | 主循环编排、`clap` CLI、macOS `clang_rt.osx` `build.rs` | 保持 `DirectML.dll` 输出与 `Dockerfile` 零改动兼容 |

**增量与跨平台构建收益**

- **改动 Web / 界面跳过重依赖**：修改 `assets/dashboard.html` 或 Web API 仅重编 `tvg-interfaces-web` 与 `tv-guard-app`，跳过 ONNX 推理与摄像头采集 Crate。
- **亚秒级纯算法测试**：执行 `cargo test -p tvg-domain` 即可离线验证几何、策略、IoU 跟踪与状态机，无需拉起硬件或 ONNX Runtime。
- **跨平台 CI 干净稳定**：严格的 `cfg(windows)` 条件依赖隔离 `directml`、`nokhwa`（`input-msmf`）与 `windows-service`/`windows-sys`，保证 Linux Docker 与 macOS CI 顺畅通过。
- **现有入口零破坏**：`default-members = ["crates/tv-guard-app"]` 维持默认 `cargo build` / `cargo run` 语义，并兼容现有 `DirectML.dll` 部署与 `Dockerfile`。

---

## Web 控制台

默认 `http://127.0.0.1:47831`（前端页面位于 `assets/dashboard.html`）：

- **状态卡**：布防状态、摄像头、检测器、FPS、推理耗时、电视适配器健康度；
- **实时预览**：MJPEG 视频流 + 近区多边形 + 检测框叠加；
- **近区标定**：4–8 点多边形拖拽编辑并保存到 `config.toml`；
- **控制与自检**：布防/撤防、家长模式、测试语音/暂停/遮挡/恢复；
- **事件流**：最近状态变化与错误记录。

如改为 `0.0.0.0` 监听，必须设置 `web.auth_token`，否则程序拒绝启动。

---

## 支持的平台

| 平台 | 状态 | 摄像头 | 语音 | 后台运行 | 说明 |
|---|---|---|---|---|---|
| **Windows x64** | ✅ 实机验证（登录启动）；Windows 服务未独立验收 | MSMF USB（实机）/ RTSP（代码路径）/ Mock | SAPI 中文 | 登录启动（已实测）/ Windows 服务（已实现，未独立实机验收） | 推荐家用平台，Release 含 `tv-guard.exe` + `DirectML.dll` + 模型 |
| **macOS（Apple Silicon arm64）** | ✅ CI 构建 | RTSP（代码路径）/ Mock | 无（SAPI 仅 Windows） | 无 Windows 服务 | **不含 MSMF 原生 USB、SAPI、Windows 服务**；RTSP 需安装 `ffmpeg`；Intel x86_64 未提供预编译包（ORT 预编译库仅支持 arm64） |
| **Linux x64** | ✅ CI 构建 | RTSP（代码路径）/ Mock | 无（SAPI 仅 Windows） | 无 Windows 服务 | **不含 MSMF 原生 USB、SAPI、Windows 服务**；RTSP 需安装 `ffmpeg`；可使用 systemd 自行托管 |
| **Docker**（可选） | CI 构建（未实机运行） | RTSP / Mock | 无音频 | 容器编排 | 仅用于无头 RTSP/Mock；**无 USB、无音频、无 Windows 服务** |

> 本版本不新增 Linux V4L2 / macOS AVFoundation 原生 USB 后端；如后续需要，必须先更新 `docs/DESIGN.md` 并完成实机验证。macOS/Linux 的 CI 产物用于 RTSP/Mock 部署与协议联调，不等同于 Windows 家用 USB 完整体验。

---

## 构建

需要 **Rust 1.92+**（`edition = "2024"`，`ort` 2.0 rc 的最低要求）。模型已放在 `models/yolov8n.onnx`；缺失时可运行 `scripts/download-model.ps1`（Windows）或从 Hugging Face 镜像下载。

### Windows（MSVC）

```powershell
# 需 Visual Studio Build Tools（含 C++ 与 Windows SDK）
cargo build --release
```

产物：`target\release\tv-guard.exe`，同目录会自动生成 `DirectML.dll`。发布包需同时携带 `models/`、`config.example.toml`、`assets/`、`docs/`、`scripts/`。

### macOS

需要 **macOS 13.4+（Apple Silicon arm64）**（ONNX Runtime 静态库按 13.4 构建；Intel x86_64 因 ORT 预编译库仅支持 arm64 而不提供）。本机构建前请设置部署目标：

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

## 预编译 / 跨平台产物

- **Releases**：<https://github.com/shuying-code/tv-guard/releases>
- **Windows x64**：`tv-guard-v*-win64.zip`（含 `tv-guard.exe`、`DirectML.dll`、模型、配置、文档、脚本）
- **macOS arm64**：`tv-guard-v*-macos-arm64.tar.gz`（Apple Silicon；RTSP/Mock；Intel x86_64 未提供预编译包）
- **Linux x64**：`tv-guard-v*-linux-x64.tar.gz`（RTSP/Mock）
- **SHA256SUMS**：每个 Release 自动附带 `SHA256SUMS.txt` 校验和
- **统一发布工作流**：`.github/workflows/release.yml`（`Release Build`）支持手动触发（自动递增 `vXX.XX.XX` 标签）及 `vXX.XX.XX` 标签触发，并行构建 Windows x64 / macOS arm64 / Linux x64 产物与 GHCR 镜像，自动生成 `SHA256SUMS.txt` 并发布到 GitHub Release。

### 容器镜像（GHCR，无头 RTSP 可选）

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

`config.docker.toml` 默认是 Mock 演示；生产环境请改为 RTSP 并填写 `rtsp_url`，同时把 `web.auth_token` 改成足够长的随机值。容器内**无音频设备、无 USB 摄像头、无 Windows 服务**，仅支持 RTSP/Mock 与 HTTP/命令类电视控制。

---

## 使用

### Windows 快速开始

#### 1. 检查摄像头

```powershell
.\tv-guard.exe probe-camera --grab probe.png
```

会列出 USB 摄像头并抓取一帧到 `probe.png`。

#### 2. 配置

```powershell
Copy-Item config.example.toml config.toml
notepad config.toml
```

至少修改：

- `[camera]`：USB 摄像头序号，或 `backend = "rtsp"` + `rtsp_url`；
- `[[tv.targets]]`：电视盒子类型、ADB 地址或 HTTP Webhook；
- `[web]`：默认 `127.0.0.1:47831` 通常不用改。

#### 3. 运行

```powershell
.\tv-guard.exe run --config config.toml
```

打开 <http://127.0.0.1:47831>：

1. 点“编辑近区”，在画面上点 4–8 个点围出电视前的危险区；
2. 点“保存近区”；
3. 用“测试语音 / 测试暂停 / 测试遮挡 / 测试恢复”验证电视控制；
4. 站到近区内测试完整流程。

#### 4. 后台运行

USB 摄像头推荐登录隐藏启动（Windows 服务在 Session 0 可能访问不到 USB 摄像头）：

```powershell
.\tv-guard.exe install-startup --config config.toml
```

RTSP 网络摄像头可安装为 Windows 服务（管理员）：

```powershell
.\tv-guard.exe install-service --config config.toml
```

卸载对应项：

```powershell
.\tv-guard.exe uninstall-startup
.\tv-guard.exe uninstall-service
```

### macOS / Linux（RTSP / Mock）

```bash
# 需要 Rust 1.92+ 与 ffmpeg
cp config.example.toml config.toml
# 编辑 config.toml：
#   [camera] backend = "rtsp"
#   rtsp_url = "rtsp://user:pass@192.168.1.50:554/stream1"
#   [voice] enabled = false
cargo build --release
./target/release/tv-guard run --config config.toml
```

也可以把 `backend = "mock"` 做无硬件联调。macOS/Linux 当前没有 SAPI 语音、Windows 服务、登录启动集成与原生 USB 摄像头能力，请用 RTSP 摄像头 + 外部音响/智能家居完成提醒与电视控制。

### Android TV / 电视盒子（ADB）

盒子需开启开发者选项与网络调试，并先确认：

```powershell
adb connect 192.168.1.23:5555
adb devices
```

配置示例：

```toml
[[tv.targets]]
type = "android_adb"
name = "客厅盒子"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127          # KEYCODE_MEDIA_PAUSE；无效可改 85（播放/暂停切换）
play_keycode = 126           # KEYCODE_MEDIA_PLAY
block_mode = "home"          # home | brightness | image | none
restore_app = true
blocker_image = "assets/block-screen.png"
```

动作映射：

- `pause`：发送暂停键；
- `block`：记录前台应用 → 回主页 / 亮度置零 / 显示遮罩图；
- `resume`：恢复亮度 → 重新拉起原应用（可选）→ 发送播放键。

不同厂商 ROM 的媒体键可能不同；如果 `127` 无效，改用 `85` 或 `cmd media_session dispatch pause/play` 命令模板。

### 通用电视控制适配

- **Roku（ECP）**：`/keypress/Play`、`/keypress/Home`、`/launch/<app-id>`；
- **HTTP Webhook**：Home Assistant、Node-RED、ESP32 红外网关；
- **命令模板**：HDMI-CEC（`cec-client`）、红外 CLI、厂商脚本；
- **Mock 适配器**：演示与自动化测试。

多种适配器可同时配置，单个失败不影响其他目标；控制失败每 10 秒自动重试。

---

## 配置

完整样例见 `config.example.toml`（另附 `config.demo.toml`、`config.docker.toml`）。常用配置段落：

| 段落 | 说明 |
|---|---|
| `[app]` | 实例名、数据目录、启动即布防、日志级别 |
| `[camera]` | `msmf` / `rtsp` / `mock`、设备序号、分辨率、帧率、`ffmpeg_path` |
| `[detection]` | 模型路径、置信度、NMS、线程数、检测间隔、`execution_provider`（`auto` / `cpu` / `directml`） |
| `[zone]` | 归一化近区多边形、脚点判定、重叠阈值 |
| `[calibration]` | 地面单应性、相机高度、垂直视场角、成人参考框 |
| `[policy]` | 目标模式（`any_person` / `child_height` / `child_ratio`）、触发/宽限/清空/冷却时间 |
| `[voice]` | SAPI 语音参数与提醒文案（非 Windows 须 `enabled = false`、`engine = "none"`） |
| `[tv]` | 多目标电视适配器数组（`android_adb` / `http` / `command` / `roku` / `mock`） |
| `[web]` | 监听地址、端口（默认 `47831`）、访问 Token |
| `[logging]` | 日志目录（默认 `logs`）、级别；`retain_days` 为预留字段（当前未执行） |
| `[privacy]` | `save_snapshots` 为预留字段（当前未实现截图保存） |

**常用环境变量**：

| 变量 | 说明 |
|---|---|
| `TV_GUARD_LOG` | 覆盖配置文件中的 `[logging].level` 日志级别（如 `info`、`debug`） |
| `TV_GUARD_BENCH_IMAGE` | 指定推理基准测试使用的图片路径（手动基准测试用） |
| `LOCALAPPDATA` / `APPDATA` / `USERPROFILE` | Windows 下用于解析默认数据目录与启动文件夹路径 |
| `MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS` | macOS 本地构建时指定 `13.4` 部署目标 |
| `CC` | macOS `build.rs` 编译辅助代码时的 C 编译器（默认 `clang`） |

---

## 工作区与数据目录

运行数据包括事件日志 `events.jsonl`、预生成语音缓存 `voice/` 以及异常恢复状态 `runtime-state.json`：

| 平台 | 默认路径 |
|---|---|
| Windows | `%LOCALAPPDATA%\tv-guard`（依次回退 `%APPDATA%` / `%USERPROFILE%`） |
| Linux / macOS | 需在 `[app].data_dir` 中显式填写绝对路径（如 `/home/<user>/.local/share/tv-guard`），`%LOCALAPPDATA%` 不会自动展开 |
| Docker | `/data/config.toml`（通过卷挂载配置） |

程序运行日志默认写入工作目录下的 `logs/`。

---

## API 概览

默认监听 `http://127.0.0.1:47831`。若配置了 `web.auth_token`，除 `/` 与 `/api/stream.mjpg` 外需携带 `Authorization: Bearer <token>`；`/api/stream.mjpg` 使用 `?token=<token>`。

| 方法 | 端点 | 说明 |
|---|---|---|
| `GET` | `/` | Web 控制台页面（`assets/dashboard.html`） |
| `GET` | `/api/status` | 系统状态（状态机、布防、摄像头、检测器、FPS、推理耗时、电视健康度、近区多边形等） |
| `GET` | `/api/config` | 脱敏后的运行配置（`web.auth_token` 已清空） |
| `GET` | `/api/events?limit=50` | 最近事件 JSON 数组 |
| `GET` | `/api/stream.mjpg` | 实时 MJPEG 视频流（叠加近区与检测框） |
| `POST` | `/api/arm` | 布防 |
| `POST` | `/api/disarm` | 撤防（若正在强制执行则恢复电视） |
| `POST` | `/api/parent` | 进入家长模式（JSON：`{"minutes": 30}`） |
| `POST` | `/api/parent/clear` | 退出家长模式 |
| `POST` | `/api/zone` | 保存近区多边形到 `config.toml` |
| `POST` | `/api/test/voice` | 播放测试语音 |
| `POST` | `/api/test/pause` | 对全部电视适配器执行暂停 |
| `POST` | `/api/test/block` | 对全部电视适配器执行遮挡 |
| `POST` | `/api/test/resume` | 对全部电视适配器执行恢复 |

详见 [docs/API.md](docs/API.md)。

---

## 隐私与安全

- 视频帧只在内存中处理，默认不录像、不截图、不上传；
- 事件日志只记录时间、目标数量、区域状态与动作结果，不记录人脸/画面；
- 不做人脸识别，不存储人脸 embedding，不建立身份档案；
- 默认只监听回环地址；局域网访问必须配置 `auth_token`；
- 建议在家庭公共区域安装摄像头，并告知孩子系统在工作。

---

## 项目结构

仓库已拆分为 **6-Crate 并行 Cargo Workspace**（DDD 四层架构 + 独立启动入口）：

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             领域层：config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       基础设施层：YOLOv8n ONNX / DirectML 推理与 NMS（detector.rs）
│  ├─ tvg-infra-camera/       基础设施层：MSMF / RTSP / Mock 摄像头采集（camera.rs）
│  ├─ tvg-infra-actuators/    基础设施层：ADB / Roku / HTTP / Command 电视控制、SAPI 语音、叠加、Windows 服务、单实例
│  ├─ tvg-interfaces-web/     接口层：Axum 本地 Web 控制台、HTTP API 与 MJPEG 预览
│  └─ tv-guard-app/           启动入口与编排（main.rs / app.rs / build.rs）：CLI、服务安装、检测主循环
├─ models/                    YOLOv8n 模型（yolov8n.onnx，AGPL-3.0）与 MODEL_LICENSE.md
├─ assets/                    dashboard.html、控制台截图、遮挡画面
├─ docs/                      设计、部署、API、平台边界、验收、反馈与发布说明
├─ scripts/                   模型下载、遮挡图生成、语音测试、启动项与 ADB 配置脚本
├─ .github/workflows/         统一发布工作流（release.yml）
├─ config.example.toml        配置样例（另含 config.demo.toml / config.docker.toml）
├─ Dockerfile                 无头 RTSP/Mock 镜像构建
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## 验收

- **Windows 实机验证**：25 个单元测试全部通过（另有 1 个手动性能基准默认忽略）；真实 USB/MSMF 摄像头下完成“近区触发 → 语音提醒 → 暂停/遮挡 → 离开恢复”全链路。
- **Mock 全链路**：`monitoring → warning → enforcing → cooldown → monitoring` 自动闭环。
- **Windows 后台能力**：登录隐藏启动、单实例互斥、控制失败 10 秒重试已实测。
- **跨平台构建**：GitHub Actions 在 Windows x64 / macOS arm64 / Linux x64 执行 release 构建并产出校验和；macOS/Linux 仅代表 RTSP/Mock 可构建，未做真实 RTSP 联调。
- **未实机验证**：Android TV 盒子 ADB、Roku、Home Assistant/HTTP、HDMI-CEC 命令模板、RTSP 摄像头需要按实际设备现场联调。

---

## 常见问题（FAQ）

**Q：能判断“这是不是儿童”吗？**
不能可靠判断年龄。单张 RGB 图无法得出身份/年龄结论。默认 `any_person` 最稳；`child_height` / `child_ratio` 是启发式，需标定且对坐姿/蹲姿不敏感度有限。

**Q：为什么不用人脸识别？**
孩子背对、侧对、低头或坐在地上时人脸不可见，会漏检；全人体检测更可靠，也避免采集人脸特征。

**Q：Windows 服务模式为什么看不到 USB 摄像头？**
Windows 服务运行在 Session 0，部分 USB 摄像头无法跨会话访问；家用 USB 摄像头请用 `install-startup`，RTSP 摄像头再用服务模式。

**Q：macOS/Linux 能直接用 USB 摄像头吗？**
本版本不能。macOS/Linux 产物面向 RTSP/Mock，不含 MSMF/SAPI/Windows 服务；原生 V4L2/AVFoundation 后端不在本版本范围内，需要另行设计与实机验证。

**Q：Android 盒子暂停键无效怎么办？**
尝试 `pause_keycode = 85`，或改用 `cmd media_session dispatch pause/play` 的命令模板；不同 ROM 的键值支持不同。

**Q：模型可以商用吗？**
代码 MIT；`models/yolov8n.onnx` 来自 Ultralytics YOLOv8n，采用 AGPL-3.0。商业分发前请确认模型许可或替换为许可兼容模型。

---

## 问题反馈（Issues）

遇到问题或有建议？欢迎通过 GitHub Issues 反馈：<https://github.com/shuying-code/tv-guard/issues/new/choose>。提交前请先阅读 **[使用反馈指南](docs/FEEDBACK.md)**，尽量附上版本、系统、摄像头后端、配置片段与日志。

- **🐞 Bug / 问题反馈**：可复现的功能异常、崩溃、报错
- **💡 功能建议**：新功能或改进
- **❓ 使用咨询 / 反馈**：用法、配置与一般性反馈

---

## 更新摘要

- **6-Crate 并行架构（v0.2.0）**：拆分为 `tvg-domain`、`tvg-infra-vision`、`tvg-infra-camera`、`tvg-infra-actuators`、`tvg-interfaces-web`、`tv-guard-app` 6 个独立 Crate，编译并行度更高、DDD 边界更清晰。
- **统一发布流程**：GitHub Actions 统一为单个 `.github/workflows/release.yml`（`Release Build`），支持自动递增 `vXX.XX.XX` 标签，并行构建 Windows x64 / macOS arm64 / Linux x64 产物与 GHCR 镜像，自动生成 `SHA256SUMS.txt`。
- **性能优化**：最新帧单槽调度、Windows DirectML GPU 自动基准优选、零整帧拷贝预处理、MJPEG 按需编码。
- **源码逐行中文注释**：全部 Rust 源码均补充中文行级注释，便于阅读与二次开发。
- **多语言 README**：新增 10 种语言文档同步。
- 详见 [CHANGELOG.md](CHANGELOG.md)。

---

## 文档

| 文件 | 内容 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 总体架构、检测/距离判定、近区标定、电视适配、状态机、隐私与故障恢复 |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | 摄像头摆放、ADB、近区标定、后台运行与验收清单 |
| [docs/API.md](docs/API.md) | Web API 接口 |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows / macOS / Linux / Docker 支持边界与已知限制 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows 实机验收、测试结果与未验证边界 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用反馈指南 |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 发布说明 |
| [CHANGELOG.md](CHANGELOG.md) | 版本更新记录 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 贡献指南 |
| [SECURITY.md](SECURITY.md) | 安全策略 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行为准则 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n 模型许可证说明 |

---

## 许可

代码：[MIT](LICENSE)。模型：`models/yolov8n.onnx` 为 Ultralytics YOLOv8n，AGPL-3.0，详见 [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md)。

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ 返回顶部</a> ·
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>
