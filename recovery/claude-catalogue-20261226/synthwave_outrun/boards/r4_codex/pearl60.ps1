$ErrorActionPreference="Stop"
$N=$PSScriptRoot
$B='D:\FH6\orchestrators\codex\board.js'
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$out="$N\pearl60"
[void][IO.Directory]::CreateDirectory($out)
$env:RAYON_NUM_THREADS=1
$env:OMP_NUM_THREADS=1
$env:OPENBLAS_NUM_THREADS=1
foreach($panel in 'compact','gtr','hood','cockpit'){
  $center=if($panel -eq 'hood'){1724}else{1795}
  $mode=if($panel -eq 'gtr'){'compact'}else{$panel}
  $unit=if($panel -eq 'gtr'){'.43833'}else{'1'}
  $frame=if($panel -eq 'gtr'){"$N\ref4i\gtr_cruise_face.png"}else{"$N\r4i\$($panel)_cruise_face.png"}
  $job=@($frame,"$out\$panel.png",$mode,$unit,'1920',$center,'.60')
  if ($panel -ne 'gtr'){$job+='closed'}
  & "$N\wordmark.exe" @job
  if($LASTEXITCODE){throw $panel}
  $entry=if($panel -eq 'gtr'){"$N\ref4i\gtr_cruise.txt"}else{"$N\check4i\$($panel)_cruise.txt"}
  $set=@('glance',"$out\$panel.png",'--straight')
  foreach($m in (Get-Content $entry)){
    if($m -match '^zone (\w+) at (\d+,\d+) (\d+)x(\d+) .*needs ([\d.]+):1'){
        $set+=@('--zone',($Matches[1]+':'+$Matches[2]+','+$Matches[3]+','+$Matches[4]+':'+$Matches[5]))
    }
  }
  $set+=@('--out',"$out\glance")
  & $vr @set *> "$out\$panel.txt"
  $lines=Get-Content "$out\$panel.txt"
  if(@($lines|Where-Object {$_ -like '*: yes'}).Count -ne 6){throw "check lettering $panel"}
  $lines|Select-String 'zone driver'
}
& $vr sheet "$out\compact.png@1320,1525,1200,540" "$out\gtr.png@1657,1676,526,238" --cols 1 --width 1220 --labels 'Compact   /   pearl at 60%|GT-R   /   526 px' --out "$out\both.png" > "$out\both.txt"
if($LASTEXITCODE){throw 'compact'}
& $vr sheet "$out\cockpit.png@1200,1515,1440,560" "$out\hood.png@1040,1540,1760,400" --width 1780 --cols 1 --labels 'Cockpit   /   pearl at 60%|Hood   /   pearl at 60%' --out "$out\large.png" > "$out\large.txt"
if($LASTEXITCODE){throw 'large'}
& $vr sheet "$out\cockpit.png@1260,1540,224,112" "$out\hood.png@1142,1572,224,112" "$out\compact.png@1370,1579,224,112" "$out\gtr.png@1635,1672,224,112" --cols 4 --width 946 --labels 'Cockpit|Hood|Compact|GT-R' --out "$out\badges.png" > "$out\badges.txt"
if($LASTEXITCODE){throw 'badges'}
python -I "$N\pearl60.py" *> "$out\check.txt"
$rc=$LASTEXITCODE
Get-Content "$out\check.txt"
if($rc){throw 'coverage'}
node $B inbox --me codex
