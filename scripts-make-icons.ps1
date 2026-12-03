# Иконки LingoTab из картинки-маскота (design\mascot.jpg): скруглённый квадрат, обрезка по лицу.
# Обычная обрезка — как аватар в боковом меню (Figma 417:7447); плотная (только очки
# и подмигивание) — для 16/24 px и для значка в трее.
Add-Type -AssemblyName System.Drawing
$src = Join-Path $PSScriptRoot "design\mascot.jpg"
$out = Join-Path $PSScriptRoot "design\icons-out"
New-Item -ItemType Directory -Force $out | Out-Null
$img = [System.Drawing.Image]::FromFile($src)
$W = $img.Width
$crops = @{
  face  = @{ s = 0.6428248286247253; x = 0.15540097653865814; y = 0.1694866269826889 }
  tight = @{ s = 0.46; x = 0.28; y = 0.30 }
}

function Make([int]$size, [string]$crop, [double]$radiusRatio) {
  $c = $crops[$crop]
  $sq = New-Object System.Drawing.Bitmap $size, $size
  $g = [System.Drawing.Graphics]::FromImage($sq)
  $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'
  $srcRect = New-Object System.Drawing.Rectangle ([int]($c.x * $W)), ([int]($c.y * $W)), ([int]($c.s * $W)), ([int]($c.s * $W))
  $g.DrawImage($img, (New-Object System.Drawing.Rectangle 0, 0, $size, $size), $srcRect, [System.Drawing.GraphicsUnit]::Pixel)
  $g.Dispose()
  # Скруглённые углы со сглаживанием: заливаем скруглённый прямоугольник картинкой.
  $res = New-Object System.Drawing.Bitmap $size, $size, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g2 = [System.Drawing.Graphics]::FromImage($res)
  $g2.SmoothingMode = 'AntiAlias'; $g2.PixelOffsetMode = 'HighQuality'
  $r = [Math]::Max(1.0, $size * $radiusRatio); $d = 2 * $r
  $p = New-Object System.Drawing.Drawing2D.GraphicsPath
  $p.AddArc(0, 0, $d, $d, 180, 90); $p.AddArc($size - $d, 0, $d, $d, 270, 90)
  $p.AddArc($size - $d, $size - $d, $d, $d, 0, 90); $p.AddArc(0, $size - $d, $d, $d, 90, 90); $p.CloseFigure()
  $brush = New-Object System.Drawing.TextureBrush $sq
  $g2.FillPath($brush, $p)
  $g2.Dispose(); $brush.Dispose(); $sq.Dispose()
  return $res
}

# Мастер для `tauri icon` (из него получаются PNG разных размеров и icns).
$m = Make 1024 'face' 0.2; $m.Save("$out\master.png", [System.Drawing.Imaging.ImageFormat]::Png); $m.Dispose()
# Размеры для icon.ico: маленькие — плотная обрезка.
foreach ($s in 256, 128, 64, 48, 32) { $b = Make $s 'face' 0.2; $b.Save("$out\ico-$s.png", [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose() }
foreach ($s in 24, 16) { $b = Make $s 'tight' 0.2; $b.Save("$out\ico-$s.png", [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose() }

# Значок трея: 32×32, плотная обрезка, сырые байты RGBA (их ядро читает без декодера PNG).
$t = Make 32 'tight' 0.19
$t.Save("$out\tray-preview.png", [System.Drawing.Imaging.ImageFormat]::Png)
$bytes = New-Object byte[] (32 * 32 * 4); $i = 0
for ($y = 0; $y -lt 32; $y++) { for ($x = 0; $x -lt 32; $x++) {
  $px = $t.GetPixel($x, $y); $bytes[$i] = $px.R; $bytes[$i + 1] = $px.G; $bytes[$i + 2] = $px.B; $bytes[$i + 3] = $px.A; $i += 4 } }
[IO.File]::WriteAllBytes("$out\tray.rgba", $bytes)
$t.Dispose(); $img.Dispose()
Get-ChildItem $out | ForEach-Object { "$($_.Name) $($_.Length)" }

# Дальше (30.11.2026):
#   1) npx tauri icon design\icons-out\master.png — PNG и icns в src-tauri\icons;
#      удалить созданные им лишние android, ios и 64x64.png;
#   2) icon.ico собрать из ico-*.png (16 и 24 — плотная обрезка), tray.rgba скопировать в src-tauri\icons;
#   3) перед сборкой тронуть src-tauri\build.rs, иначе в exe останется старая иконка.
