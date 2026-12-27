$ErrorActionPreference='Stop'
$root=$PSScriptRoot
$dest="$root\fitted"
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$env:RAYON_NUM_THREADS=1
$env:OPENBLAS_NUM_THREADS=1
Add-Type -AssemblyName System.Drawing
node "$root\fitted.cjs"
if ($LASTEXITCODE){throw 'forms'}
& $vr render-svg "$dest\draw.svg" --out "$dest\draw.png" > "$dest\conversion.txt"
if($LASTEXITCODE){throw 'native layers'}
$src=[Drawing.Image]::FromFile("$dest\draw.png")
$summary=@()
foreach($part in (Get-Content "$dest\forms.json" -Raw|ConvertFrom-Json)){
 $name=$part.view
 $rec=$part.red
 $factor=[int](100*$part.drive)
 $stem="$dest\$($name)_$($part.step)_$factor"
 $x0=1920+$part.x
 $y0=1740+$part.y
 $srcPart=[Drawing.Rectangle]::new(($part.originX+$part.x),($part.originY+$part.y),$part.width,$part.height)
 $dstPart=[Drawing.Rectangle]::new($x0,$y0,$part.width,$part.height)
 $surface=[Drawing.Bitmap]::new("$root\letter60\$name.png")
 $gr=[Drawing.Graphics]::FromImage($surface)
 $gr.InterpolationMode='NearestNeighbor'
 $gr.PixelOffsetMode='Half'
 $gr.DrawImage($src,$dstPart,$srcPart,[Drawing.GraphicsUnit]::Pixel)
 $gr.Dispose()
 $surface.Save("$stem.png",[Drawing.Imaging.ImageFormat]::Png)
 $surface.Dispose()
 $argvSet=@('glance',"$stem.png")
 foreach($row in Get-Content "$root\letter60\$name.txt"){
   if ($row -match '^zone (red|blue|green|mark9|logo) at (\d+,\d+) (\d+)x(\d+) .*needs ([\d.]+):1'){
    $argvSet+=@('--zone',($Matches[1]+':'+$Matches[2]+','+$Matches[3]+','+$Matches[4]+':'+$Matches[5]))
   }
 }
 $argvSet+=@('--out',"$dest\glance")
 & $vr @argvSet *> "$stem.txt"
 $lines=Get-Content "$stem.txt"
 $vals=($lines|Where-Object {$_ -match '^zone (red|blue|green) '}|ForEach-Object { $_.Split('contrast ')[1].Split(':')[0] })
 if ($vals.Count -ne 3){throw "missing $name"}
 $summary+="$name $rec $factor G/R/B "+($vals -join '/')
 $summary|Set-Content "$dest\status.txt"
}
$src.Dispose()
$summary
