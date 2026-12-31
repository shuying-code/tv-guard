param(
    [Parameter(Mandatory = $true)] # 类型或参数特性
    [string]$HostIp,
    [string]$Adb = "adb" # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
Write-Host "连接 Android TV 盒子: $HostIp:5555" # 输出提示信息
& $Adb connect "$HostIp:5555" # 执行脚本语句
Start-Sleep -Seconds 1 # 执行脚本语句
& $Adb devices -l # 执行脚本语句
Write-Host "检查媒体键支持：" # 输出提示信息
& $Adb -s "$HostIp:5555" shell input keyevent 127 # 执行脚本语句
Write-Host "已发送暂停键。若电视没有反应，请把 config.toml 的 pause_keycode 改为 85 再试。" # 输出提示信息
