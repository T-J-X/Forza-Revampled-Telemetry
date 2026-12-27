$ErrorActionPreference='Stop'
$dir=$PSScriptRoot
Add-Type -AssemblyName System.Drawing
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$env:RAYON_NUM_THREADS='1';$env:OMP_NUM_THREADS='1';$env:OPENBLAS_NUM_THREADS='1'
$points=Get-Content -Raw "$dir\cabin-coordinates.json"|ConvertFrom-Json
$dest=Join-Path $dir 'pearl'
$cx=1920;$cy=1795
function Get-SportCurve {
  param($pts)
  $p=[Drawing.Drawing2D.GraphicsPath]::new()
  $coords=[Drawing.PointF[]]::new($pts.Count)
  for($j=0;$j -lt $pts.Count;$j++){
    $coords[$j]=[Drawing.PointF]::new($cx+$pts[$j][0],$cy+$pts[$j][1])
  }
  $p.AddPolygon($coords)
  return $p
}
$rim=Get-SportCurve $points.outer
$aperture=Get-SportCurve $points.inner
$src=[Drawing.Image]::FromFile("$dest\sport_cruise.png")
$case=[Drawing.Bitmap]::new(3840,2160,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g=[Drawing.Graphics]::FromImage($case)
$g.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::AntiAlias
$fill=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.Point]::new(1510,$cy-286),[Drawing.Point]::new(1880,$cy+400),[Drawing.Color]::FromArgb(52,53,58),[Drawing.Color]::FromArgb(10,11,14))
$fill.WrapMode=[Drawing.Drawing2D.WrapMode]::TileFlipXY
$edge=[Drawing.Pen]::new([Drawing.Color]::FromArgb(71,73,79),1.65)
$liner=[Drawing.Pen]::new([Drawing.Color]::FromArgb(11,12,14),3.4)
$g.FillPath($fill,$rim)
$g.DrawPath($edge,$rim)
$g.DrawPath($liner,$aperture)
$g.SetClip($aperture)
$g.DrawImageUnscaled($src,1200,($cy-280))
& $vr render-svg "$dest\trip3.svg" --out "$dest\live-layer.png" > "$dest\live3.txt"
if($LASTEXITCODE){throw 'TRIP'}
$caption=[Drawing.Image]::FromFile("$dest\live-layer.png")
# This renderer supplies a solid matte. Replace only the two live value windows.
$labelBox=[Drawing.Rectangle]::new(2328,1974,91,40)
$g.DrawImage($caption,$labelBox,$labelBox,[Drawing.GraphicsUnit]::Pixel)
$leftWindow=[Drawing.Rectangle]::new(1544,1879,105,33)
$rightWindow=[Drawing.Rectangle]::new(2444,1974,113,36)
$g.DrawImage($caption,$leftWindow,$leftWindow,[Drawing.GraphicsUnit]::Pixel)
$g.DrawImage($caption,$rightWindow,$rightWindow,[Drawing.GraphicsUnit]::Pixel)
$caption.Dispose()
$g.Dispose()
$rim.Dispose();$aperture.Dispose();$edge.Dispose();$liner.Dispose();$fill.Dispose();$src.Dispose()
$case.Save("$dest\cased5.png",[Drawing.Imaging.ImageFormat]::Png)
$case.Dispose()
$zones=@('gear:-70,-62,140,132:7','speed:76,83,172,52:4.5','mph:124,142,70,19:2.5','num6:-18,-201,36,32:2.5','num7:76,-176,34,32:2.5','num9:168,-16,36,32:2.5','lapLbl:-598,62,42,18:2.5','lap:-622,87,92,27:4.5','best:-366,87,88,27:4.5','drift:-470,79,46,31:4.5','driftLbl:-482,114,64,19:2.5','rwd:-36,196,72,20:2.5','tripLbl:430,187,56,21:2.5','trip:530,184,98,27:4.5','bar:270,-122,48,28:4.5','barLbl:278,-90,40,18:2.5','hp:612,-122,60,28:4.5','hpLbl:614,-90,32,18:2.5','tyre:362,-85,46,28:4.5','thrLbl:293,108,48,19:2.5','pedal:352,107,84,17:3','rpmLbl:194,30,76,40:2.5','logo:330,-242,283,76:2.5','bandLive:-250,-20,24,60:3','needle:-250,-250,500,500:3')
$glanceArgs=@('glance',"$dest\cased5.png",'--straight')
foreach($item in $zones){
  $name,$bounds,$limit=$item.Split(':')
  $u,$w,$width,$height=$bounds.Split(',')
  # Use the same 9 px background included in the original R0 protocol.
  $pad=if($name -eq 'needle'){0}else{9}
  $glanceArgs+=@('--zone',($name+':'+($cx+[int]$u-$pad)+','+($cy+[int]$w-$pad)+','+([int]$width+$pad*2)+','+([int]$height+$pad*2)+':'+$limit))
}
$glanceArgs+=@('--out',"$dest\glance5")
& $vr @glanceArgs *> "$dest\cased5.txt"
Get-Content "$dest\cased5.txt" |Select-String 'zone (gear|logo|speed|best|trip) |: no|error'
python -I 'D:\FH6\orchestrators\reviewers\dimmed\on_dimmed.py' "$dest\cased5.png" "$dest\dimmed5.png" *> "$dest\dimmed5.txt"
if($LASTEXITCODE){throw "dim"}
$sheet="$dest\dimmed5.png"
& $vr sheet "$sheet@10,40,1536,735" "$sheet@10,815,1536,735" --cols 1 --width 1030 --labels "Sport   /   Alpine at 73%|Sport   /   Subaru at 73%" --out "$dest\cars5.png" > "$dest\cars5.txt"
if($LASTEXITCODE){throw "sheet"}
