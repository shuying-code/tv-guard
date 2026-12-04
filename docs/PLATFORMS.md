# TV Guard 平台支持边界

本文档明确各平台“能做什么、不能做什么”，避免把 CI 构建成功误解为完整功能等价。

## 总览

| 能力 | Windows x64 | macOS | Linux x64 | Docker |
| --- | --- | --- | --- | --- |
| MSMF 原生 USB 摄像头 | ✅ 已实机验证 | ❌ | ❌ | ❌ |
| FFmpeg RTSP 摄像头 | 代码路径已实现（未接真实流） | 代码路径已实现（未接真实流） | 代码路径已实现（未接真实流） | 代码路径已实现（未实机运行） |
| Mock 摄像头 | ✅ | ✅ | ✅ | 镜像内已编译（未实机运行） |
| YOLOv8n 全人体检测 | ✅ | ✅ | ✅ | 镜像内已编译（未实机运行） |
| 近区多边形 / 状态机 | ✅ | ✅ | ✅ | 镜像内已编译（未实机运行） |
| Windows SAPI 语音 | ✅ | ❌ | ❌ | ❌ |
| Android ADB / Roku / HTTP / Command | 代码路径已实现（未接真机） | 代码路径已实现（未接真机） | 代码路径已实现（未接真机） | 代码路径已实现（未实机运行） |
| 登录隐藏启动 | ✅ 实机验证 | ❌ | ❌ | ❌ |
| Windows 服务 | 已实现（未独立实机验收） | ❌ | ❌ | ❌ |
| 单实例保护 | ✅ 命名互斥锁 | ⚠️ 当前为占位实现 | ⚠️ 当前为占位实现 | ⚠️ 由容器编排保证 |
| Web 控制台 | ✅ 实机验证 | CI 构建（未实机） | CI 构建（未实机） | CI 构建（未实机运行） |

## Windows x64

- 推荐家用平台，Release 提供 `tv-guard.exe`、`DirectML.dll` 与 `yolov8n.onnx`。
- USB 摄像头使用 Media Foundation（`nokhwa input-msmf`）。
- 语音使用 PowerShell + `System.Speech` 生成 WAV，`PlaySoundW` 异步播放。
- 后台运行支持计划任务/启动文件夹与 Windows 服务；其中登录隐藏启动已实测，Windows 服务安装/运行尚未独立实机验收。
- 已知限制：Windows 服务运行在 Session 0，部分 USB 摄像头无法访问，家用请用 `install-startup`。

## macOS（Apple Silicon arm64）

- Mock 采集与检测/状态机/Web 控制台已通过 CI；RTSP、ADB/HTTP/Command 仅代码路径已实现，尚未在本机接真实流/真机验证。
- 需要 `ffmpeg` 用于 RTSP；Rust 1.92+；最低系统版本 **macOS 13.4+**（ONNX Runtime 静态库按 13.4 构建）。
- 本机构建前设置 `export MACOSX_DEPLOYMENT_TARGET=13.4`；如链接报部署目标相关错误，再补充 `export RUSTFLAGS='-C link-arg=-mmacosx-version-min=13.4'`。
- 预编译包仅提供 Apple Silicon arm64；Intel x86_64 未提供，因为当前 `ort` / ONNX Runtime 预编译库仅有 `aarch64-apple-darwin`。
- **不支持**：MSMF 原生 USB（本版本未实现 AVFoundation 后端）、SAPI 语音、Windows 服务、登录隐藏启动。
- 语音请设置 `[voice].enabled = false`，使用外部音响/智能家居联动。
- 数据目录：默认 `%LOCALAPPDATA%/tv-guard` 不会在 macOS 展开；请在 `[app].data_dir` 填写绝对路径，例如 `/Users/<name>/Library/Application Support/tv-guard`。
- 后台托管可使用 `launchd`（需自行编写 plist）。

## Linux x64

- Mock 采集与检测/状态机/Web 控制台已通过 CI；RTSP、ADB/HTTP/Command 仅代码路径已实现，尚未在本机接真实流/真机验证。
- 需要 `ffmpeg`；Rust 1.92+；运行库为 glibc（与构建镜像兼容）。
- **不支持**：MSMF 原生 USB（本版本未实现 V4L2 后端）、SAPI 语音、Windows 服务、登录隐藏启动。
- 语音请设置 `[voice].enabled = false`，使用外部音响/智能家居联动。
- 数据目录：默认 `%LOCALAPPDATA%/tv-guard` 不会在 Linux 展开；请在 `[app].data_dir` 填写绝对路径，例如 `/home/<user>/.local/share/tv-guard`。
- 后台托管可使用 systemd（需自行编写 unit）。

## Docker（无头 RTSP/Mock）

- Docker 镜像由 CI 构建（当前未实际运行容器）；仅面向无头 RTSP / Mock 场景。
- **无音频设备**：容器内不能播放 SAPI/语音，配置必须 `[voice].enabled = false`。
- **无 USB 摄像头**：不能使用 MSMF；需要 USB 请直接在 Windows 主机运行。
- **无 Windows 服务**：由容器编排（Docker Compose / Kubernetes）负责重启与开机启动。
- 默认 `config.docker.toml` 使用 Mock 演示；生产请改为 RTSP 并更换 `web.auth_token`。

## 构建验证口径

- Windows：本机 `cargo test` + `cargo build --release` + 真实 USB 摄像头验证。
- macOS/Linux：GitHub Actions `cargo fmt --check` + `cargo test` + `cargo build --release`；**不代表**原生 USB/SAPI/Windows 服务可用。
- 发布说明与 README 必须与上述口径一致；不得用“跨平台”暗示功能完全等价。
