$ErrorActionPreference='Stop'
$env:RAYON_NUM_THREADS=1
$env:OPENBLAS_NUM_THREADS=1
$dst="$q\actual60"
[void][IO.Directory]::CreateDirectory($dst)
Add-Type -AssemblyName System.Drawing
$grid=Get-Content -Raw "$q\screen-zones.json"|ConvertFrom-Json
$log=@()
foreach($view in 'hood','slim'){
 foreach($hold in 'shift','limiter','limiter_off'){
   $prefix=if($view -eq 'slim'){"$N\revision60"}else{"$N\review\post_r0"}
   $name="v42_"+$view+"_"+$hold
   $dims=[Drawing.Bitmap]::new("$prefix\$name.png")
   $log+="$name $($dims.Width)x$($dims.Height)"
   $cx=$dims.Width/2
   $cy=if($dims.Width -eq 3840){1740}else{$dims.Height/2}
   $dims.Dispose()
   $zones=$grid.("v42_"+$view+"_shift")
   $args1=@('glance',"$prefix\$name.png")
   foreach($r in $zones){
     $label,$x,$y,$w,$h,$min=$r
     if($label -notin 'green','red','blue','mark9','gear','speed'){continue}
     $box=@([int]($cx+$x),[int]($cy+$y),$w,$h)
     $args1+=@('--zone',($label+':'+($box -join ',')+':'+$min))
   }
   $text1= & $V @args1 --out "$dst\$name"
   $text1|Set-Content -Encoding UTF8 "$dst\$name.txt"
   $log+= ($text1|Select-String '^zone (green|red|blue|mark9) ').Line
 }
}
$log|Set-Content -Encoding UTF8 "$dst\checks.txt"
$log
