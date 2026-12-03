# 使用反馈指南

提交 Issue 前，请先确认：

1. 已阅读 [README](../README.md)、[部署手册](DEPLOYMENT.md) 与 [平台支持边界](PLATFORMS.md)；
2. 已搜索现有 issue，未发现相同问题；
3. 使用的是最新 Release 或最新 `main` 构建。

## Bug 报告请包含

- **版本 / commit**：例如 `v0.1.1 (a1b2c3d)`；
- **操作系统与架构**：Windows 11 x64 / macOS 14 arm64 / Ubuntu 22.04 x64；
- **摄像头后端**：`msmf` / `rtsp` / `mock`；
- **电视适配器**：`android_adb` / `roku` / `http` / `command` / `mock`；
- **复现步骤**：从启动到出现问题的完整步骤；
- **预期结果与实际结果**；
- **日志脱敏片段**：`logs/tv-guard.log.*` 与 `events.jsonl` 中相关片段（删除 token、密码、IP 等敏感信息）；
- **配置片段**：仅保留相关段落，必须删除 RTSP 密码、ADB 地址与 `web.auth_token`。

## 不要提交

- 未脱敏的完整 `config.toml`；
- 含人脸/家庭画面的截图或视频（除非你明确同意公开）；
- 安全漏洞细节（请走 [SECURITY.md](../SECURITY.md) 私密渠道）。

## 功能建议请包含

- 使用场景与要解决的问题；
- 期望的交互/配置方式；
- 是否涉及新的摄像头后端、电视品牌或平台能力；
- 如涉及平台扩展，请说明可提供的实机验证条件。

> 维护者通常每周集中处理一次 issue；信息越完整，定位越快。
