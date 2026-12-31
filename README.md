# TV Guard 电视护眼守卫

**本地优先的儿童电视距离守护系统。** 摄像头检测进入电视近区的人体目标，先语音提醒；宽限期后仍未离开就暂停并遮挡电视，离开后自动恢复播放。

> 无账号、无订阅、无遥测、无云端上传。默认只监听 `127.0.0.1:47831`，视频帧只在内存中处理。

<p>
  <img alt="CI" src="https://github.com/shuying-code/tv-guard/actions/workflows/ci.yml/badge.svg">
  <img alt="Build" src="https://github.com/shuying-code/tv-guard/actions/workflows/build.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.92%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/tv-guard/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/tv-guard?display_name=tag"></a>
</p>

![TV Guard 本地控制台](assets/screenshot-dashboard.png)

---

## 解决什么问题

孩子看电视频繁往前凑，距离过近会加重用眼负担。TV Guard 用一台普通摄像头持续观察电视前方区域：

1. **识别进入近区的人体**（不是只找人脸，背对、侧对镜头也能检测）；
2. **先语音提醒**：“小朋友，离电视远一点”；
3. **宽限期后仍不离开**：暂停播放，并可用主页、黑屏/亮度或图片遮住电视；
4. **离开安全距离并稳定一段时间**：自动恢复播放；
5. 全程后台运行，本地 Web 控制台可看画面、标定近区、测试电视控制。

## 核心能力

- **YOLOv8n ONNX 全人体检测**：COCO `person` 类，支持背对/侧对/低头场景；人脸不作为主判定链路。
- **多边形近区 + 脚点判定**：在画面上点选 4–8 个点围出电视前危险区，按人体框底部中心判定站位。
- **分级状态机**：`监控 → 语音提醒 → 暂停/遮挡 → 冷却 → 恢复`，支持防抖、重复提醒和恢复冷却。
- **电视/盒子控制**：Android TV/盒子 ADB、Roku ECP、通用 HTTP Webhook、任意命令模板（HDMI-CEC/红外等）。
- **遮挡模式**：Android 盒子支持回主页、亮度置零、图片遮罩；HTTP/命令适配器可对接遮罩 APK、智能家居场景。
- **中文语音提醒**：Windows SAPI 预生成 WAV 缓存，异步播放，不阻塞检测。
- **本地 Web 控制台**：实时 MJPEG 预览、近区编辑、状态卡、事件流、测试语音/暂停/遮挡/恢复。
- **后台运行**：Windows 登录隐藏启动（计划任务 + 启动文件夹回退，已实测）或 Windows 服务（已实现，未独立实机验收）；单实例互斥避免双开。
- **故障恢复**：执行强制动作前落盘 `runtime-state.json`，异常退出后重启自动恢复电视。
- **隐私保护**：默认不录像、不落盘、不上传、不存人脸；控制台默认仅回环访问。

### 为什么不是“只做人脸检测”

儿童经常背对电视、侧坐、蹲在地上或低头玩玩具，人脸检测会大量漏检。TV Guard 的主链路是 **全人体检测**；只有人体框 + 近区几何关系参与触发。单张 RGB 画面无法可靠判断年龄，默认 `target_mode = "any_person"` 最稳；`child_height` / `child_ratio` 仅作为可选启发式，并明确标注误差与局限。

## 目录结构（DDD 四层架构）

```text
src/
├── interfaces/       # 接口层：本地 Web 控制台、HTTP API 与 MJPEG 预览 (web.rs)
├── application/      # 应用层：检测流水线、策略执行与服务生命周期 (app.rs)
├── domain/           # 领域层：几何、事件、状态、策略与目标轨迹 (geometry/event/state/policy/tracker)
├── infrastructure/   # 基础设施层：配置、采集、ONNX 检测、语音、电视控制、叠加、单实例与 Windows 服务
└── main.rs           # CLI 与服务入口
```

## 工作流程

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

## 支持的平台

| 平台 | 状态 | 摄像头 | 语音 | 后台运行 | 说明 |
|---|---|---|---|---|---|
| **Windows x64** | ✅ 实机验证（登录启动）；Windows 服务未独立验收 | MSMF USB（实机）/ RTSP（代码路径）/ Mock | SAPI 中文 | 登录启动（已实测）/ Windows 服务（已实现，未独立实机验收） | 推荐家用平台，Release 含 `tv-guard.exe` + `DirectML.dll` + 模型 |
| **macOS（Apple Silicon arm64）** | ✅ CI 构建 | RTSP（代码路径）/ Mock | 无（SAPI 仅 Windows） | 无 Windows 服务 | **不含 MSMF 原生 USB、SAPI、Windows 服务**；RTSP 需安装 `ffmpeg`；Intel x86_64 未提供预编译包（ORT 预编译库仅支持 arm64） |
| **Linux x64** | ✅ CI 构建 | RTSP（代码路径）/ Mock | 无（SAPI 仅 Windows） | 无 Windows 服务 | **不含 MSMF 原生 USB、SAPI、Windows 服务**；RTSP 需安装 `ffmpeg`；可使用 systemd 自行托管 |
| **Docker**（可选） | CI 构建（未实机运行） | RTSP / Mock | 无音频 | 容器编排 | 仅用于无头 RTSP/Mock；**无 USB、无音频、无 Windows 服务** |

