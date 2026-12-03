param(
    [string]$Exe = "",
    [string]$Config = ""
)

$ErrorActionPreference = "Stop"
$Root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
if ($Exe -eq "") {
    $candidates = @(
        (Join-Path $Root "tv-guard.exe"),
        (Join-Path $Root "target\release\tv-guard.exe")
    )
    $Exe = $candidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (-not $Exe) { $Exe = $candidates[0] }
}
if ($Config -eq "") {
    $Config = Join-Path $Root "config.toml"
}
$Exe = [System.IO.Path]::GetFullPath($Exe)
$Config = [System.IO.Path]::GetFullPath($Config)
if (-not (Test-Path -LiteralPath $Exe)) { throw "可执行文件不存在: $Exe" }
if (-not (Test-Path -LiteralPath $Config)) { throw "配置文件不存在: $Config" }

& $Exe install-startup --config $Config
if ($LASTEXITCODE -ne 0) { throw "安装登录启动任务失败" }
Write-Host "完成。可在任务计划程序中查看任务 TvGuard。"
