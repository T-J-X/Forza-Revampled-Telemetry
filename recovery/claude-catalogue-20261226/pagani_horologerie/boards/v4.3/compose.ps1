# Composites a board state: black, the Blender plate and sprites under the live layer, needles on top.
param([string]$Dir, [string]$Assets, [string]$Id)
Add-Type -AssemblyName System.Drawing
$layers = Get-Content "$Dir\$Id.layers.json" -Raw | ConvertFrom-Json
$bmp = New-Object System.Drawing.Bitmap 3840, 2160, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
$g.Clear([System.Drawing.Color]::Black)
function Draw-Layer($l) {
  $im = [System.Drawing.Image]::FromFile("$Assets\$($l.file)")
  $cx = $l.x + $l.w / 2; $cy = $l.y + $l.h / 2
  $g.ResetTransform(); $g.TranslateTransform($cx, $cy); $g.RotateTransform($l.deg)
  $g.DrawImage($im, [single](-$l.w / 2), [single](-$l.h / 2), [single]$l.w, [single]$l.h)
  $g.ResetTransform(); $im.Dispose()
}
foreach ($l in $layers) { if (-not $l.top) { Draw-Layer $l } }
$live = [System.Drawing.Image]::FromFile("$Dir\live_$Id.png"); $g.DrawImage($live, 0, 0, 3840, 2160); $live.Dispose()
foreach ($l in $layers) { if ($l.top) { Draw-Layer $l } }
$g.Dispose(); $bmp.Save("$Dir\full_$Id.png", [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
"composed $Id"
