# Renders the 1024px source icon (gradient tile + LacakNet magnifier) to assets/icon-source.png.
# Then: npx tauri icon assets/icon-source.png
# Run with: powershell -STA -ExecutionPolicy Bypass -File scripts/make-icon.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase
$root = Split-Path -Parent (Split-Path -Parent $PSCommandPath)
$out = Join-Path $root 'assets\icon-source.png'
New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null

$size = 1024
$dv = New-Object Windows.Media.DrawingVisual
$dc = $dv.RenderOpen()
$grad = New-Object Windows.Media.LinearGradientBrush(
    [Windows.Media.Color]::FromRgb(0x22, 0xD3, 0xEE), [Windows.Media.Color]::FromRgb(0x8B, 0x5C, 0xF6), 45)
$pad = 40; $r = 220
$dc.DrawRoundedRectangle($grad, $null, (New-Object Windows.Rect($pad, $pad, ($size - 2 * $pad), ($size - 2 * $pad))), $r, $r)

# Magnifier + ping line (assets/brand/lacaknet-mark.svg), drawn as geometry (no font dependency)
function New-Pen($w) { $p = New-Object Windows.Media.Pen([Windows.Media.Brushes]::White, $w); $p.StartLineCap = 'Round'; $p.EndLineCap = 'Round'; $p.LineJoin = 'Round'; $p }
$dc.DrawEllipse($null, (New-Pen 60), (New-Object Windows.Point(450, 450)), 215, 215)
$dc.DrawGeometry($null, (New-Pen 84), [Windows.Media.Geometry]::Parse('M612,612 L790,790'))
$dc.DrawGeometry($null, (New-Pen 44), [Windows.Media.Geometry]::Parse('M290,462 L372,462 L418,362 L482,560 L524,432 L610,432'))
$dc.Close()

$bmp = New-Object Windows.Media.Imaging.RenderTargetBitmap($size, $size, 96, 96, [Windows.Media.PixelFormats]::Pbgra32)
$bmp.Render($dv)
$enc = New-Object Windows.Media.Imaging.PngBitmapEncoder
$enc.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($bmp))
$fs = [IO.File]::Create($out); $enc.Save($fs); $fs.Close()
"Wrote $out"
