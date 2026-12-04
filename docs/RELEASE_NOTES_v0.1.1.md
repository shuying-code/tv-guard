# TV Guard v0.1.1 发布说明

发布日期：2026-12-03

## 重点

- README / GitHub 展示按 `navicat-rs` 模板完善：功能矩阵、平台支持、构建、Release、FAQ、项目结构与文档索引。
- 新增三平台 CI（Windows / macOS / Ubuntu）与跨平台 Release 打包。
- 新增 Docker 无头镜像配置（仅 RTSP/Mock）。
- 版本号升至 `0.1.1`，补充 Cargo 仓库元数据。
- 修复 macOS 下 ONNX Runtime 静态库的 `clang_rt.osx` 链接问题，三平台 CI 已全部通过。

## 产物

| 平台 | 文件 | 运行范围 |
| --- | --- | --- |
| Windows x64 | `tv-guard-v0.1.1-win64.zip` | MSMF USB（实机）/ RTSP（代码路径）/ Mock；SAPI；登录启动（已实测）/ Windows 服务（已实现，未独立实机验收） |
| macOS arm64 | `tv-guard-v0.1.1-macos-arm64.tar.gz` | RTSP / Mock 代码路径；无 MSMF/SAPI/Windows 服务（未实机联调；Intel x86_64 未提供，因 ORT 预编译库仅支持 arm64） |
| Linux x64 | `tv-guard-v0.1.1-linux-x64.tar.gz` | RTSP / Mock 代码路径；无 MSMF/SAPI/Windows 服务（未实机联调） |
| 全部 | `SHA256SUMS` | 发布包校验和 |

## 已知限制

- 单张 RGB 画面不能可靠判断年龄；默认 `any_person` 模式最稳。
- macOS/Linux 不含原生 USB 摄像头、SAPI 语音与 Windows 服务；RTSP 需要 `ffmpeg`。
- Docker 无音频、无 USB、无 Windows 服务，仅用于无头 RTSP/Mock。
- Android TV 真机适配依赖具体 ROM 的媒体键与 ADB 权限；如 127 无效可改 85。
- `privacy.save_snapshots` 与 `logging.retain_days` 为预留字段，当前版本尚未读取执行。

## 升级说明

替换旧版可执行文件与 `models/` 即可；`config.toml` 保持兼容。升级后请在控制台执行一次“测试暂停 / 测试遮挡 / 测试恢复”。