> 本版本不新增 Linux V4L2 / macOS AVFoundation 原生 USB 后端；如后续需要，必须先更新 `docs/DESIGN.md` 并完成实机验证。macOS/Linux 的 CI 产物用于 RTSP/Mock 部署与协议联调，不等同于 Windows 家用 USB 完整体验。

## 快速开始（Windows）

### 1. 检查摄像头

```powershell
.\tv-guard.exe probe-camera --grab probe.png
```

会列出 USB 摄像头并抓取一帧到 `probe.png`。

### 2. 配置

```powershell
Copy-Item config.example.toml config.toml
notepad config.toml
```

至少修改：

- `[camera]`：USB 摄像头序号，或 `backend = "rtsp"` + `rtsp_url`；
- `[[tv.targets]]`：电视盒子类型、ADB 地址或 HTTP Webhook；
- `[web]`：默认 `127.0.0.1:47831` 通常不用改。

### 3. 运行

```powershell
.\tv-guard.exe run --config config.toml
```

打开 <http://127.0.0.1:47831>：

1. 点“编辑近区”，在画面上点 4–8 个点围出电视前的危险区；
2. 点“保存近区”；
3. 用“测试语音 / 测试暂停 / 测试遮挡 / 测试恢复”验证电视控制；
4. 站到近区内测试完整流程。

### 4. 后台运行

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

## macOS / Linux（RTSP / Mock）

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

## 构建

需要 **Rust 1.92+**（`ort` 2.0 rc 的最低要求）。模型已放在 `models/yolov8n.onnx`；缺失时可运行 `scripts/download-model.ps1`（Windows）或从 Hugging Face 镜像下载。

### Windows（MSVC）

```powershell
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

## 预编译产物 / 跨平台构建

- **Releases**：<https://github.com/shuying-code/tv-guard/releases>
- **Windows x64**：`tv-guard-v*-win64.zip`（含 exe、DirectML.dll、模型、配置、文档、脚本）
- **macOS arm64**：`tv-guard-v*-macos-arm64.tar.gz`（Apple Silicon；RTSP/Mock；Intel x86_64 未提供预编译包，因当前 ORT 预编译库仅支持 arm64）
- **Linux x64**：`tv-guard-v*-linux-x64.tar.gz`（RTSP/Mock）
- **SHA256SUMS**：每个 Release 附带校验和
- **CI 矩阵**：`.github/workflows/ci.yml` 在 `windows-latest / macos-latest / ubuntu-latest` 运行 `cargo fmt --check`、`cargo test`、`cargo build --release`
- **发布工作流**：`.github/workflows/build.yml` 由 `v*` tag 触发，三平台打包并附加到 GitHub Release

## Docker（无头 RTSP，可选）

```bash
docker pull ghcr.io/shuying-code/tv-guard:latest
docker run --rm -p 47831:47831 \
  -v "$PWD/config.docker.toml:/data/config.toml:ro" \
  ghcr.io/shuying-code/tv-guard:latest
```

`config.docker.toml` 默认是 Mock 演示；生产环境请改为 RTSP 并填写 `rtsp_url`，同时把 `web.auth_token` 改成足够长的随机值。容器内**无音频设备、无 USB 摄像头、无 Windows 服务**，仅支持 RTSP/Mock 与 HTTP/命令类电视控制。

## Android TV / 电视盒子（ADB）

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

## 通用电视控制适配

- **Roku（ECP）**：`/keypress/Play`、`/keypress/Home`、`/launch/<app-id>`；
- **HTTP Webhook**：Home Assistant、Node-RED、ESP32 红外网关；
- **命令模板**：HDMI-CEC（`cec-client`）、红外 CLI、厂商脚本；
- **Mock 适配器**：演示与自动化测试。

多种适配器可同时配置，单个失败不影响其他目标；控制失败每 10 秒自动重试。

## Web 控制台

默认 `http://127.0.0.1:47831`：

- 状态卡：布防状态、摄像头、检测器、FPS、推理耗时、电视适配器健康度；
- 实时预览：MJPEG + 近区多边形 + 检测框；
- 近区标定：4–8 点多边形保存到配置文件；
- 控制与自检：布防/撤防、家长模式、测试语音/暂停/遮挡/恢复；
- 事件流：最近状态变化与错误。

如改为 `0.0.0.0` 监听，必须设置 `web.auth_token`，否则程序拒绝启动。

## 配置与数据目录

完整样例见 `config.example.toml`。常用段落：

