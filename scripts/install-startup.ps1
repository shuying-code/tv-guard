param(
    [string]$Exe = "",
    [string]$Config = "" # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$Root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot "..")) # 变量赋值 $Root
if ($Exe -eq "") { # 条件判断
    $candidates = @(
        (Join-Path $Root "tv-guard.exe"),
        (Join-Path $Root "target\release\tv-guard.exe") # 执行脚本语句
    ) # 结束代码块
    $Exe = $candidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1 # 变量赋值 $Exe
    if (-not $Exe) { $Exe = $candidates[0] } # 条件判断
} # 结束代码块
if ($Config -eq "") { # 条件判断
    $Config = Join-Path $Root "config.toml" # 变量赋值 $Config
} # 结束代码块
$Exe = [System.IO.Path]::GetFullPath($Exe) # 变量赋值 $Exe
$Config = [System.IO.Path]::GetFullPath($Config) # 变量赋值 $Config
if (-not (Test-Path -LiteralPath $Exe)) { throw "可执行文件不存在: $Exe" } # 条件判断
if (-not (Test-Path -LiteralPath $Config)) { throw "配置文件不存在: $Config" } # 条件判断

& $Exe install-startup --config $Config # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "安装登录启动任务失败" } # 条件判断
Write-Host "完成。可在任务计划程序中查看任务 TvGuard。" # 输出提示信息
