param(
    [string]$Destination = (Join-Path $PSScriptRoot "..\models\yolov8n.onnx"),
    [string]$Url = "https://hf-mirror.com/salim4n/yolov8n-detect-onnx/resolve/main/yolov8n-onnx-web/yolov8n.onnx",
    [string]$ExpectedSha256 = "162EC5E9D2886FC411E4B81811C731E81A72C8F85571DE1E0AB040833D92D4F2" # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$Destination = [System.IO.Path]::GetFullPath($Destination) # 变量赋值 $Destination
$parent = Split-Path -Parent $Destination # 变量赋值 $parent
if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null } # 条件判断

function Test-Hash { # 定义函数 Test-Hash
    param([string]$Path) # 声明脚本参数
    if (-not (Test-Path -LiteralPath $Path)) { return $false } # 条件判断
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash # 变量赋值 $hash
    return ($hash -ieq $ExpectedSha256) # 返回结果
} # 结束代码块

if (Test-Hash -Path $Destination) { # 条件判断
    Write-Host "模型已存在且校验通过: $Destination" # 输出提示信息
    exit 0 # 执行脚本语句
} # 结束代码块

Write-Host "下载 YOLOv8n ONNX..." # 输出提示信息
Write-Host "  $Url" # 输出提示信息
$temp = "$Destination.download" # 变量赋值 $temp
if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Force } # 条件判断

try { # 异常捕获块
    Invoke-WebRequest -Uri $Url -OutFile $temp -UseBasicParsing # 发起网络请求
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $temp).Hash # 变量赋值 $actual
    if ($actual -ine $ExpectedSha256) { # 条件判断
        throw "SHA256 校验失败。期望 $ExpectedSha256，实际 $actual" # 抛出异常
    } # 结束代码块
    Move-Item -LiteralPath $temp -Destination $Destination -Force # 执行脚本语句
    Write-Host "完成: $Destination" # 输出提示信息
} # 结束代码块
catch { # 捕获并处理异常
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Force } # 条件判断
    Write-Error $_.Exception.Message # 输出错误信息
    exit 1 # 执行脚本语句
} # 结束代码块