| 段落 | 说明 |
|---|---|
| `[app]` | 实例名、数据目录、启动即布防、日志级别 |
| `[camera]` | `msmf` / `rtsp` / `mock`、设备序号、分辨率、ffmpeg 路径 |
| `[detection]` | 模型路径、置信度、NMS、线程数、检测间隔 |
| `[zone]` | 归一化近区多边形、脚点判定、重叠阈值 |
| `[calibration]` | 地面单应性、相机高度、垂直视场角、成人参考框 |
| `[policy]` | 目标模式、触发/宽限/清空/冷却时间 |
| `[voice]` | SAPI 语音参数与提醒文案 |
| `[tv]` | 多目标电视适配器数组 |
| `[web]` | 监听地址、端口、访问 Token |
| `[logging]` | 日志目录、级别；`retain_days` 为预留字段（当前未执行） |
| `[privacy]` | `save_snapshots` 为预留字段（当前未实现截图保存） |

Windows 默认数据目录：`%LOCALAPPDATA%\tv-guard`（事件 `events.jsonl`、语音缓存 `voice\`、强制状态 `runtime-state.json`）。日志默认写入项目目录 `logs/`。

macOS/Linux 上 `%LOCALAPPDATA%` 不会自动展开，请在 `[app].data_dir` 填写绝对路径（如 `/home/<user>/.local/share/tv-guard`）。

## 隐私与安全

- 视频帧只在内存中处理，默认不录像、不截图、不上传；
- 事件日志只记录时间、目标数量、区域状态与动作结果，不记录人脸/画面；
- 不做人脸识别，不存储人脸 embedding，不建立身份档案；
- 默认只监听回环地址；局域网访问必须配置 `auth_token`；
- 建议在家庭公共区域安装摄像头，并告知孩子系统在工作。

## 验收与测试

- **Windows 实机验证**：25 个单元测试全部通过（另有 1 个手动性能基准默认忽略）；真实 USB/MSMF 摄像头下完成“近区触发 → 语音提醒 → 暂停/遮挡 → 离开恢复”全链路。
- **Mock 全链路**：`monitoring → warning → enforcing → cooldown → monitoring` 自动闭环。
- **Windows 后台能力**：登录隐藏启动、单实例互斥、控制失败 10 秒重试已实测。
- **CI 构建矩阵**：GitHub Actions 在 Windows / macOS / Ubuntu 执行格式检查、测试与 release 构建；macOS/Linux 仅代表 RTSP/Mock 可构建，未做真实 RTSP 联调。
- **未实机验证**：Android TV 盒子 ADB、Roku、Home Assistant/HTTP、HDMI-CEC 命令模板、RTSP 摄像头需要按实际设备现场联调。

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

## 问题反馈

欢迎通过 GitHub Issues 反馈：<https://github.com/shuying-code/tv-guard/issues/new/choose>。提交前请阅读 [使用反馈指南](docs/FEEDBACK.md)，尽量附上版本、系统、摄像头后端、配置片段与日志。

## 项目结构

```text
tv-guard/
├─ src/
│  ├─ main.rs            CLI 入口、摄像头探测、启动项/服务安装
│  ├─ app.rs             采集 → 检测 → 轨迹 → 状态机主流程
│  ├─ camera.rs          MSMF / RTSP / Mock 摄像头源
│  ├─ detector.rs        YOLOv8n ONNX 推理与 NMS
│  ├─ geometry.rs        近区多边形、脚点、单应性、身高估算
│  ├─ tracker.rs         IoU 轨迹跟踪
│  ├─ policy.rs          状态机与冷却
│  ├─ tv.rs              ADB / Roku / HTTP / Command / Mock 适配器
│  ├─ audio.rs           SAPI 语音缓存与异步播放
│  ├─ web.rs             Axum Web 控制台与 API
│  ├─ service.rs         Windows 服务
│  └─ state.rs / event.rs / overlay.rs
├─ models/yolov8n.onnx   YOLOv8n 模型（AGPL-3.0）
├─ assets/               控制台截图、遮挡画面、dashboard.html
├─ docs/                 DESIGN / DEPLOYMENT / API / PLATFORMS / FEEDBACK / 发布说明
├─ scripts/              模型下载、语音、ADB、启动脚本
├─ config.example.toml   配置样例
├─ .github/workflows/    CI / 跨平台构建 / Docker
├─ Dockerfile            无头 RTSP 镜像
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md
```

## 文档

| 文件 | 内容 |
|---|---|
| `docs/DESIGN.md` | 总体架构、检测/距离判定、近区标定、电视适配、状态机、隐私与故障恢复 |
| `docs/DEPLOYMENT.md` | 摄像头摆放、ADB、近区标定、后台运行与验收清单 |
| `docs/API.md` | Web API 接口 |
| `docs/PLATFORMS.md` | Windows/macOS/Linux/Docker 支持边界与已知限制 |
| `docs/VERIFICATION.md` | Windows 实机验收、测试结果与未验证边界 |
| `docs/FEEDBACK.md` | 使用反馈指南 |
| `docs/RELEASE_NOTES_v0.1.1.md` | v0.1.1 发布说明 |
| `CHANGELOG.md` | 版本更新记录 |

## 许可证

代码：[MIT](LICENSE)。模型：`models/yolov8n.onnx` 为 Ultralytics YOLOv8n，AGPL-3.0，详见 `models/MODEL_LICENSE.md`。
