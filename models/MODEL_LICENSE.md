# YOLOv8n 模型说明

- 模型：YOLOv8n（COCO 80 类，class 0 = person）
- 来源：Ultralytics YOLOv8 官方资产，经 hf-mirror 镜像获取
- 文件：`models/yolov8n.onnx`
- 大小：12,823,637 字节
- 输入：`images`，float32，`[1, 3, 640, 640]`
- 输出：`output0`，float32，`[1, 84, 8400]`
- 许可证：AGPL-3.0（模型元数据中声明）

本项目仅将模型用于本地家庭场景的人体检测。若用于商业分发，请遵循
Ultralytics AGPL-3.0 许可证，或替换为 Apache-2.0 的检测模型并实现对应后处理。

下载脚本：`scripts/download-model.ps1`

