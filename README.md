<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="TV Guard 电视护眼守卫" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>TV Guard 电视护眼守卫</h1>

  <p><b>本地优先的儿童电视距离守护系统 · YOLOv8n ONNX 全人体检测</b><br />
  进入电视近区先语音提醒；宽限期后仍未离开就暂停并遮挡电视，离开后自动恢复播放。</p>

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
    <a href="#-核心亮点"><b>核心亮点</b></a> ·
    <a href="#-界面预览"><b>界面预览</b></a> ·
    <a href="#-架构设计"><b>架构设计</b></a> ·
    <a href="#-支持的平台与产物"><b>平台与下载</b></a> ·
    <a href="#-快速开始"><b>快速开始</b></a> ·
    <a href="#-配置与-api"><b>配置与 API</b></a> ·
    <a href="#-常见问题"><b>FAQ</b></a> ·
    <a href="#-参与贡献与反馈"><b>反馈</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases/latest">📥 下载最新版</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/DEPLOYMENT.md">📖 部署指南</a> ·
    <a href="CHANGELOG.md">📜 更新日志</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目录导航 / Table of Contents</kbd></summary>
  <ul>
  <li><a href="#-核心亮点">核心亮点</a></li>
  <li><a href="#-界面预览">界面预览</a></li>
  <li><a href="#-架构设计">架构设计</a></li>
  <li><a href="#-支持的平台与产物">平台与下载</a></li>
  <li><a href="#-快速开始">快速开始</a></li>
  <li><a href="#-配置与-api">配置与 API</a></li>
  <li><a href="#-常见问题">FAQ</a></li>
  <li><a href="#-参与贡献与反馈">反馈</a></li>
  <li><a href="#contributors-trends">贡献者与趋势</a></li>
  </ul>
</details>

---

> [!TIP]
> **隐私优先 · 零云端上传**  
> 无账号、无订阅、无遥测、无云端上传。默认只监听 `127.0.0.1:47831`，视频帧只在内存中处理，不做人脸识别、不建立身份档案。

---

## ✨ 核心亮点

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🧍 YOLOv8n 全人体检测</h3>
      <p>检测 COCO <code>person</code> 类而非仅人脸——背对、侧对、蹲坐或低头也能可靠识别进入近区的孩子；Windows 优先 DirectML GPU 加速，异常自动回退 CPU。</p>
    </td>
    <td width="50%" valign="top">
      <h3>📐 多边形近区 + 分级状态机</h3>
      <p>控制台画面点选 4–8 个点围出危险区，按人体框底部中心（脚点）判定；严格执行 <code>监控 → 语音提醒 → 暂停/遮挡 → 冷却 → 恢复</code>。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 多适配器电视控制与遮挡</h3>
      <p>支持 Android TV / 盒子 ADB、Roku ECP、通用 HTTP Webhook、命令模板（HDMI-CEC / 红外）；可回主页、亮度置零或显示本地遮挡图片。</p>
    </td>
    <td width="50%" valign="top">
      <h3>⚡ 零延迟单槽 + 故障自动恢复</h3>
      <p>单槽最新帧缓存避免排队延迟；无浏览器观看不做 MJPEG 编码；强制动作前落盘 <code>runtime-state.json</code>，异常重启自动恢复电视。</p>
    </td>
  </tr>
</table>

---

## 🖼️ 界面预览

<table>
  <tr>
    <td width="60%" align="center" valign="middle">
      <img src="assets/screenshot-dashboard.png" width="100%" alt="TV Guard 本地 Web 控制台" />
      <br /><sub><b>本地 Web 控制台</b> · 实时 MJPEG 预览 / 近区标定 / 家长模式 / 事件流</sub>
    </td>
    <td width="40%" align="center" valign="middle">
      <img src="assets/block-screen.png" width="100%" alt="遮挡画面示例" />
      <br /><sub><b>遮挡画面示例</b> · Android 盒子 <code>block_mode = "image"</code></sub>
    </td>
  </tr>
</table>

> 默认访问 `http://127.0.0.1:47831`；若改为 `0.0.0.0` 监听，必须设置 `web.auth_token`，否则程序拒绝启动。

---

## 🏗️ 架构设计

**检测与执行流程**

```mermaid
flowchart LR
    Cam["摄像头采集 (MSMF USB / RTSP / Mock)"] --> Det["YOLOv8n ONNX 全人体检测 + IoU 跟踪"]
    Det --> Zone["近区多边形判断 (脚点 / 重叠比例)"]
    Zone --> FSM["状态机 (Monitoring -> Warning -> Enforcing -> Cooldown)"]
    FSM --> Voice["中文语音提醒 (Windows SAPI)"]
    FSM --> TV["电视控制 (ADB / Roku / HTTP / Command)"]
    FSM --> Web["本地 Web 控制台 (MJPEG / API / 标定)"]
```

