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
[void][IO.Directory]::CreateDirectory("$run\protocol")
$checks=@()
function Test-WindowDraft([string]$part,[string]$st,[double]$scale,[string]$v) {
 $cx=1920
 $cy=if($part -in @('cockpit','compact')){1795}else{1740}
 $key=$v+'_'+$part+'_'+$st
 if($v -eq "v41"){$file="$root\boards\v4\draft\$key.png";$grid=$sets.($v+'_'+$part)}
 elseif($v -eq 'v42'){$file="$root\boards\v4_2_codex\review\post_r0\$key.png";$grid=$sets.$key}
 else{$file="$PSScriptRoot\pearl\cased5.png";$grid=$sets.sport}
 $stem=$run+'\'+$key+'_'+[int]($scale*1000)
 $source=$stem+'.png'
 $stem=Join-Path "$run\protocol" (Split-Path $stem -Leaf)
 if (!(Test-Path $source)){throw 'missing original'}
 $params=@('glance',$source)
 foreach($row in $grid){
    $label,$x,$y,$width,$height,$min=$row
    # Equal 9 output-pixel surround at all sizes. See boards/v4/work/measure.py.
    $extra=if ($label -eq 'needle'){0}else{9*(1-$scale)}
    $box=@([int]($cx+$x*$scale-$extra),[int]($cy+$y*$scale-$extra),[int]($width*$scale+2*$extra),[int]($height*$scale+2*$extra))
    $params+=@('--zone',($label+':'+($box -join ',')+':'+$min))
 }
 $params+=@('--out',"$run\protocol\glance")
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
 $checks|Set-Content "$run\protocol\summary.txt" -Encoding utf8
 node $B inbox --me codex
}
