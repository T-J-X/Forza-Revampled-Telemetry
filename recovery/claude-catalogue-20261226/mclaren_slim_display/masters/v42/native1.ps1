$ErrorActionPreference='Stop'
$env:RAYON_NUM_THREADS=1
$env:OPENBLAS_NUM_THREADS=1
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$B='D:\FH6\orchestrators\codex\board.js'
$dir=$PSScriptRoot
$dest="$dir\native1"
[void][IO.Directory]::CreateDirectory($dest)
$sets=Get-Content -Raw "$dir\screen-zones.json"|ConvertFrom-Json
Add-Type -AssemblyName System.Drawing
function Set-LiveWindow($view,$region,$raw,$at){
 $layer=[Drawing.Image]::FromFile("$dest\$view-layer.png")
 $art=[Drawing.Bitmap]::new($raw)
 $ctx=[Drawing.Graphics]::FromImage($art)
 $ctx.CompositingMode=[Drawing.Drawing2D.CompositingMode]::SourceCopy
 $ctx.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
 $ctx.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::Half
 foreach($zone in $region){
    $u,$w,$width,$height=$zone
    $box=[Drawing.Rectangle]::new([int](1920+.74*$u),[int]($at+.74*$w),[int](.74*$width),[int](.74*$height))
    $ctx.DrawImage($layer,$box,$box,[Drawing.GraphicsUnit]::Pixel)
 }
 $ctx.Dispose();$layer.Dispose()
 $art.Save("$dest\$view-values.png",[Drawing.Imaging.ImageFormat]::Png)
 $art.Dispose()
}
$summary=@()
foreach($view in 'Sport','Track','Folded','Compact'){
 $cx=1920
 if($view -eq 'Sport'){$cy=1795;$name='new_cockpit_cruise';$grid=$sets.sport;$area=@(330,-241.25,282.5,75);$windows=@(@(-376,84,104,34),@(343,97,230,38))}
 if($view -eq 'Track'){$cy=1740;$name='v42_hood_shift';$grid=$sets.v42_hood_shift;$area=@(338,-144,202,36);$windows=@(@(-365,106,98,30),@(-477,105,60,30),@(258,14,58,31),@(579,14,61,31))}
 if($view -eq 'Folded'){$cy=1740;$name='v42_slim_shift';$grid=$sets.v42_slim_shift;$area=@(414,98,144,52)}
 if($view -eq 'Compact'){$cy=1795;$name='v41_compact_cruise';$grid=$sets.v41_compact;$area=@(208,-236,376,76)}
 $start="$dir\scales\$($name)_740.png"
 if($view -in @('Sport','Track')){
    & $vr render-svg "$dir\$view-native.svg" --out "$dest\$view-layer.png" > "$dest\$view-raster.txt"
    if($LASTEXITCODE){throw 'live values'}
    Set-LiveWindow $view $windows $start $cy
    $start="$dest\$view-values.png"
 }
 $level=if($view -in @('Sport','Compact')){'.74'}else{'.735'}
 & "$dir\badgeT.exe" $start "$dest\$view.png" $view .74 1920 $cy $level @area
 if($LASTEXITCODE){throw 'badge'}
 $params=@('glance',"$dest\$view.png")
 foreach($row in $grid){
    $label,$x,$y,$width,$height,$min=$row
    if($label -eq 'logo'){$x=$area[0]-9;$y=$area[1]-9;$width=$area[2]+18;$height=$area[3]+18}
    $scale=.74;$extra=if($label -eq 'needle'){0}else{9*(1-$scale)}
    $box=@([int]($cx+$x*$scale-$extra),[int]($cy+$y*$scale-$extra),[int]($width*$scale+2*$extra),[int]($height*$scale+2*$extra))
    $params+=@('--zone',($label+':'+($box -join ',')+':'+$min))
 }
 $params+=@('--out',"$dest\glance")
 & $vr @params *> "$dest\$view.txt"
 $log=Get-Content "$dest\$view.txt"
 $ok=@($log|Where-Object {$_ -like '*: yes'}).Count
 $bad=@($log|Where-Object {$_ -like '*: no'})
 if(($ok+$bad.Count) -ne $grid.Count){throw "bad report for $view"}
 $summary+="$view $ok/$($grid.Count)"
 $summary+=$log |Where-Object {$_ -match '^zone (best|pedal|logo) |: no'}
}
$summary|Set-Content "$dest\summary.txt";$summary
& $vr sheet "$dest\Sport.png@1370,1570,1100,450" "$dest\Track.png@1370,1580,1100,320" "$dest\Folded.png@1370,1770,1100,155" "$dest\Compact.png@1370,1580,1100,425" --cols 1 --labels 'Sport   /   cruise|Track   /   shift|Folded   /   shift|Compact   /   cruise' --width 1120 --out "$dest\four.png" > "$dest\sheet.txt"
if($LASTEXITCODE){throw "contact"}
