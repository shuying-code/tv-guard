param(
    [string]$Out = (Join-Path $PSScriptRoot "..\assets\block-screen.png")
)

$ErrorActionPreference = "Stop"
$Out = [System.IO.Path]::GetFullPath($Out)
$parent = Split-Path -Parent $Out
if (-not (Test-Path -LiteralPath $parent)) {
    New-Item -ItemType Directory -Path $parent -Force | Out-Null
}

Add-Type -AssemblyName System.Drawing

$width = 1920
$height = 1080
$bitmap = New-Object System.Drawing.Bitmap($width, $height)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit

try {
    $rect = New-Object System.Drawing.Rectangle(0, 0, $width, $height)
    $background = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $rect,
        [System.Drawing.Color]::FromArgb(255, 8, 20, 30),
        [System.Drawing.Color]::FromArgb(255, 26, 58, 72),
        90.0
    )
    $graphics.FillRectangle($background, $rect)
    $background.Dispose()

    $sunBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(210, 255, 214, 145))
    $graphics.FillEllipse($sunBrush, 1420, 150, 190, 190)
    $sunBrush.Dispose()

    $farMountain = New-Object System.Drawing.Drawing2D.GraphicsPath
    $farMountain.AddPolygon(@(
        (New-Object System.Drawing.Point(0, 760)),
        (New-Object System.Drawing.Point(300, 470)),
        (New-Object System.Drawing.Point(560, 700)),
        (New-Object System.Drawing.Point(820, 420)),
        (New-Object System.Drawing.Point(1120, 720)),
        (New-Object System.Drawing.Point(1450, 480)),
        (New-Object System.Drawing.Point(1920, 760)),
        (New-Object System.Drawing.Point(1920, 1080)),
        (New-Object System.Drawing.Point(0, 1080))
    ))
    $farBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 18, 44, 57))
    $graphics.FillPath($farBrush, $farMountain)
    $farBrush.Dispose()
    $farMountain.Dispose()

    $nearMountain = New-Object System.Drawing.Drawing2D.GraphicsPath
    $nearMountain.AddPolygon(@(
        (New-Object System.Drawing.Point(0, 890)),
        (New-Object System.Drawing.Point(380, 650)),
        (New-Object System.Drawing.Point(700, 860)),
        (New-Object System.Drawing.Point(1080, 610)),
        (New-Object System.Drawing.Point(1450, 850)),
        (New-Object System.Drawing.Point(1730, 700)),
        (New-Object System.Drawing.Point(1920, 840)),
        (New-Object System.Drawing.Point(1920, 1080)),
        (New-Object System.Drawing.Point(0, 1080))
    ))
    $nearBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 10, 28, 38))
    $graphics.FillPath($nearBrush, $nearMountain)
    $nearBrush.Dispose()
    $nearMountain.Dispose()

    $titleFont = New-Object System.Drawing.Font(
        "Microsoft YaHei",
        88,
        [System.Drawing.FontStyle]::Bold,
        [System.Drawing.GraphicsUnit]::Pixel
    )
    $subtitleFont = New-Object System.Drawing.Font(
        "Microsoft YaHei",
        46,
        [System.Drawing.FontStyle]::Regular,
        [System.Drawing.GraphicsUnit]::Pixel
    )
    $footerFont = New-Object System.Drawing.Font(
        "Microsoft YaHei",
        26,
        [System.Drawing.FontStyle]::Regular,
        [System.Drawing.GraphicsUnit]::Pixel
    )
    $titleBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 245, 250, 252))
    $subtitleBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(230, 196, 220, 228))
    $footerBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(160, 160, 190, 200))
    $center = New-Object System.Drawing.StringFormat
    $center.Alignment = [System.Drawing.StringAlignment]::Center
    $center.LineAlignment = [System.Drawing.StringAlignment]::Center

    $titleRect = New-Object System.Drawing.RectangleF(0, 250, $width, 160)
    $subtitleRect = New-Object System.Drawing.RectangleF(0, 420, $width, 100)
    $footerRect = New-Object System.Drawing.RectangleF(0, 980, $width, 60)
    $graphics.DrawString("看远一点，休息一下", $titleFont, $titleBrush, $titleRect, $center)
    $graphics.DrawString("请后退到安全距离", $subtitleFont, $subtitleBrush, $subtitleRect, $center)
    $graphics.DrawString("电视护眼守卫 · TV GUARD", $footerFont, $footerBrush, $footerRect, $center)

    $titleFont.Dispose()
    $subtitleFont.Dispose()
    $footerFont.Dispose()
    $titleBrush.Dispose()
    $subtitleBrush.Dispose()
    $footerBrush.Dispose()
    $center.Dispose()

    $bitmap.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
    Write-Host "已生成遮挡图: $Out"
}
finally {
    $graphics.Dispose()
    $bitmap.Dispose()
}