**6-Crate 并行 Cargo Workspace & DDD 四层架构**

```mermaid
flowchart BT
    subgraph L0["L0: 纯领域几何 / 策略 / 配置 (~1s .rmeta)"]
        tvg_domain["tvg-domain (config / geometry / policy / tracker / traits)"]
    end

    subgraph L1["L1: 4 路硬件 / 视觉 / Web 并行编译层"]
        tvg_infra_vision["tvg-infra-vision (ort + DirectML)"]
        tvg_infra_camera["tvg-infra-camera (nokhwa MSMF / RTSP)"]
        tvg_infra_actuators["tvg-infra-actuators (ADB/Roku/HTTP/SAPI)"]
        tvg_interfaces_web["tvg-interfaces-web (axum 0.8 + dashboard.html)"]
    end

    subgraph L2["L2: 守护主循环与 CLI 入口"]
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

### 技术栈总览

| 层 | 技术 / 说明 |
|---|---|
| 推理引擎 | `ort 2.0.0-rc.15`（ONNX Runtime + Windows `directml` GPU 加速），模型 `models/yolov8n.onnx` |
| 摄像头采集 | `nokhwa 0.10.11`（Windows MSMF USB）、`ffmpeg` 子进程（RTSP）、Mock |
| 图像处理 | `image 0.25`（PNG/JPEG 编解码、叠加） |
| Web 框架 | `axum 0.8` + `async-stream 0.3`（REST API、MJPEG 流、控制台托管） |
| 异步运行时 | `tokio 1.54`（多线程、定时、进程、网络、文件、信号） |
| HTTP / 序列化 | `reqwest 0.12`（`rustls-tls`）、`serde` / `serde_json` / `toml 0.9` / `clap 4.5` |
| 系统集成 | `windows-service 0.8.1`、`windows-sys 0.61`（SAPI 音频播放、JobObject、单实例互斥） |
| 容器（可选） | `Dockerfile`（无头 RTSP/Mock 镜像） |

<details>
<summary><b>🧩 展开查看 Crate 拆分细节与项目目录结构</b></summary>

| 层 / Crate | 隔离的重依赖或解耦边界 | 直接收益 |
|---|---|---|
| `crates/tvg-domain` | TOML 配置、几何、近区策略、IoU 轨迹跟踪、事件/状态模型与 trait | 零硬件/网络重依赖，支持亚秒级 `cargo test -p tvg-domain` |
| `crates/tvg-infra-vision` | YOLOv8n ONNX 检测器；隔离 `ort`、`cfg(windows)` `directml`、`image` | 与相机、执行器、Web 4 路并行编译 |
| `crates/tvg-infra-camera` | MSMF/RTSP/Mock 采集；隔离 `cfg(windows)` `nokhwa` | Linux Docker / macOS RTSP/Mock 构建干净无 Windows 依赖 |
| `crates/tvg-infra-actuators` | ADB/Roku/HTTP/Command、SAPI、叠加、Windows 服务、单实例 | 平台系统 API 严格限定在 Windows |
| `crates/tvg-interfaces-web` | `axum 0.8`、`async-stream`、内嵌 `assets/dashboard.html`、MJPEG 流 | 改动 Web 跳过 ONNX 与摄像头重编 |
| `crates/tv-guard-app` | 主循环编排、`clap` CLI、macOS `clang_rt.osx` `build.rs` | 保持 `DirectML.dll` 输出与 `Dockerfile` 零改动兼容 |

```text
tv-guard/
├─ crates/
│  ├─ tvg-domain/             领域层：config / event / frame / geometry / policy / state / tracker / traits
│  ├─ tvg-infra-vision/       基础设施层：YOLOv8n ONNX / DirectML 推理与 NMS
│  ├─ tvg-infra-camera/       基础设施层：MSMF / RTSP / Mock 摄像头采集
│  ├─ tvg-infra-actuators/    基础设施层：ADB / Roku / HTTP / Command、SAPI、叠加、Windows 服务、单实例
│  ├─ tvg-interfaces-web/     接口层：Axum 本地 Web 控制台、HTTP API 与 MJPEG 预览
│  └─ tv-guard-app/           启动入口与编排（main.rs / app.rs / build.rs）
├─ models/                    YOLOv8n 模型（yolov8n.onnx，AGPL-3.0）与 MODEL_LICENSE.md
├─ assets/                    dashboard.html、控制台截图、遮挡画面
├─ docs/                      设计、部署、API、平台边界、验收、反馈与发布说明
├─ scripts/                   模型下载、遮挡图生成、语音测试、启动项与 ADB 配置脚本
├─ .github/workflows/         统一发布工作流（release.yml）
├─ config.example.toml        配置样例（另含 config.demo.toml / config.docker.toml）
├─ Dockerfile                 无头 RTSP/Mock 镜像构建
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

