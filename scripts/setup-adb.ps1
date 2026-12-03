param(
    [Parameter(Mandatory = $true)]
    [string]$HostIp,
    [string]$Adb = "adb"
)

$ErrorActionPreference = "Stop"
Write-Host "连接 Android TV 盒子: $HostIp:5555"
& $Adb connect "$HostIp:5555"
Start-Sleep -Seconds 1
& $Adb devices -l
Write-Host "检查媒体键支持："
& $Adb -s "$HostIp:5555" shell input keyevent 127
Write-Host "已发送暂停键。若电视没有反应，请把 config.toml 的 pause_keycode 改为 85 再试。"
