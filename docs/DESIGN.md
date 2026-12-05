# TV Guard 电视护眼守卫 — 设计方案

版本：1.0  
日期：2026-12-03  
实现语言：Rust（Windows 优先，摄像头/控制层保持可移植）  
项目目录：仓库根目录

## 1. 目标与边界

### 1.1 目标

在指定摄像头画面中划定“电视近区”。当系统判断有儿童进入该区域时：

1. 播放语音提醒，引导儿童后退到安全距离；
2. 宽限期后仍未离开，则暂停当前电视播放；
3. 可选用遮挡画面/主页/息屏方式阻止继续观看；
4. 儿童离开安全距离并稳定一段时间后，自动恢复播放与屏幕状态；
5. 全程在后台运行，提供本地 Web 控制台查看状态、预览、标定与手动接管。

### 1.2 非目标

- 不做人脸识别、身份识别或年龄识别结论。系统只做“人体检测 + 身高/距离启发式判断”，不存储人脸特征。
- 不追求医用级视力保护效果，不替代家长看护。
- 不采集/上传云端；默认不录制视频、不保存截图。
- 不执行任何物理驱离动作，只做声音提示和电视控制。

### 1.3 平台与能力边界（本版本）

本版本坚持“Windows 原生 USB + RTSP/Mock 可移植”的基线，不为多平台打包临时增加未经验证的硬件后端：

| 平台 | 采集 | 语音 | 后台/服务 | 状态 |
| --- | --- | --- | --- | --- |
| Windows x64 | MSMF USB、FFmpeg RTSP、Mock | SAPI（Windows） | 登录隐藏启动、Windows 服务 | 登录隐藏启动已实机验证；Windows 服务已实现、未独立实机验收 |
| macOS（Apple Silicon arm64） | FFmpeg RTSP、Mock | 无（SAPI 仅 Windows） | 无 Windows 服务 | CI 构建；原生 USB 未支持 |
| Linux x64 | FFmpeg RTSP、Mock | 无（SAPI 仅 Windows） | 无 Windows 服务 | CI 构建；原生 USB 未支持 |
| Docker | RTSP、Mock | 无音频 | 容器编排 | 仅无头场景；无 USB/音频/Windows 服务 |

- **不包含** Linux V4L2、macOS AVFoundation 原生 USB 摄像头后端；如后续要扩展，必须先更新本设计文档、明确实机验证条件并获得确认。
- **不包含** 跨平台 SAPI 替代 TTS；macOS/Linux 请设置 `[voice].enabled = false`，通过外部音响/智能家居完成提醒。
- 非 Windows 平台的单实例保护、登录启动与 Windows 服务能力不在本版本范围内；macOS/Linux 可用 systemd/launchd 等系统工具自行托管。
- macOS/Linux 发布包仅代表“可构建 + RTSP/Mock 可运行”，不得在 README 中宣称已支持原生 USB 或已实机验证。
- macOS 预编译包仅提供 Apple Silicon arm64；Intel x86_64 未提供，因为当前 `ort` / ONNX Runtime 预编译库仅提供 `aarch64-apple-darwin`。

### 1.4 为什么不能只依赖人脸

儿童可能背对、侧对摄像头，低头或坐在沙发前的地板上，仅人脸检测会大量漏检。因此主检测链路必须是**全人体检测**；人脸/人脸尺寸只能作为辅助信号，不进入主判定链。

## 2. 总体架构

