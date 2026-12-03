# 安全策略（Security Policy）

## 支持的版本

我们优先修复**最新发布版本**中的安全问题。旧版本请先升级后复测。

## 上报漏洞

请**不要**在公开 issue / PR 中披露安全漏洞。请通过以下私有渠道上报：

- GitHub 仓库 **Security → Report a vulnerability**（Private vulnerability reporting）。

请在报告中尽量包含：

- 受影响的版本 / commit；
- 复现步骤或 PoC（概念验证）；
- 影响范围与潜在后果；
- 你的联系方式（可选）。

## 安全边界

- Web 控制台默认仅监听 `127.0.0.1`；如改为局域网监听，必须设置 `web.auth_token`。
- `config.toml` 可能包含 RTSP 密码、ADB 地址与 Web token，请勿提交到公开仓库。
- 电视控制会向 ADB/HTTP/命令目标发送动作；请只在可信本地网络使用。
- 视频帧默认不落盘、不上传；开启截图前请确认隐私合规。

## 处理流程

1. 收到报告后我们会尽快确认并评估严重程度；
2. 确认后修复并在后续版本中发布，同时于 Release / CHANGELOG 说明；
3. 未经修复前，请协助保密，避免公开细节。

感谢你对 **TV Guard** 及其用户安全的贡献。
