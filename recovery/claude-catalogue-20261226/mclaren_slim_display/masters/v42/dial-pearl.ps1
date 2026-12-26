Add-Type -AssemblyName System.Drawing
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$env:RAYON_NUM_THREADS="1"; $env:OPENBLAS_NUM_THREADS="1"; $env:OMP_NUM_THREADS="1"
$logoFile="D:\FH6\shared\logos\tjx\tjx_dial.png"
$pearl=[Drawing.Image]::FromFile($logoFile)
if(($pearl.Width -ne 1024) -or ($pearl.Height -ne 457)){throw "badge size"}
function Set-PearlBadge {
 param($surface,$bounds)
 [double]$bx,[double]$by,[double]$bw,[double]$bh=$bounds
 $pad=[Math]::Min($bw,$bh)*0.12
 $fit=[Math]::Min(($bw-2*$pad)/$pearl.Width,($bh-2*$pad)/$pearl.Height)
 $width=$pearl.Width*$fit;$height=$pearl.Height*$fit
 $left=$bx+($bw-$width)/2;$top=$by+($bh-$height)/2-$bh*0.02
 $dst=[Drawing.RectangleF]::new($left,$top,$width,$height)
 $surface.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
 $surface.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::Half
 $surface.DrawImage($pearl,$dst)
 Write-Output ("TJX 1024x457 original colour. Zone {0} {1} {2} {3}, image {4:F2} {5:F2} {6:F2} {7:F2}" -f $bx,$by,$bw,$bh,$left,$top,$width,$height)
}
function Set-CabinetEdge {
 param($surface,$frame)
 [int]$x,[int]$y,[int]$w,[int]$h,[int]$radius=$frame
 $path=[Drawing.Drawing2D.GraphicsPath]::new()
 $d=2*$radius;$right=$x+$w-$d;$bottom=$y+$h-$d
 $path.AddArc($x,$y,$d,$d,180,90);$path.AddArc($right,$y,$d,$d,270,90)
 $path.AddArc($right,$bottom,$d,$d,0,90);$path.AddArc($x,$bottom,$d,$d,90,90)
 $path.CloseFigure()
 $surface.SetClip($path)
 $path.Dispose()
}

$base=Join-Path $PSScriptRoot '..\..\boards\v4\penpot\export'
$out=Join-Path $PSScriptRoot 'pearl'
[IO.Directory]::CreateDirectory($out)|Out-Null
$panels=@()
foreach($reading in 'cruise','na','brake','drift','idle','shift'){
 $src=[Drawing.Image]::FromFile((Join-Path $base ("cockpit_"+$reading+".png")))
 if($src.Width -ne 1440 -or $src.Height -ne 560){throw "Check source $reading"}
 $frame=[Drawing.Bitmap]::new(1440,560,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
 $canvas=[Drawing.Graphics]::FromImage($frame)
 $canvas.Clear([Drawing.Color]::Black)
 $zone=@(1050.,38.75,282.5,75.)
 $canvas.ExcludeClip([Drawing.Rectangle]::new(1050,38,283,76))
 $canvas.DrawImageUnscaled($src,0,0)
 $src.Dispose()
 $canvas.ResetClip()
 Set-PearlBadge $canvas $zone
 $canvas.Dispose()
 $dest=Join-Path $out ("cockpit_"+$reading+".png")
 $frame.Save($dest,[Drawing.Imaging.ImageFormat]::Png);$frame.Dispose()
 if($reading -in 'cruise','na','brake'){$panels+=($dest+'@968,20,449,401')}
}
$pearl.Dispose()
& $vr sheet @panels --cols 3 --labels 'Cruise   /   Boost|Naturally aspirated   /   Torque|Braking   /   Tyres' --width 1397 --out "$out\side.png"
if($LASTEXITCODE){throw "reading comparison"}
