# TV Guard 部署与调试手册

## 1. 摄像头摆放

- 摄像头建议放在电视正上方或正下方，镜头高度 1.0–1.3 m；
- 画面要能看到电视前的完整地面区域；
- 避免逆光（窗户在儿童背后）和强红外反射；
- USB 摄像头建议 640×480@15–30；720p 也可，检测输入固定 640。

距离参考（仅供家庭设置）：

- 50–55 英寸电视：近区边界约 1.5–2.0 m；
- 65 英寸电视：近区边界约 2.0–2.5 m；
- 近区多边形应从电视柜前沿开始，覆盖到安全距离边界。

## 2. 配置摄像头

### USB

```toml
[camera]
backend = "msmf"
index = 0
width = 640
height = 480
fps = 15
```

用 `tv-guard.exe probe-camera` 找到摄像头序号。

### RTSP（代码路径已实现，未接真实流）

```toml
[camera]
backend = "rtsp"
rtsp_url = "rtsp://user:password@192.168.1.50:554/stream1"
width = 640
height = 480
fps = 15
ffmpeg_path = "ffmpeg"
```

需要安装 ffmpeg 并加入 PATH，或把 `ffmpeg_path` 指向 `ffmpeg.exe` 的绝对路径。

## 3. Android TV / 电视盒子

### 开启 ADB

1. 盒子设置 → 关于 → 连续点“版本号”开启开发者选项；
2. 开发者选项 → 开启 USB 调试/网络调试；
3. 电脑执行：

```powershell
adb connect 192.168.1.23:5555
adb devices
```

应看到 `192.168.1.23:5555 device`。

### 配置

```toml
[[tv.targets]]
type = "android_adb"
name = "客厅盒子"
serial = "192.168.1.23:5555"
adb_path = "adb"
pause_keycode = 127
play_keycode = 126
block_mode = "home"
restore_app = true
```

### 常见 ROM 调整

| 现象 | 调整 |
| --- | --- |
| 暂停键无反应 | `pause_keycode = 85`（播放/暂停切换） |
| 恢复后没有继续播放 | `play_keycode = 85` 或 126 |
| 回主页后无法恢复原应用 | `restore_app = true`，并确保盒子允许 monkey 启动 |
| 需要真正黑屏 | `block_mode = "brightness"`（保存/恢复亮度） |
| 需要图片遮罩 | `block_mode = "image"`，需要盒子有图片查看器；依赖 ROM 对 `file://` URI 的支持，失败自动回退 Home（未实机验证） |

### 网络 ADB 掉线

盒子重启后 Wi-Fi ADB 可能关闭。可在路由器固定 IP，并把 `adb connect` 加入开机脚本；控制台 adapter 会显示异常。

## 4. 近区标定

### 四点快速标定

1. 打开控制台；
2. 点“编辑近区”；
3. 在画面中沿电视前安全边界依次点击 4–8 个点；
4. 保存。

注意：

- 点选顺序顺时针或逆时针均可，不要交叉；
- 区域底部应到画面底边，否则站在画面最下方的人可能不被判定；
- 可以先让成人站在边界处试，确认脚点落在多边形内/外。

### 身高模式（可选）

`target_mode = "child_height"` 需要 `[calibration]`：

1. 在地面量出矩形：近边距电视 `y=0`，远边 `depth_m`，宽 `width_m`；
2. 在画面上按“近左、近右、远右、远左”顺序点四个角，填到 `floor_quad`；
3. 填相机高度 `camera_height_m` 和垂直视场角 `vertical_fov_deg`；
4. 站一名成人到近区边界，用预览框高度校正 `adult_reference_height_px`。

更稳的部署建议用 `any_person`，避免年龄误判；`child_height` 适合相机固定、照明稳定的场景。

## 5. 后台启动

### 登录隐藏启动（推荐家用）

```powershell
.\tv-guard.exe install-startup --config config.toml
```

优先创建任务计划程序中的 `TvGuard`（触发器“登录时”，通过 `wscript` 隐藏运行）。
若当前账户没有创建计划任务的权限，程序会自动回退到当前用户“启动”文件夹，无需管理员权限。
卸载命令会同时清理计划任务和启动文件夹脚本。

后台实例使用 `Global\tv-guard` 命名互斥锁，重复启动会直接报错退出，避免两台进程同时暂停/恢复电视。

### Windows 服务（网络摄像头/专用主机）

管理员 PowerShell：

```powershell
.\tv-guard.exe install-service --config config.toml
sc start TvGuard
```

注意：Windows 服务安装/运行尚未独立实机验收；服务会话访问 USB 摄像头也可能失败，失败时改用登录启动任务。

## 6. 验收清单

- [ ] `probe-camera --grab` 能保存清晰画面
- [ ] Web 控制台实时画面正常
- [ ] 近区多边形可保存，刷新后仍存在
- [ ] 测试语音能听见中文提示
- [ ] 测试暂停/遮挡/恢复对电视有效
- [ ] 站入近区 1–2 秒进入语音提醒
- [ ] 宽限期后仍在近区 → 暂停+遮挡
- [ ] 离开后约 3 秒恢复播放
- [ ] 关闭程序再打开，电视状态正常
- [ ] 重启电脑后后台任务自动启动

## 7. 故障排查

| 问题 | 检查 |
| --- | --- |
| 摄像头打不开 | 是否被其他程序占用；换 `index`；`probe-camera` 验证 |
| 模型加载失败 | `models/yolov8n.onnx` 是否存在；运行下载脚本 |
| Web 打不开 | 端口 47831 是否被占用；`web.bind/port` |
| 没有检测到人 | 光照是否足够；调低 `confidence` 到 0.25；检查画面角度 |
| 误报太多 | 调高 `confidence`；缩小近区；改用 `child_height` 或 `child_ratio` |
| ADB 无设备 | `adb devices`；重新 `adb connect`；换 USB 线/网络 |
| 语音没声音 | 系统默认音频设备；`scripts/generate-voice.ps1` 测试 SAPI |
| 电视恢复失败 | 看 `runtime-state.json` 与事件日志；手动执行测试恢复 |

## 8. 日志与数据

- 默认数据目录：`%LOCALAPPDATA%\tv-guard`
- 事件：`events.jsonl`
- 语音缓存：`voice\`
- 强制状态：`runtime-state.json`
- 运行日志：项目目录 `logs\tv-guard.log.*`

默认不保存摄像头画面。`[privacy].save_snapshots` 为预留字段，当前版本**尚未实现**截图保存，开启也不会落盘。
