# TV Guard 验收与验证报告

验证日期：2026-12-03
验证主机：Windows x64 实机
工具链：Rust stable，`x86_64-pc-windows-msvc`

> 注：本报告主体为 2026-12-03 基线记录；2026-12-05 已完成性能优化复验，最新测试数量与关键指标见 2、3.1 节。

## 1. 结论

- Rust 工程编译成功，release 可执行程序正常运行。
- 25 个单元测试全部通过（25 passed / 0 failed / 1 ignored，忽略项为手动性能基准）。
- Mock 全链路通过：`monitoring → warning → enforcing → cooldown → monitoring`。
- 真实 USB 摄像头（USB/MSMF #0，640x480）验证通过：YOLOv8n 人体检测、近区判定、语音提醒、暂停、遮挡、撤防恢复均正常。
- release 版实测约 15 FPS，单帧推理约 13–21 ms（同一台机器，随画面复杂度波动）。
- 登录隐藏启动已在本机验证：计划任务因当前会话无权限被拒后，自动回退到当前用户“启动”文件夹，`wscript.exe` 可无窗口拉起后台进程，API 正常响应。
- 单实例互斥已实测：第一个实例运行时，第二个 `run` 返回“已有 TV Guard 实例正在运行，拒绝重复启动”。
- 电视控制失败重试已实测：使用故意失败的命令适配器，进入强制状态后每 10 秒重试一次并记录事件。

## 2. 构建与测试

```powershell
cargo fmt --check
cargo test --no-fail-fast
cargo build --release
```

结果：

```text
running 26 tests
test result: ok. 25 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out
Finished `release` profile [optimized] target(s)
```

测试覆盖：配置与校验、几何 IOU/多边形/单应性/身高估算、YOLO 输出解码与 NMS、模型加载与真实推理、跟踪 ID 保持与超时、策略状态机全周期（含撤防恢复）、Mock 摄像头帧、Mock 电视适配器、ADB 前台包名解析、VBS 引号转义、Windows verbatim 路径处理、Windows 单实例互斥。

## 3. 实机验证摘要

### 3.1 真实 USB 摄像头

配置：`config.real.toml`（摄像头 `msmf #0 640x480 15fps`，电视适配器 Mock，便于观察动作而不影响真实电视）。

```text
state = enforcing
camera = USB/MSMF #0 640x480 (请求 15fps)
detector = YOLOv8n ONNX 640x640 (CPU 基线)
fps ≈ 15.2（该次基线测试的采集 FPS）
inference_ms ≈ 13.8（CPU 基线）
tv.last_action = block
```

2026-12-05 性能优化复验（DirectML 自动选择）：检测约 9.4 FPS，单帧推理约 23.6 ms，进程 CPU 约 3.7%，内存约 125 MB；同机 CPU 模式约 18.7 ms/帧但 CPU 占用约 55%～67%，因此 `auto` 保持 DirectML GPU 路径。

事件序列：

```text
22:18:19 手动布防
22:18:19 状态切换: disarmed -> monitoring
22:18:20 播放语音提醒
22:18:20 状态切换: monitoring -> warning
22:18:28 儿童仍在近区，已暂停电视
22:18:28 已遮挡电视画面
22:18:28 状态切换: warning -> enforcing
22:18:37 手动撤防
22:18:37 儿童已离开，恢复电视播放
22:18:37 状态切换: enforcing -> disarmed
```

### 3.2 Mock 演示

`config.demo.toml` 在 release 版下自动完成：

```text
monitoring -> warning -> enforcing -> cooldown -> monitoring
```

同时 `GET /api/status`、`GET /api/events`、`GET /api/stream.mjpg`、`GET /`（控制台页面 HTTP 200）均正常。

### 3.3 登录隐藏启动

- `install-startup` 在当前无管理员权限会话中计划任务创建返回 Access denied；
- 程序自动回退到 `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\TvGuard-startup.vbs`；
- `wscript.exe //B` 启动后进程无窗口，Web API 返回 `camera_ok=true`、`detector_ok=true`；
- `uninstall-startup` 已清理启动脚本。

### 3.4 语音与恢复

- 中文 SAPI 语音缓存已生成并播放，样本约 212 KB / 174 KB。
- 单实例测试：第二个实例返回“已有 TV Guard 实例正在运行，拒绝重复启动”。
- 控制失败重试：命令适配器故意 `exit 1`，事件时间间隔 10 秒。

## 4. 已验证与未验证边界

已验证：

- Windows USB 摄像头采集（MSMF）。
- YOLOv8n ONNX 实际推理（非仅加载）。
- 近区多边形与脚点判定。
- 语音提醒、暂停、遮挡、恢复、冷却与撤防恢复。
- Web 控制台静态页、状态、事件、MJPEG 接口。
- 登录隐藏启动与清理。
- 单实例互斥、电视控制失败 10 秒重试。

未在本机验证（需现场联调）：

- Android TV 盒子真机 ADB：本机没有连接 Android TV 设备。ADB 适配器代码路径、媒体键、Home/亮度/图片遮挡与前台应用恢复逻辑已实现，建议现场用 `adb connect` + `adb shell input keyevent 127` 验证 ROM 的暂停键；部分盒子需将 `pause_keycode` 改为 `85`。
- Roku、Home Assistant/HTTP Webhook、HDMI-CEC 命令模板：代码路径已实现，需按实际设备地址配置后验证。
- RTSP 摄像头：需要用户提供 RTSP URL，并确认 `ffmpeg` 在 PATH 中。
- macOS/Linux 原生 USB、SAPI 替代 TTS 本版本不提供；Windows 服务已实现但未做独立实机验收（本次仅验证登录隐藏启动与单实例）；macOS/Linux CI 仅验证 RTSP/Mock 编译与运行。
- 摄像头拔线重连退避、ONNX 会话故障重建：代码已实现指数退避/重建路径，但本次未做硬件拔线与故障注入测试。

## 5. 已知限制

- 单张 RGB 画面无法可靠判断年龄。默认 `target_mode = "any_person"` 最稳妥；`child_height` / `child_ratio` 只是启发式，坐姿、蹲姿、遮挡和镜头角度会造成误判。
- 近区依赖摄像头固定。摄像头移动或电视位置变化后必须重新标定。
- 单个摄像头存在遮挡盲区；强逆光、夜间低照度会降低检测率。
- Windows 服务运行在 Session 0，部分 USB 摄像头无法访问；家用 USB 摄像头请使用 `install-startup`。
- 可执行文件未做代码签名，首次运行可能触发 SmartScreen 提示。
- `privacy.save_snapshots` 与 `logging.retain_days` 为预留字段，当前版本未读取执行。

## 6. 隐私

默认不录像、不保存截图、不保存人脸特征、不上传云端。控制台默认只监听 `127.0.0.1:47831`，非回环地址必须配置 `web.auth_token`。详见 `docs/DESIGN.md` 第 12 节。
