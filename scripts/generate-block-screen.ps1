param(
    [string]$Out = (Join-Path $PSScriptRoot "..\assets\block-screen.png") # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$Out = [System.IO.Path]::GetFullPath($Out) # 变量赋值 $Out
$parent = Split-Path -Parent $Out # 变量赋值 $parent
if (-not (Test-Path -LiteralPath $parent)) { # 条件判断
    New-Item -ItemType Directory -Path $parent -Force | Out-Null # 创建文件或目录
} # 结束代码块

Add-Type -AssemblyName System.Drawing # 执行脚本语句

$width = 1920 # 变量赋值 $width
$height = 1080 # 变量赋值 $height
$bitmap = New-Object System.Drawing.Bitmap($width, $height) # 变量赋值 $bitmap
$graphics = [System.Drawing.Graphics]::FromImage($bitmap) # 变量赋值 $graphics
$graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias # 变量赋值 $graphics.SmoothingMode
$graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit # 变量赋值 $graphics.TextRenderingH

try { # 异常捕获块
    $rect = New-Object System.Drawing.Rectangle(0, 0, $width, $height) # 变量赋值 $rect
    $background = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $rect,
        [System.Drawing.Color]::FromArgb(255, 8, 20, 30),
        [System.Drawing.Color]::FromArgb(255, 26, 58, 72),
        90.0 # 执行脚本语句
    ) # 结束代码块
    $graphics.FillRectangle($background, $rect) # 执行脚本语句
    $background.Dispose() # 执行脚本语句

    $sunBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(210, 255, 214, 145)) # 变量赋值 $sunBrush
    $graphics.FillEllipse($sunBrush, 1420, 150, 190, 190) # 执行脚本语句
    $sunBrush.Dispose() # 执行脚本语句

    $farMountain = New-Object System.Drawing.Drawing2D.GraphicsPath # 变量赋值 $farMountain
    $farMountain.AddPolygon(@(
        (New-Object System.Drawing.Point(0, 760)),
        (New-Object System.Drawing.Point(300, 470)),
        (New-Object System.Drawing.Point(560, 700)),
        (New-Object System.Drawing.Point(820, 420)),
        (New-Object System.Drawing.Point(1120, 720)),
        (New-Object System.Drawing.Point(1450, 480)),
        (New-Object System.Drawing.Point(1920, 760)),
        (New-Object System.Drawing.Point(1920, 1080)),
        (New-Object System.Drawing.Point(0, 1080)) # 执行脚本语句
    )) # 执行脚本语句
    $farBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 18, 44, 57)) # 变量赋值 $farBrush
    $graphics.FillPath($farBrush, $farMountain) # 执行脚本语句
    $farBrush.Dispose() # 执行脚本语句
    $farMountain.Dispose() # 执行脚本语句

    $nearMountain = New-Object System.Drawing.Drawing2D.GraphicsPath # 变量赋值 $nearMountain
    $nearMountain.AddPolygon(@(
        (New-Object System.Drawing.Point(0, 890)),
        (New-Object System.Drawing.Point(380, 650)),
        (New-Object System.Drawing.Point(700, 860)),
        (New-Object System.Drawing.Point(1080, 610)),
        (New-Object System.Drawing.Point(1450, 850)),
        (New-Object System.Drawing.Point(1730, 700)),
        (New-Object System.Drawing.Point(1920, 840)),
        (New-Object System.Drawing.Point(1920, 1080)),
        (New-Object System.Drawing.Point(0, 1080)) # 执行脚本语句
    )) # 执行脚本语句
    $nearBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 10, 28, 38)) # 变量赋值 $nearBrush
    $graphics.FillPath($nearBrush, $nearMountain) # 执行脚本语句
    $nearBrush.Dispose() # 执行脚本语句
    $nearMountain.Dispose() # 执行脚本语句

    $titleFont = New-Object System.Drawing.Font(
        "Microsoft YaHei",
        88,
        [System.Drawing.FontStyle]::Bold,
        [System.Drawing.GraphicsUnit]::Pixel # 类型或参数特性
    ) # 结束代码块
    $subtitleFont = New-Object System.Drawing.Font(
        "Microsoft YaHei",
        46,
        [System.Drawing.FontStyle]::Regular,
        [System.Drawing.GraphicsUnit]::Pixel # 类型或参数特性
    ) # 结束代码块
    $footerFont = New-Object System.Drawing.Font(
        "Microsoft YaHei",
        26,
        [System.Drawing.FontStyle]::Regular,
        [System.Drawing.GraphicsUnit]::Pixel # 类型或参数特性
    ) # 结束代码块
    $titleBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 245, 250, 252)) # 变量赋值 $titleBrush
    $subtitleBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(230, 196, 220, 228)) # 变量赋值 $subtitleBrush
    $footerBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(160, 160, 190, 200)) # 变量赋值 $footerBrush
    $center = New-Object System.Drawing.StringFormat # 变量赋值 $center
    $center.Alignment = [System.Drawing.StringAlignment]::Center # 变量赋值 $center.Alignment
    $center.LineAlignment = [System.Drawing.StringAlignment]::Center # 变量赋值 $center.LineAlignment

    $titleRect = New-Object System.Drawing.RectangleF(0, 250, $width, 160) # 变量赋值 $titleRect
    $subtitleRect = New-Object System.Drawing.RectangleF(0, 420, $width, 100) # 变量赋值 $subtitleRect
    $footerRect = New-Object System.Drawing.RectangleF(0, 980, $width, 60) # 变量赋值 $footerRect
    $graphics.DrawString("看远一点，休息一下", $titleFont, $titleBrush, $titleRect, $center) # 执行脚本语句
    $graphics.DrawString("请后退到安全距离", $subtitleFont, $subtitleBrush, $subtitleRect, $center) # 执行脚本语句
    $graphics.DrawString("电视护眼守卫 · TV GUARD", $footerFont, $footerBrush, $footerRect, $center) # 执行脚本语句

    $titleFont.Dispose() # 执行脚本语句
    $subtitleFont.Dispose() # 执行脚本语句
    $footerFont.Dispose() # 执行脚本语句
    $titleBrush.Dispose() # 执行脚本语句
    $subtitleBrush.Dispose() # 执行脚本语句
    $footerBrush.Dispose() # 执行脚本语句
    $center.Dispose() # 执行脚本语句

    $bitmap.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png) # 执行脚本语句
    Write-Host "已生成遮挡图: $Out" # 输出提示信息
} # 结束代码块
finally { # 最终清理逻辑
    $graphics.Dispose() # 执行脚本语句
    $bitmap.Dispose() # 执行脚本语句
} # 结束代码块