```text
┌──────────────────────────────────────────────────────────────────┐
│                        tv-guard.exe (Rust)                        │
│                                                                  │
│  CameraSource ──帧──▶ FrameBus ──▶ PersonDetector(YOLOv8n ONNX)   │
│  (MSMF USB / FFmpeg RTSP)             │                          │
│                                        ▼                         │
│                               SimpleTracker (IoU/轨迹平滑)        │
│                                        │                         │
│                    ZoneEvaluator (多边形 + 脚点 + 距离/身高)       │
│                                        │                         │
│                               PolicyStateMachine                 │
│                    ┌───────────────────┼───────────────────┐     │
│                    ▼                   ▼                   ▼     │
│              VoiceWorker        TvController         EventStore  │
│              (SAPI/TTS)      (ADB/HTTP/Command)      (JSONL/内存) │
│                    │                   │                   │     │
│                    └───────────────────┴───────────────────┘     │
│                                        │                         │
│                       Web Console (Axum, 127.0.0.1:47831)          │
│                       /api/status /api/stream /api/config         │
└──────────────────────────────────────────────────────────────────┘
```

核心设计原则：

- **最新帧优先**：帧通道容量为 1，检测慢时丢弃旧帧，避免延迟累积。
- **检测与控制解耦**：检测线程只发布事件；电视控制、语音在独立 worker 中执行，失败不阻塞检测。
- **控制幂等**：`pause` / `block` / `resume` 记录状态，重复调用不会反复切换。
- **故障可恢复**：所有强制动作前写 `runtime-state.json`；程序重启或崩溃恢复时优先恢复电视状态。
- **本地优先**：无云依赖、无远端账号、默认仅监听回环地址。

## 3. 摄像头采集

### 3.1 USB 摄像头（Windows 默认）

- 后端：Windows Media Foundation（MSMF），通过 `nokhwa` 的 `input-msmf`。
- 配置：设备序号 `index`、分辨率 `width/height`、帧率 `fps`。
- 推荐 `640x480@30` 或 `1280x720@15`；检测分辨率固定 640×640 输入，采集帧可自适应缩放。
- 打开失败/掉线：指数退避重连（1s → 2s → 4s，最大 30s），状态写入控制台。
- 设备枚举命令：`tv-guard.exe probe-camera`。

### 3.2 RTSP / 网络摄像头（可选）

- 后端：外部 `ffmpeg` 子进程：

```text
ffmpeg -rtsp_transport tcp -i <url> -an -vf scale=640:-2 -f rawvideo -pix_fmt rgb24 pipe:1
```

- 读取固定尺寸 `rgb24` 原始帧；支持 `rtsp://`、`http://` 的 MJPEG/RTSP 流。
- `ffmpeg_path` 可配置；未安装时仅 RTSP 后端不可用，USB 后端不受影响。
- 断流时杀掉子进程并重连；日志限流，避免刷屏。

### 3.3 Mock 摄像头（测试/演示）

- 无需硬件的合成画面：生成带“小人身高矩形”的测试帧，用于状态机、Web、电视控制联调。
- 与真实摄像头共用同一 `CameraSource` trait，保证测试覆盖实际链路。

## 4. 人体检测与儿童/距离判定

### 4.1 检测模型

- 模型：YOLOv8n ONNX（COCO，80 类，class 0 = person）。
- 输入：`1×3×640×640`，RGB，letterbox 补边，像素归一化到 `[0,1]`。
- 输出：`1×84×8400`。前 4 行为 `cx,cy,w,h`（640 坐标），后 80 行为类别分数。
- 后处理：
  - 仅取 `person` 类，置信度阈值默认 `0.35`；
  - 类别分数不做 sigmoid（YOLOv8 导出已含概率），框坐标是输入尺度；
  - NMS IoU 阈值默认 `0.45`；
  - 过滤面积过小或宽高比异常的框（默认最小面积 0.2% 画面、宽高比 0.15–1.2）。
- 推理后端：ONNX Runtime（`ort`）；Windows 默认 `execution_provider = "auto"`，启动时按实际检测间隔实测选择 DirectML GPU 或 CPU，DirectML 不可用或明显过慢时自动回退 CPU；可配置线程数。模型缺失时进入 `degraded` 状态，不崩溃。
- 模型文件：`models/yolov8n.onnx`（约 12.8 MB，Ultralytics AGPL-3.0，详见 `models/MODEL_LICENSE.md`）。

### 4.2 儿童判定策略（必须明确局限）

