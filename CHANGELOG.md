# 更新日志（Changelog）

本项目遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

## [Unreleased]

### 性能

- 检测线程改为“最新帧”调度：旧帧自动丢弃，按 `detection.interval_ms` 限频，显著降低延迟与 CPU 占用。
- Windows 默认启用 DirectML GPU 推理（`detection.execution_provider = "auto"`），启动时按实际检测间隔做延迟基准，失败或明显过慢自动回退 CPU；关闭 ONNX 线程自旋。
- 预处理改为复用缓冲的零整帧拷贝实现，后处理只读取 person 类别分数。
- MJPEG 预览迁移到独立线程并按需编码；无浏览器观看时不生成 JPEG，多客户端共享同一帧缓存。
- Mock 摄像头按配置帧率节流，Web 控制台减少重复 DOM 重建并在页面隐藏时暂停轮询。

## [0.1.1] - 2026-12-03

### 新增

- 三平台 CI 构建矩阵：Windows / macOS / Ubuntu，执行格式检查、测试与 release 构建。
- `build.yml` 跨平台 Release 打包：Windows x64 zip、macOS arm64 tar.gz、Linux x64 tar.gz、`SHA256SUMS`。
- 可选 Docker / GHCR 无头镜像（仅 RTSP/Mock，无音频、无 USB、无 Windows 服务）。
- `docs/PLATFORMS.md` 平台支持边界与限制说明。
- `assets/screenshot-dashboard.png` 控制台截图。
- Issue 模板、贡献指南、安全策略、行为准则、编辑器与换行规范。

### 变更

- README 按 `navicat-rs` 模板重写：定位、功能、平台矩阵、构建、Release、FAQ、项目结构与文档索引。
- 版本号从 `0.1.0` 升至 `0.1.1`；补充 `repository` / `homepage` / `keywords` 等 Cargo 元数据。
- 明确“全人体检测 + 近区多边形判定”为唯一主链路，不降级为仅人脸检测。
- 明确 macOS/Linux 为 RTSP/Mock 构建支持，不含 MSMF/SAPI/Windows 服务与原生 USB。

### 文档

- `config.example.toml` 的 `voice.engine` 注释改为 `sapi | none`，注明非 Windows 只能 `enabled = false`。
- 标注 `[privacy].save_snapshots` 与 `[logging].retain_days` 为预留字段，当前版本未读取执行。
- `docs/API.md` 与实际路由对齐，仅保留已实现的接口。

## [0.1.0] - 2026-12-03

### 新增

- 初始版本：YOLOv8n ONNX 全人体检测、近区多边形、轨迹平滑、分级语音提醒、电视暂停/遮挡/恢复。
- Windows MSMF USB 摄像头、FFmpeg RTSP、Mock 摄像头。
- Android ADB、Roku、HTTP Webhook、命令模板与 Mock 电视适配器。
- 本地 Web 控制台、近区标定、事件流、家长模式。
- Windows 登录隐藏启动、Windows 服务、单实例互斥与异常恢复。
- Windows x64 Release 包与真实 USB 摄像头验证记录。

[0.1.1]: https://github.com/shuying-code/tv-guard/releases/tag/v0.1.1
[0.1.0]: https://github.com/shuying-code/tv-guard/releases/tag/v0.1.0
