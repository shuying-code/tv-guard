# TV Guard 电视护眼守卫

一个本地运行的儿童看电视距离守护系统。摄像头检测进入电视近区的儿童，先语音提醒，宽限期后仍不离开就暂停/遮挡电视，离开后自动恢复播放。

本发布包已包含 release 版 `tv-guard.exe`、`DirectML.dll` 和 YOLOv8n 模型，可直接运行，无需安装 Rust。

## 功能

- USB / RTSP 摄像头采集，Windows USB 摄像头开箱即用
- YOLOv8n ONNX 全人体检测（不依赖人脸，背对/侧对也能检测）
- 多边形近区标定 + 脚点判定，支持身高估算/成人参考比例
- 分级状态机：监控 → 语音提醒 → 暂停/遮挡 → 冷却 → 恢复
- 电视控制适配：Android TV/盒子 ADB、Roku、HTTP Webhook、任意命令模板
- 电视控制失败每 10 秒自动重试，恢复后自动解除
- 中文 SAPI 语音，自动缓存 WAV，播放不阻塞检测
- 本地 Web 控制台：实时画面、近区编辑、状态、事件、测试按钮
- 登录时隐藏启动（计划任务优先，无权限自动回退启动文件夹）、Windows 服务两种后台方式
- 单实例互斥，避免双开重复控制电视
- 崩溃恢复：强制状态落盘，重启自动恢复电视

## 快速开始

### 1. 检查摄像头

```powershell
cd <解压后的 tv-guard 目录>
.\tv-guard.exe probe-camera --grab probe.png
```

会列出 USB 摄像头并抓取 `probe.png`。

### 2. 配置

```powershell
Copy-Item config.example.toml config.toml
notepad config.toml
```

至少修改：

- `[camera]`：摄像头序号或 RTSP 地址；
- `[[tv.targets]]`：电视盒子类型、ADB 地址或 HTTP Webhook；
- `[web]`：默认 `127.0.0.1:47831` 通常不用改。

Android 电视盒子示例：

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

先用 `adb connect 192.168.1.23:5555` 确认能连上盒子，并打开开发者调试。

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

推荐 USB 摄像头使用登录隐藏启动（服务会话可能访问不到 USB 摄像头）：

```powershell
.\tv-guard.exe install-startup --config config.toml
```

删除：

```powershell
.\tv-guard.exe uninstall-startup
```

RTSP 网络摄像头可安装为 Windows 服务（管理员）：

```powershell
.\tv-guard.exe install-service --config config.toml
```

## 构建

以下仅适用于源码构建；普通使用无需执行。

```powershell
cargo build --release
```

产物：

```text
target\release\tv-guard.exe
```

本机开发如需独立构建目录，可设置环境变量 `CARGO_TARGET_DIR`。

模型已经放在 `models/yolov8n.onnx`；如果缺失，运行：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\download-model.ps1
```

## 命令

| 命令 | 说明 |
| --- | --- |
| `tv-guard.exe probe-camera --grab probe.png` | 枚举并抓取摄像头帧 |
| `tv-guard.exe run -c config.toml` | 前台运行 |
| `tv-guard.exe install-startup -c config.toml` | 安装登录隐藏启动（计划任务或启动文件夹） |
| `tv-guard.exe uninstall-startup` | 删除登录启动项（计划任务与启动文件夹） |
| `tv-guard.exe install-service -c config.toml` | 安装 Windows 服务（管理员） |
| `tv-guard.exe uninstall-service` | 卸载 Windows 服务 |

## 目录

```text
tv-guard/
  docs/DESIGN.md          完整设计方案（架构、判定、标定、适配、隐私、恢复）
  docs/DEPLOYMENT.md      部署与调试手册
  docs/API.md             Web API
  config.example.toml     配置样例
  models/yolov8n.onnx     YOLOv8n 模型
  scripts/                模型下载、语音、ADB、启动脚本
  src/                    Rust 源码
```

## 重要限制

- 单张 RGB 画面无法可靠判断年龄。默认 `target_mode = "any_person"` 最稳；`child_height` 需要完成地面标定，坐姿/蹲姿会低估身高。
- Windows 服务运行在 Session 0，部分 USB 摄像头不可访问；家用 USB 摄像头优先用登录启动任务。
- 不同 Android TV ROM 的媒体键不同；127 无效时改 `pause_keycode = 85`。
- 默认不录像、不上传、不存人脸；详见 `docs/DESIGN.md` 的隐私章节。

## 许可证

代码 MIT。`models/yolov8n.onnx` 为 Ultralytics YOLOv8n，AGPL-3.0；商业分发前请确认模型许可证或替换模型。