单张 RGB 画面无法可靠判断年龄。系统提供三种模式：

| 模式 | 逻辑 | 适用 |
| --- | --- | --- |
| `any_person`（默认、最稳） | 任何人的脚点进入近区即触发 | 只要保证“小孩靠近就提醒”，不介意偶尔提醒成人 |
| `child_height` | 用地面单应性 + 相机高度/焦距估计身高，身高 ≤ `child_max_height_cm` 才触发 | 相机固定、完成地面标定，可区分成人与儿童 |
| `child_ratio` | 在近区标定成人参考框高度，按 `bbox_height × 距离` 归一化后与儿童阈值比较 | 快速部署、无相机内参，精度低于 `child_height` |

`child_height` 估算方法：

1. 用四对地面点标定单应性矩阵 `H`，把画面脚点 `(u,v)` 映射到电视坐标系地面点 `(X,Y)`；
2. 得到该脚点到电视面（`Y=0`）的距离 `D`；
3. 已知相机高度 `h_cam`、垂直视场角 `vfov`、画面高度 `H_img`，焦距像素 `f = (H_img/2)/tan(vfov/2)`；
4. 近似身高 `person_h ≈ bbox_height_px × D / f`（相机光轴水平时成立；有俯仰角时用标定参数修正）；
5. 输出身高估计和置信区间；只有连续多帧稳定低于阈值才判定为儿童。

重要局限：

- 坐姿、蹲姿、趴地会低估身高；系统对“坐在地板上”的儿童应以 `any_person` 模式兜底。
- 成人弯腰、搬东西可能被误判为儿童；可通过控制台临时“家长模式”解除。
- 标定误差、镜头畸变、逆光会影响身高估计；默认提供保守阈值和可调参数。
- 本系统不输出“这是儿童”的身份结论，只输出“满足儿童身高阈值的人体目标”。

### 4.3 距离判定

- 近区以**多边形 ROI**（归一化坐标 `0..1`）表示，由 Web 控制台在画面上点选。
- 判定点：人体框底部中心（脚点/地面接触点），比框中心更接近真实站位。
- 进入条件：
  - 脚点在多边形内；或
  - 人体框与近区交集面积 / 人体框面积 ≥ `zone_overlap_threshold`（默认 0.35，适配只露出上半身的情况）。
- 稳定条件：同一轨迹连续 `trigger_frames`（默认 8 帧）或 `trigger_ms`（默认 1000 ms）满足。
- 离开条件：连续 `clear_ms`（默认 3000 ms）不满足。

### 4.4 跟踪

- 简化 IoU + 中心点距离跟踪，维护 `track_id`、最近 bbox、命中次数、丢失帧数。
- 轨迹用于：
  - 避免单帧误检触发；
  - 语音提醒去重（同一儿童不重复轰炸）；
  - 统计“离开后多久恢复”。
- 不做跨摄像头 ReID，不保存生物特征。

## 5. 近区标定

### 5.1 快速标定（默认）

1. 打开 `http://127.0.0.1:47831`；
2. 在实时画面上依次点击 4–8 个点，围出电视前“危险区”（建议从电视柜前沿向外 1.2–1.5 m）；
3. 点击“保存近区”，写入 `config.toml`（`[zone].polygon`）；
4. 站到边界外/内测试，控制台显示 `in_zone` 状态。

### 5.2 身高标定（child_height 模式）

1. 在地面量出一个矩形：靠近电视边 `y=0`、外侧边 `y=distance_m`、左右宽 `width_m`；
2. 在画面上依次点击该矩形的四个角（顺序：近左、近右、远右、远左）；
3. 填写相机高度、垂直视场角（可用手机摄像头参数或试算）；
4. 让一名成年人在近区边界站立，记录参考框高度；系统自动给出建议阈值；
5. 保存后控制台显示每个目标的估计身高与距离。

### 5.3 默认配置

未标定时使用保守默认：画面下方 45% 区域、水平居中 70% 宽度的梯形近似近区（下边界延伸到画面底边）；Web 控制台会提示“未标定，建议先画近区”。

