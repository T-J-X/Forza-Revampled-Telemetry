param([string]$Root,[string]$V)
$ErrorActionPreference='Stop'
$src=Join-Path $Root 'adjacent58'
$here=Join-Path $Root 'rail59'
[void][IO.Directory]::CreateDirectory($here)
Add-Type -AssemblyName System.Drawing
$env:RAYON_NUM_THREADS=1
$canvas=[Drawing.Bitmap]::new(3840,2160,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
$ctx=[Drawing.Graphics]::FromImage($canvas)
$ctx.Clear([Drawing.Color]::Black)
$ctx.CompositingMode=[Drawing.Drawing2D.CompositingMode]::SourceCopy
$ctx.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
$ctx.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::Half
$cases='board','upper','lower','none','gap1','gap2','gap3','gap4','gap5','gap6','gap7','gap8','gap9','gap10','gap11','gap12'
$check=@()
$all=@()
$shots=@()
$labels=@()
$i=0
foreach($stage in 'before','shift','limiter','limiter_off'){
 $stock=[Drawing.Bitmap]::FromFile("$src\$stage\Folded-on.png")
 for($j=0;$j -lt $cases.Count;$j++){
   # Maintain the 4 px raster phase of the 4K original for both the crop and the sample zone.
   $x=16+$i*960;$y=8+$j*132
   $tag=$cases[$j]
   $crop=[Drawing.Rectangle]::new(1440,1780,856,132)
   $dst=[Drawing.Rectangle]::new($x,$y,856,132)
   $ctx.DrawImage($stock,$dst,$crop,[Drawing.GraphicsUnit]::Pixel)
   $dy=0
   if($j -in 1,3){$ctx.FillRectangle([Drawing.Brushes]::Black,$x,$y,856,50)}
   if($j -in 2,3){$ctx.FillRectangle([Drawing.Brushes]::Black,$x,($y+68),856,64)}
   if($j -ge 4){
     # Increase the gap to the top return at constant band size. Fixed scale and opening.
     $dy=$j-3
     $ctx.FillRectangle([Drawing.Brushes]::Black,($x+46),($y+49),666,20)
     $lamp=[Drawing.Rectangle]::new(1486,1830,666,18)
     $new=[Drawing.Rectangle]::new(($x+46),($y+50+$dy),666,18)
     $ctx.DrawImage($stock,$new,$lamp,[Drawing.GraphicsUnit]::Pixel)
   }
   foreach($tone in 'green','red','blue'){
     $zx=$x+@{green=41;red=244;blue=446}[$tone]
     $zy=$y+41+$dy
     $check+=@('--zone',("$stage-$tag-$tone"+':'+$zx+','+$zy+',219,36:3'))
   }
   if($i -eq 0 -and $j -le 3){
     $shots+=("$here\witness.png@"+($x+34)+','+($y+10)+',676,114')
     $labels+=@('As drawn','Without upper return','Without lower scale','Emitters alone')[$j]
   }
 }
 $stock.Dispose()
 $i++
}
$ctx.Dispose()
$canvas.Save("$here\witness.png",[Drawing.Imaging.ImageFormat]::Png)
$canvas.Dispose()
$log=& $V glance "$here\witness.png" @check --out "$here\glance"
if($LASTEXITCODE){throw 'glance'}
$log | Set-Content "$here\zones.txt" -Encoding UTF8
$rows=foreach($line in $log){
 if($line -match '^zone (.+?)-(\w+)-(\w+) at .*bright ([.0-9]+), dark ([.0-9]+), contrast ([.0-9]+):'){
    [pscustomobject]@{stage=$matches[1];mod=$matches[2];light=$matches[3];bright=[double]$matches[4];dark=[double]$matches[5];contrast=[double]$matches[6]}
 }
}
if($rows.Count -ne 192){throw $rows.Count}
$rows|Export-Csv "$here\zones.csv" -NoTypeInformation
$rows|Where-Object {$_.light -eq 'red' -and $_.stage -eq 'before'}|Format-Table mod,bright,dark,contrast
& $V sheet @shots --labels ($labels -join '|') --cols 1 --width 700 --out "$here\isolate.png" > "$here\sheet.log"
if($LASTEXITCODE){throw 'sheet'}
