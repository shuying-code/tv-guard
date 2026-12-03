# 贡献指南（Contributing to TV Guard）

感谢你愿意为 **TV Guard** 贡献力量！提交前请先阅读本指南。

## 行为准则

参与本项目即表示你同意遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 环境要求

- Rust 稳定版工具链 **1.92+**（`ort` 2.0 rc 的最低要求）。
- 摄像头：Windows 原生 USB 使用 Media Foundation；macOS/Linux 当前仅支持 RTSP（需要 `ffmpeg`）或 Mock。
- Windows 语音使用 SAPI；macOS/Linux 本版本无 TTS，请设置 `[voice].enabled = false`。
- 建议使用 `cargo fmt` 与 `cargo clippy` 保持代码风格一致。

## 本地构建与测试

```bash
cargo fmt --all -- --check
cargo test --no-fail-fast
cargo build --release
```

Windows 可进一步执行：

```powershell
.\target\release\tv-guard.exe probe-camera --grab probe.png
.\target\release\tv-guard.exe run --config config.demo.toml
```

## 代码风格

- 遵循仓库根目录 [rustfmt.toml](rustfmt.toml) 与 [.editorconfig](.editorconfig)。
- 文本文件统一使用 UTF-8 + LF 换行（见 [.gitattributes](.gitattributes)）。
- 提交前确保 `cargo fmt --all -- --check` 与 `cargo test` 通过。

## 设计边界

- 主检测链路必须保持 **YOLOv8n 全人体检测 + 近区多边形/脚点判定**，不得降级为仅人脸检测。
- 本版本平台基线为 **Windows MSMF 原生 USB + RTSP/Mock 可移植**；新增 Linux V4L2、macOS AVFoundation、跨平台 TTS 等能力前，必须先更新 `docs/DESIGN.md` 并完成实机验证。
- 不得在 README / Release 中宣称未验证的平台能力。

## 提交信息规范

采用语义化前缀，标题使用祈使句、简明描述变更：

- `feat:` 新功能
- `fix:` 缺陷修复
- `docs:` 文档
- `refactor:` 重构（不改变行为）
- `perf:` 性能优化
- `test:` 测试
- `ci:` 持续集成 / 构建
- `chore:` 杂项

示例：`fix(tv): 修复 ADB 恢复亮度失败时未继续播放`

## 分支与 Pull Request

1. 从 `main` 切出功能分支：`feat/xxx`、`fix/xxx`。
2. 保持提交聚焦、单一目的。
3. 提交 PR 时请填写变更动机、影响范围与验证方式（日志 / 截图更佳）。
4. 合并前需通过 CI。

## 问题反馈

- 提 issue 前请先阅读 [docs/FEEDBACK.md](docs/FEEDBACK.md)。
- 安全漏洞请勿公开披露，改用 [SECURITY.md](SECURITY.md) 的私下上报流程。