## 6. 电视/机顶盒控制适配

统一接口：

```rust
trait TvController {
    async fn pause(&self) -> Result<()>;
    async fn block(&self) -> Result<()>;   // 暂停 + 遮挡画面/主页/息屏
    async fn resume(&self) -> Result<()>;  // 恢复播放与屏幕
    async fn health(&self) -> AdapterHealth;
}
```

支持多适配器组合（`[[tv.targets]]`）：同一事件广播到所有目标，单个失败不影响其他目标。

### 6.1 Android TV / 电视盒子（ADB）

前提：盒子开启开发者选项与 USB/网络调试，`adb connect <ip>:5555` 成功。

配置：

```toml
[[tv.targets]]
type = "android_adb"
name = "客厅盒子"
serial = "192.168.1.23:5555"   # 可选，留空则用唯一设备
adb_path = "adb"
pause_keycode = 127            # KEYCODE_MEDIA_PAUSE
play_keycode = 126             # KEYCODE_MEDIA_PLAY
block_mode = "home"            # home | brightness | image | none
blocker_image = "assets/block-screen.png"  # image 模式使用的遮罩图
restore_app = true             # 退出时尝试重新拉起暂停前的应用
```

动作映射：

- `pause`：`adb shell input keyevent 127`；若设备不支持，可改为 85（播放/暂停切换）。
- `block`：
  - `home`：先记录前台包名（`dumpsys window`），发 `KEYCODE_HOME`，可选把屏幕亮度设为 0；
  - `brightness`：记录当前亮度，`settings put system screen_brightness 0`；
  - `image`：把 `assets/block-screen.png` 推送到 `/sdcard/Download/tv-guard-block.png`，通过 `file://` URI 调起系统图片查看器；依赖 ROM 对 `file://` URI 的访问支持，启动失败或图片缺失时自动回退 Home；
  - `none`：只暂停。
- `resume`：恢复亮度 → 用 `monkey -p <package> 1` 重新拉起原应用（如果 `restore_app=true`）→ 发播放键。
- 适配范围：小米盒子、天猫魔盒、当贝、NVIDIA Shield、Google TV、大部分 Android TV。

注意：

- ADB over Wi-Fi 在盒子重启后可能失效，需要重新 `adb connect`；控制台会显示适配器 health。
- 部分厂商 ROM 限制 `input keyevent`，可在配置中改用 `cmd media_session dispatch pause/play` 的命令模板。

### 6.2 Roku（ECP）

- `pause`：`POST /keypress/Play`（Roku 只支持播放/暂停切换，系统用状态锁避免重复切换）；
- `block`：`POST /keypress/Home`；
- `resume`：`POST /launch/<app-id>`（配置 `app_id`）或 `POST /keypress/Play`。

### 6.3 通用 HTTP Webhook

适用 Home Assistant、Node-RED、ESP32 IR 发射器、智能家居网关：

```toml
[[tv.targets]]
type = "http"
name = "Home Assistant"
pause_url = "http://homeassistant.local:8123/api/webhook/tv_guard_pause"
block_url = "http://homeassistant.local:8123/api/webhook/tv_guard_block"
resume_url = "http://homeassistant.local:8123/api/webhook/tv_guard_resume"
timeout_ms = 3000
```

POST JSON：`{"action":"pause","reason":"child_near","ts":"..."}`。

### 6.4 通用命令模板

适用 HDMI-CEC（`cec-client`）、红外发射器 CLI、厂商开放协议、自定义脚本：

```toml
[[tv.targets]]
type = "command"
name = "HDMI-CEC"
pause_cmd = 'echo "tx 10 44 46" | cec-client -s -d 1'
block_cmd = 'echo "tx 10 44 46" | cec-client -s -d 1'
resume_cmd = 'echo "tx 10 44 44" | cec-client -s -d 1'
timeout_ms = 4000
```

### 6.5 “用画面挡住电视”的落地方式

