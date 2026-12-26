$ErrorActionPreference='Stop'
$B='D:\FH6\orchestrators\codex\board.js'
$root='D:\FH6\dashes\mclaren_slim_display'
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$run=Join-Path $PSScriptRoot scales
$env:RAYON_NUM_THREADS=1
$env:OPENBLAS_NUM_THREADS=1
$env:OMP_NUM_THREADS=1
[void][IO.Directory]::CreateDirectory($run)
$sets=Get-Content -Raw "$PSScriptRoot\screen-zones.json"|ConvertFrom-Json
Add-Type -AssemblyName System.Drawing
$checks=@()
function Test-WindowDraft([string]$part,[string]$st,[double]$scale,[string]$v) {
 $cx=1920
 $cy=if($part -in @('cockpit','compact')){1795}else{1740}
 $key=$v+'_'+$part+'_'+$st
 if($v -eq "v41"){$file="$root\boards\v4\draft\$key.png";$grid=$sets.($v+'_'+$part)}
 elseif($v -eq 'v42'){$file="$root\boards\v4_2_codex\review\post_r0\$key.png";$grid=$sets.$key}
 else{$file="$PSScriptRoot\pearl\cased5.png";$grid=$sets.sport}
 $stem=$run+'\'+$key+'_'+[int]($scale*1000)
 $src=[Drawing.Image]::FromFile($file)
 $sheet=[Drawing.Bitmap]::new(3840,2160,[Drawing.Imaging.PixelFormat]::Format24bppRgb)
 $g=[Drawing.Graphics]::FromImage($sheet)
 $g.Clear([Drawing.Color]::Black)
 $g.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
 $g.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::HighQuality
 if($src.Width -eq 3840){$left=0;$top=0}else{$left=$cx-$src.Width/2;$top=$cy-$src.Height/2}
 $region=[Drawing.RectangleF]::new($cx+($left-$cx)*$scale,$cy+($top-$cy)*$scale,$src.Width*$scale,$src.Height*$scale)
 $g.DrawImage($src,$region)
 $g.Dispose();$src.Dispose();$sheet.Save("$stem.png",[Drawing.Imaging.ImageFormat]::Png);$sheet.Dispose()
 $params=@('glance',"$stem.png")
 foreach($row in $grid){
    $label,$x,$y,$width,$height,$min=$row
    $box=@(($cx+[int]($x*$scale)),($cy+[int]($y*$scale)),[int]($width*$scale),[int]($height*$scale))
    $params+=@('--zone',($label+':'+($box -join ',')+':'+$min))
 }
 $params+=@('--out',"$run\glance")
 & $vr @params *> "$stem.txt"
 $zones=(Get-Content "$stem.txt"|Where-Object {$_ -match '^zone '})
 if($zones.Count -ne $grid.Count){throw "$key incomplete"}
 $passed=@($zones|Where-Object {$_ -like '*: yes'}).Count
 $fails=($zones|Where-Object {$_ -like '*: no'}|ForEach-Object {$_.Split(' ')[1]+' '+($_.Split('contrast ')[1].Split(':')[0])}) -join ', '
 $nums=($zones|Where-Object {$_ -match '^zone (gear|speed) '}|ForEach-Object {$_.Split('contrast ')[1].Split(':')[0]}) -join '/'
 $summary="$key $scale $passed/$($grid.Count) Gear/Speed $nums   $fails"
 [Console]::WriteLine($summary)
 return $summary
}
foreach($v in 'v41','v42','new'){
 node $B inbox --me codex
 if($v -eq 'v41'){
   foreach($st in 'cruise','shift'){
    $checks+=Test-WindowDraft slim $st 1 v41
    foreach($part in 'cockpit','hood','compact','slim'){$checks+=Test-WindowDraft $part $st .74 v41}
   }
 }elseif($v -eq 'v42'){
  foreach($st in 'cruise','shift'){foreach($part in 'slim','hood'){$checks+=Test-WindowDraft $part $st .74 v42}}
 }else{$checks+=Test-WindowDraft cockpit cruise .74 new}
 $checks|Set-Content "$run\summary.txt" -Encoding utf8
 node $B inbox --me codex
}
& $vr sheet "$run\new_cockpit_cruise_740.png@1370,1570,1100,450" "$run\v42_hood_shift_740.png@1370,1580,1100,320" "$run\v42_slim_shift_740.png@1370,1770,1100,155" "$run\v41_compact_cruise_740.png@1370,1580,1100,425" --cols 1 --labels 'Sport   /   cruise|Track   /   shift|Folded   /   shift|Compact   /   cruise' --width 1120 --out "$run\fit.png" > "$run\sheet.txt"
if($LASTEXITCODE){throw "contact"}