</details>

---

## 💻 支持的平台与产物

前往 [最新 Release](https://github.com/shuying-code/tv-guard/releases) 下载（含 `SHA256SUMS.txt`）：

| 平台 | 状态 | 摄像头 | 语音 / 后台 | 预编译产物 |
|---|---|---|---|---|
| **Windows x64** | ✅ 实机验证（登录启动） | MSMF USB（实机）/ RTSP / Mock | SAPI 中文 / 登录启动或服务 | `tv-guard-v*-win64.zip`（含 `DirectML.dll` 与模型） |
| **macOS（Apple Silicon arm64）** | ✅ CI 构建 | RTSP（需 `ffmpeg`）/ Mock | 无 SAPI / 无 Windows 服务 | `tv-guard-v*-macos-arm64.tar.gz`（Intel 未提供） |
| **Linux x64** | ✅ CI 构建 | RTSP（需 `ffmpeg`）/ Mock | 无 SAPI / 可用 systemd | `tv-guard-v*-linux-x64.tar.gz` |
| **Docker**（可选） | CI 构建 | RTSP / Mock | 无音频 / 无 USB | `ghcr.io/shuying-code/tv-guard:latest` |

> 本版本不新增 Linux V4L2 / macOS AVFoundation 原生 USB 后端；macOS/Linux 产物面向 RTSP/Mock 部署与协议联调。

---

## 🚀 快速开始

### Windows 预编译包

```powershell
# 1. 检查 USB 摄像头并抓帧
.\tv-guard.exe probe-camera --grab probe.png

# 2. 复制并编辑配置（至少修改 [camera] 与 [[tv.targets]]）
Copy-Item config.example.toml config.toml
notepad config.toml

# 3. 启动守护进程并打开 http://127.0.0.1:47831
.\tv-guard.exe run --config config.toml

# 4. 后台运行（USB 摄像头推荐登录隐藏启动；RTSP 可装为 Windows 服务）
.\tv-guard.exe install-startup --config config.toml
# .\tv-guard.exe install-service --config config.toml   （管理员）
# 卸载：.\tv-guard.exe uninstall-startup  或  .\tv-guard.exe uninstall-service
```

### Docker（无头 RTSP / Mock）

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

<details>
<summary><b>🛠️ 展开查看多平台源码构建与 Android TV ADB 配置示例</b></summary>

需要 **Rust 1.92+**（`edition = "2024"`）。模型缺失时可运行 `scripts/download-model.ps1`。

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

#### Android TV / 电视盒子（ADB）配置示例

```powershell
adb connect 192.168.1.23:5555
adb devices
```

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

同时支持 **Roku ECP**、**HTTP Webhook**（Home Assistant / Node-RED / ESP32）、**命令模板**（HDMI-CEC / 红外 CLI）与 **Mock** 适配器，控制失败每 10 秒自动重试。

</details>

---

## ⚙️ 配置与 API

<details>
<summary><b>展开查看配置段落、环境变量、数据目录与 Web API 端点</b></summary>

### 配置段落（`config.example.toml`）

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
| `[logging]` / `[privacy]` | 日志目录（默认 `logs`）、级别；`retain_days` / `save_snapshots` 为预留字段 |

常用环境变量：`TV_GUARD_LOG`、`TV_GUARD_BENCH_IMAGE`、`LOCALAPPDATA` / `APPDATA` / `USERPROFILE`、`MACOSX_DEPLOYMENT_TARGET` / `RUSTFLAGS`、`CC`。

数据目录：Windows 默认 `%LOCALAPPDATA%\tv-guard`；Linux / macOS 需在 `[app].data_dir` 显式填写绝对路径；Docker 为 `/data/config.toml`。

### Web API（默认 `http://127.0.0.1:47831`）

若配置了 `web.auth_token`，除 `/` 与 `/api/stream.mjpg` 外需携带 `Authorization: Bearer <token>`；`/api/stream.mjpg` 使用 `?token=<token>`。

| 方法 | 端点 | 说明 |
|---|---|---|
| `GET` | `/` | Web 控制台页面（`assets/dashboard.html`） |
| `GET` | `/api/status` | 系统状态（状态机、布防、摄像头、检测器、FPS、推理耗时、电视健康度、近区多边形） |
| `GET` | `/api/config` | 脱敏后的运行配置 |
| `GET` | `/api/events?limit=50` | 最近事件 JSON 数组 |
| `GET` | `/api/stream.mjpg` | 实时 MJPEG 视频流（叠加近区与检测框） |
| `POST` | `/api/arm` / `/api/disarm` | 布防 / 撤防（强制执行中则恢复电视） |
| `POST` | `/api/parent` / `/api/parent/clear` | 进入（`{"minutes": 30}`）/ 退出家长模式 |
| `POST` | `/api/zone` | 保存近区多边形到 `config.toml` |
| `POST` | `/api/test/voice` / `pause` / `block` / `resume` | 测试语音 / 暂停 / 遮挡 / 恢复 |

完整说明见 [docs/API.md](docs/API.md)。

</details>

---

## 🧪 验收与隐私

- **Windows 实机验证**：25 个单元测试通过；真实 USB/MSMF 摄像头跑通“近区触发 → 语音提醒 → 暂停/遮挡 → 离开恢复”全链路；登录隐藏启动、单实例互斥、失败 10 秒重试已实测。
- **未实机验证**：Android TV 盒子 ADB、Roku、HTTP Webhook、HDMI-CEC、RTSP 摄像头需按实际设备联调。
- **隐私**：帧只在内存中处理，默认不录像不截图不上传；不做人脸识别不存 embedding；默认仅监听回环地址。

---

## ❓ 常见问题

<details>
<summary><b>能判断“这是不是儿童”吗？为什么不用人脸识别？</b></summary>
单张 RGB 图无法可靠判断年龄，默认 `any_person` 最稳（`child_height` / `child_ratio` 为启发式）。全人体检测能识别背对、侧对、低头和蹲坐的孩子，也避免采集人脸特征。
</details>

<details>
<summary><b>Windows 服务模式为什么看不到 USB 摄像头？</b></summary>
Windows 服务运行在 Session 0，部分 USB 摄像头无法跨会话访问；家用 USB 请用 `install-startup`，RTSP 再用服务模式。
</details>

<details>
<summary><b>macOS / Linux 能直接用 USB 摄像头吗？</b></summary>
本版本不能。macOS/Linux 产物面向 RTSP/Mock，不含 MSMF/SAPI/Windows 服务。
</details>

<details>
<summary><b>Android 盒子暂停键无效怎么办？</b></summary>
尝试 `pause_keycode = 85`，或改用 `cmd media_session dispatch pause/play` 命令模板。
</details>

<details>
<summary><b>模型可以商用吗？</b></summary>
代码 MIT；`models/yolov8n.onnx` 来自 Ultralytics YOLOv8n，采用 AGPL-3.0。商业分发前请确认模型许可或替换为许可兼容模型，详见 [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md)。
</details>

---

## 📚 文档与许可

<details>
<summary><b>展开查看完整文档索引</b></summary>

| 文件 | 内容 |
|---|---|
| [docs/DESIGN.md](docs/DESIGN.md) | 总体架构、检测/距离判定、近区标定、电视适配、状态机、隐私与故障恢复 |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | 摄像头摆放、ADB、近区标定、后台运行与验收清单 |
| [docs/API.md](docs/API.md) | Web API 接口 |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows / macOS / Linux / Docker 支持边界与已知限制 |
| [docs/VERIFICATION.md](docs/VERIFICATION.md) | Windows 实机验收、测试结果与未验证边界 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用反馈指南 |
| [docs/RELEASE_NOTES_v0.1.1.md](docs/RELEASE_NOTES_v0.1.1.md) | v0.1.1 发布说明 |
| [models/MODEL_LICENSE.md](models/MODEL_LICENSE.md) | YOLOv8n 模型许可证说明（AGPL-3.0） |

</details>

## 🤝 参与贡献与反馈

欢迎前往 [GitHub Issues](https://github.com/shuying-code/tv-guard/issues/new/choose) 反馈问题，提交前请先阅读 [使用反馈指南](docs/FEEDBACK.md)。

- 📜 [更新日志](CHANGELOG.md) · 🤝 [贡献指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行为准则](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 贡献者与趋势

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
  <p>⭐ 如果 <b>TV Guard</b> 守护了你家孩子的用眼健康，欢迎点一颗 Star 支持！</p>
  <p>
    <a href="https://github.com/shuying-code/tv-guard/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/tv-guard/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回顶部</a>)</p>