- Android TV：`block_mode=home` 回到主页；`block_mode=image` 推送 `assets/block-screen.png` 并用系统图片查看器全屏显示（依赖 ROM 对 `file://` URI 的支持，失败回退 Home）；也可由 HTTP/command 适配器调用已安装的遮罩 APK 或智能家居场景。
- 电视/盒子支持 HDMI-CEC：切到指定 HDMI 输入或发送 Home/Stop。
- 智能电视（Samsung/LG/Sony）：通过厂商 WebSocket/REST 封装为 `command` 或 `http` 适配器，后续可加原生适配。
- 项目附带一张 `assets/block-screen.png`：`image` 模式默认使用它；其他遮挡模式不依赖。

## 7. 语音驱离

- 默认引擎：Windows SAPI（`System.Speech`，中文语音 `Microsoft Huihui`）。
- 启动时预生成 WAV 缓存到 `%LOCALAPPDATA%\tv-guard\voice\`，避免每次实时合成延迟。
- 播放：独立语音线程生成 WAV，Windows 使用 `PlaySoundW` 异步播放；不阻塞检测。
- 文案可配置、随机轮换，避免孩子“听麻木”：

```toml
[voice]
enabled = true
engine = "sapi"
voice_name = "Microsoft Huihui"
rate = 0
volume = 0.9
messages = [
  "小朋友，离电视远一点，保护眼睛哦。",
  "请后退，坐到沙发上看电视。",
  "太近啦，往后退三步再看。"
]
```

- 播放策略：首次进入 Warning 播一次；Enforcing 阶段每 `repeat_warn_ms` 重播；离开后停止。
- 非 Windows：本版本没有可用的 TTS 引擎；请设置 `[voice].enabled = false`，使用外部音响/智能家居联动。`engine` 当前仅支持 `sapi`，其他值会在运行时明确报错。

## 8. 状态机与冷却

```text
Disarmed ──arm──▶ Monitoring
Monitoring ──child_stable──▶ Warning
Warning ──child_left──▶ Cooldown
Warning ──grace_expired──▶ Enforcing
Enforcing ──child_left_stable──▶ Cooldown
Cooldown ──cooldown_expired──▶ Monitoring
任意状态 ──manual_disarm──▶ Disarmed
任意状态 ──fault──▶ Degraded（仍可恢复）
```

参数默认值：

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| `trigger_ms` | 1000 | 连续在近区多久触发 |
| `grace_ms` | 8000 | 语音提醒后留给孩子的后退时间 |
| `repeat_warn_ms` | 15000 | 强制阶段重复语音间隔 |
| `clear_ms` | 3000 | 离开近区多久算安全 |
| `cooldown_ms` | 10000 | 恢复后冷却，避免抖动反复暂停 |
| `manual_hold_ms` | 1800000 | 家长手动解除后的保持时间 |

防抖：

- 单帧检测不触发；
- 轨迹丢失超过 `track_timeout_ms` 才认为离开；
- 暂停/恢复动作串行化，连续状态变化合并；
- 电视控制失败时最多每 10 秒重试一次，语音仍持续但降频。

## 9. 后台运行

### 9.1 运行方式

1. **推荐：登录时隐藏启动**（USB 摄像头需要用户会话）
   - `tv-guard.exe install-startup --config <path>` 优先创建 Windows 计划任务 `TvGuard`（`ONLOGON` 触发，经 `wscript` 隐藏窗口）；无权限时自动回退到当前用户“启动”文件夹；
   - `tv-guard.exe uninstall-startup` 同时清理计划任务和启动文件夹脚本；
   - 适合家用 PC + USB 摄像头。
2. **Windows 服务**（适合 RTSP 网络摄像头/专用主机）
   - `tv-guard.exe install-service --config <path>` 注册服务 `TvGuard`；
   - `tv-guard.exe service` 由 SCM 启动；
   - 注意：Windows 服务运行在 Session 0，部分 USB 摄像头无法访问；USB 摄像头请用方案 1。
3. **手动前台调试**：`tv-guard.exe run -c config.toml`。

### 9.2 生命周期

- 单实例互斥锁（`Global\tv-guard`），避免双开重复控制电视。
- 收到 Ctrl+C / 服务停止 / 窗口关闭：停止采集 → 恢复电视 → 停止 worker → 退出。
- 启动时读取 `runtime-state.json`；若上次异常退出时电视处于 `blocked/paused`，自动执行 `resume` 并记录恢复事件。
- 崩溃保护：每次 `pause/block` 先落盘 `runtime-state.json`，再执行命令。

## 10. 配置模型

完整示例见 `config.example.toml`。核心段落：

- `[app]`：实例名、启动即 armed、日志级别、数据目录；
- `[camera]`：`backend = "msmf" | "rtsp" | "mock"`、设备参数、重连策略；
- `[detection]`：模型路径、阈值、推理线程、检测间隔；
- `[zone]`：归一化多边形、脚点判定、重叠阈值；
- `[policy]`：状态机时间参数、`target_mode`、儿童身高阈值；
- `[voice]`：TTS/语音参数；
- `[tv]`：多目标适配器数组；
- `[web]`：监听地址/端口/token；
- `[logging]`：日志文件、级别；`retain_days` 为预留字段，当前版本未读取执行；
- `[privacy]`：`save_snapshots` 为预留字段，当前版本未实现截图保存（默认 false）。

配置由 `serde` 严格校验；未知字段报错并给出行号。Web 控制台支持“校验/重载”，不合法配置不生效。

## 11. Web 控制台

默认地址：`http://127.0.0.1:47831`（仅本机）。

