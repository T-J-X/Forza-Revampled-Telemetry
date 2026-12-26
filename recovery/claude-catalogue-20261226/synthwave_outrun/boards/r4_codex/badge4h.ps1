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

$base=$PSScriptRoot
$out=Join-Path $base 'pearl4h'
[IO.Directory]::CreateDirectory($out) | Out-Null
foreach($view in 'compact','cockpit','hood'){
 $name=$view+'_cruise'
 $stem=Join-Path $out $name
 $xml=[IO.File]::ReadAllText((Join-Path $base ('r4h\'+$name+'.svg')))
 $rx='<text [^>]*>TJX</text>'
 if([regex]::Matches($xml,$rx).Count -ne 2){throw "Check name in $name"}
 $xml=[regex]::Replace($xml,$rx,'')
 [IO.File]::WriteAllText($stem+'.svg',$xml,[Text.UTF8Encoding]::new($false))
 & $vr render-svg ($stem+'.svg') --out ($stem+'_face.png')
 if($LASTEXITCODE){throw 'svg'}
 $frame=@{compact=@(1320,1525,1200,540,80);cockpit=@(1200,1515,1440,560,28);hood=@(1040,1540,1760,400,28)}[$view]
 $zone=@{compact=@(1408,1603,150,68);cockpit=@(1304,1583,150,56);hood=@(1176,1592,150,56)}[$view]
 $background=[Drawing.Image]::FromFile($stem+'_face.png')
 $raster=[Drawing.Bitmap]::new(3840,2160,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
 $canvas=[Drawing.Graphics]::FromImage($raster)
 Set-CabinetEdge $canvas $frame
 $canvas.DrawImageUnscaled($background,0,0)
 $background.Dispose()
 Set-PearlBadge $canvas $zone
 $canvas.Dispose()
 if($raster.GetPixel(0,0).A -ne 0 -or $raster.GetPixel(1920,1795).A -ne 255){throw 'coverage'}
 $raster.Save($stem+'.png',[Drawing.Imaging.ImageFormat]::Png)
 $raster.Dispose()
 $region=($frame[0..3] -join ',')
 & $vr crop ($stem+'.png') --region $region --out ($stem+'_crop.png')
 if($LASTEXITCODE){throw 'crop'}
 $argsList=@('glance',($stem+'.png'))
 $report=Get-Content (Join-Path $base ('check4h\'+$name+'.txt'))
 foreach($line in $report){
    if($line -match '^zone (\w+) at (\d+),(\d+) (\d+)x(\d+).*needs ([\d.]+):1'){
       if(($Matches[1] -eq 'driver') -and ( ($Matches[2]+','+$Matches[3]+','+$Matches[4]+','+$Matches[5]) -ne ($zone -join ','))){throw "badge zone $line"}
       $argsList+=@('--zone',($Matches[1]+':'+$Matches[2]+','+$Matches[3]+','+$Matches[4]+','+$Matches[5]+':'+$Matches[6]))
    }
 }
 if($argsList.Length -ne 14){throw 'zones'}
 $argsList+=@('--out',"$out\glance")
 & $vr @argsList > ($stem+'.txt')
 if($LASTEXITCODE){throw 'glance'}
 Get-Content ($stem+'.txt')| Select-String 'zone driver|: no'
 if($view -ne 'hood'){
   python -I "D:\FH6\orchestrators\reviewers\dimmed\on_dimmed.py" ($stem+'.png') ($stem+'_dimmed.png') > ($stem+'_dimmed.txt')
   if($LASTEXITCODE){throw 'cars'}
   $carStudy=Get-Content ($stem+'_dimmed.txt');if($carStudy -match 'keyed from black'){throw 'ground'};$carStudy
 }
}
$pearl.Dispose()
