param(
    [string]$Destination = (Join-Path $PSScriptRoot "..\models\yolov8n.onnx"),
    [string]$Url = "https://hf-mirror.com/salim4n/yolov8n-detect-onnx/resolve/main/yolov8n-onnx-web/yolov8n.onnx",
    [string]$ExpectedSha256 = "162EC5E9D2886FC411E4B81811C731E81A72C8F85571DE1E0AB040833D92D4F2"
)

$ErrorActionPreference = "Stop"
$Destination = [System.IO.Path]::GetFullPath($Destination)
$parent = Split-Path -Parent $Destination
if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }

function Test-Hash {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path)) { return $false }
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash
    return ($hash -ieq $ExpectedSha256)
}

if (Test-Hash -Path $Destination) {
    Write-Host "模型已存在且校验通过: $Destination"
    exit 0
}

Write-Host "下载 YOLOv8n ONNX..."
Write-Host "  $Url"
$temp = "$Destination.download"
if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Force }

try {
    Invoke-WebRequest -Uri $Url -OutFile $temp -UseBasicParsing
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $temp).Hash
    if ($actual -ine $ExpectedSha256) {
        throw "SHA256 校验失败。期望 $ExpectedSha256，实际 $actual"
    }
    Move-Item -LiteralPath $temp -Destination $Destination -Force
    Write-Host "完成: $Destination"
}
catch {
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Force }
    Write-Error $_.Exception.Message
    exit 1
}