页面：

- 状态卡：`armed / state / camera / detector / tv adapter health / fps / inference_ms`；
- 实时预览：MJPEG，叠加近区多边形、检测框、轨迹 ID、身高/距离；
- 控制：启动/暂停监控、测试语音、测试暂停/遮挡/恢复、保存近区、切换家长模式；
- 事件：最近 100 条状态变化，含时间、原因、动作、耗时、错误；
- 配置：查看脱敏配置、编辑近区/阈值、重载；不显示 token。

接口：

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/api/status` | 状态 JSON |
| GET | `/api/stream.mjpg` | 叠加后的 MJPEG |
| GET | `/api/config` | 读取脱敏后的运行配置 |
| POST | `/api/arm` `/api/disarm` | 布防/撤防 |
| POST | `/api/test/voice` `/api/test/pause` `/api/test/resume` | 自检 |
| GET | `/api/events` | 最近事件 |
| POST | `/api/zone` | 保存多边形 |

安全：

- 默认 `bind = "127.0.0.1"`；如改为 `0.0.0.0`，必须配置 `auth_token`，否则拒绝启动；
- 所有控制接口使用 `Authorization: Bearer <token>` 或本地回环免鉴权；
- 不做 CORS 通配；仅返回同源页面。

## 12. 隐私与合规

- 视频帧仅在内存处理，默认不落盘、不上传；
- 事件日志只记录时间、目标数量、区域状态、动作结果，不记录人脸/画面；
- 不进行人脸识别、不存储人脸 embedding、不建立身份档案；
- 预览接口默认仅回环；LAN 访问必须 token；
- 家长应告知孩子系统在工作，避免在浴室/卧室等隐私区域安装；
- 摄像头画面中的其他人（访客）同样按“人体框”处理，不做身份区分；
- 卸载时删除 `%LOCALAPPDATA%\tv-guard` 下的缓存/日志需用户确认。

## 13. 故障恢复

| 故障 | 行为 |
| --- | --- |
| 摄像头掉线 | 指数退避重连；状态 `camera=reconnecting`；不改变电视状态 |
| 模型加载失败 | 进入 `degraded`；Web 显示原因与修复命令；不控制电视 |
| ONNX 推理异常 | 连续 5 次失败后重建 session；仍失败则降级并告警 |
| ADB 离线 | 记录失败；语音继续；每 10s 重试；控制台显示 adapter 红点 |
| 程序崩溃/被杀 | `runtime-state.json` 存在时，下次启动自动恢复电视；建议配合计划任务“失败后重启” |
| 断电 | 电视/盒子通常自行恢复；启动时依据状态文件尝试 resume |
| 配置错误 | 启动失败并写日志；Web 不可用；可在本地修正后重启 |
| 端口占用 | 启动失败并提示；可用配置更换端口 |

## 14. 性能与资源

- 采集：按 `camera.fps` 采集；RTSP 由 ffmpeg 先降帧到目标 FPS，MSMF 请求 MJPEG 以避免高开销原始格式。
- 调度：单槽“最新帧”缓存；检测忙时覆盖旧帧，始终处理最新画面，`detection.interval_ms` 控制最大推理频率（默认 10 FPS）。
- 检测：YOLOv8n 640×640；Windows 默认优先 DirectML GPU，启动时按检测间隔实测 DML/CPU 延迟，失败或明显过慢自动回退 CPU；CPU 路径关闭 ONNX 线程自旋以降低空闲占用。
- 预处理：复用输入缓冲，直接完成 letterbox、缩放与归一化，避免每帧整帧复制和中间图像分配。
- 预览：独立预览线程按 80ms 上限编码 JPEG；仅当存在 MJPEG 客户端时执行叠加与编码，且最大宽度限制为 640。
- 内存：模型约 13 MB + ONNX Runtime 约 100–200 MB；帧缓存 < 50 MB。
- 启动时间：< 3 秒（模型预热后）。
- 空闲 CPU：无预览客户端时不做 JPEG 编码；检测时优先使用 GPU，CPU 仅保留摄像头解码、推理调度与轻量后处理。

## 15. 验收标准

1. `cargo test` 全绿；`cargo build --release` 成功。
2. `tv-guard.exe probe-camera` 能列出 USB 摄像头并抓取一帧。
3. `tv-guard.exe run` 能打开摄像头、加载模型、Web 控制台可访问。
4. Mock 模式模拟“儿童进入近区 → 语音 → 8s 后暂停 → 离开 → 恢复”全链路通过。
5. Android ADB 适配器在本机无设备时返回明确错误，不崩溃；有设备时 `test pause/resume` 成功。
6. 崩溃恢复：模拟暂停后杀进程，重启能执行 resume。
7. 日志不含 token、不含画面；默认不写截图。
8. 方案文档、README、配置样例、安装脚本齐全。

## 16. 目录结构

```text
tv-guard/
  Cargo.toml
  config.example.toml
  config.docker.toml
  README.md
  docs/DESIGN.md
  docs/DEPLOYMENT.md
  docs/API.md
  docs/PLATFORMS.md
  docs/VERIFICATION.md
  docs/FEEDBACK.md
  models/yolov8n.onnx
  models/MODEL_LICENSE.md
  assets/block-screen.png
  assets/screenshot-dashboard.png
  scripts/download-model.ps1
  scripts/install-startup.ps1
  scripts/generate-voice.ps1
  Dockerfile
  CHANGELOG.md
  CONTRIBUTING.md
  SECURITY.md
  src/
    main.rs
    config.rs
    app.rs
    camera.rs
    detector.rs
    geometry.rs
    tracker.rs
    policy.rs
    tv.rs
    audio.rs
    web.rs
    service.rs
    single_instance.rs
    state.rs
    event.rs
    overlay.rs
```

## 17. 分阶段实施

- **P0（本次交付）**：单摄像头 USB、YOLOv8n、近区标定、状态机、语音、ADB/HTTP/command 适配、Web 控制台、后台启动、单实例互斥、控制失败重试、测试。
- **P1**：RTSP 完善、家长模式、更多电视品牌原生协议、遮罩 APK。
- **P2**：多摄像头、MQTT/Home Assistant 自动发现、移动端通知。

