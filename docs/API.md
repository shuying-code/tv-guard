# TV Guard Web API

默认地址：`http://127.0.0.1:47831`

除 `/` 与 `/api/stream.mjpg` 外，设置 `web.auth_token` 后需要：

```http
Authorization: Bearer <token>
```

`/api/stream.mjpg` 使用 `?token=<token>`。

## GET /api/status

```json
{
  "state": "monitoring",
  "armed": true,
  "camera": "USB/MSMF #0 640x480",
  "camera_ok": true,
  "detector": "YOLOv8n ONNX 640x640 (DirectML)",
  "detector_ok": true,
  "fps": 12.5,
  "inference_ms": 45.0,
  "people": 1,
  "targets_in_zone": 0,
  "tracks": [],
  "tv": [],
  "last_event": "",
  "zone_configured": true,
  "zone_polygon": [[0.14, 0.55], [0.86, 0.55], [0.96, 1.0], [0.04, 1.0]],
  "parent_mode": false,
  "uptime_s": 100
}
```

## GET /api/stream.mjpg

MJPEG 视频流，带近区和检测框叠加。

## GET /api/events?limit=50

返回最近事件 JSON 数组。

## GET /api/config

返回脱敏后的运行配置（`web.auth_token` 会被清空）。

## POST /api/arm

布防。

## POST /api/disarm

撤防；如果当前正在强制，会恢复电视。

## POST /api/parent

```json
{"minutes": 30}
```

进入家长模式，期间不触发；到时自动恢复。

## POST /api/parent/clear

退出家长模式。

## POST /api/zone

```json
{"polygon": [[0.14, 0.55], [0.86, 0.55], [0.96, 1.0], [0.04, 1.0]]}
```

保存近区并写入 `config.toml`。

## POST /api/test/voice

播放测试语音。

## POST /api/test/pause

对全部电视适配器执行暂停。

## POST /api/test/block

对全部电视适配器执行遮挡。

## POST /api/test/resume

对全部电视适配器执行恢复。
