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
   $raw="$prefix\$name.png"
   if($dims.Width -ne 3840){
     if($dims.Width -ne 1480 -or $dims.Height -ne 412){throw "check size"}
     $canvas=[Drawing.Bitmap]::new(3840,2160)
     $cg=[Drawing.Graphics]::FromImage($canvas)
     $cg.CompositingMode=[Drawing.Drawing2D.CompositingMode]::SourceCopy
     $cg.DrawImageUnscaled($dims,1180,1534)
     $cg.Dispose()
     $raw="$dst\$name-4k.png"
     $canvas.Save($raw,[Drawing.Imaging.ImageFormat]::Png)
     $canvas.Dispose()
     $cx=1920;$cy=1740
   }
   $dims.Dispose()
   if($view -eq 'hood'){$badgeBox=@('Track',1,1920,1740,'.60',338,-144,202,36)}
   else{$badgeBox=@('Folded',1,1920,1740,'.60',414,98,144,52)}
   & "$q\badge60.exe" $raw "$dst\$name.png" @badgeBox > "$dst\$name-mark.txt"
   if($LASTEXITCODE){throw "badge"}
   $zones=$grid.("v42_"+$view+"_shift")
   $args1=@('glance',"$dst\$name.png")
   foreach($r in $zones){
     $label,$x,$y,$w,$h,$min=$r
     if($label -notin 'green','red','blue','mark9','gear','speed'){continue}
     $box=@([int]($cx+$x),[int]($cy+$y),$w,$h)
     $args1+=@('--zone',($label+':'+($box -join ',')+':'+$min))
   }
   $text1= & $V @args1 --out "$dst\$name"
   if($LASTEXITCODE){throw "check glance"}
   $text1|Set-Content -Encoding UTF8 "$dst\$name.txt"
   $log+= ($text1|Select-String '^zone (green|red|blue|mark9) ').Line
 }
}
$log|Set-Content -Encoding UTF8 "$dst\checks.txt"
$log
$sheet=@('sheet',"$dst\v42_hood_limiter.png@1170,1540,1500,400","$dst\v42_slim_limiter.png@1170,1775,1500,180",'--width',1500,'--cols',1,'--labels','Track | Folded','--title','McLaren 720S   /   60% on the limiter   /   board light check','--out',"$dst\views.png")
& $V @sheet
if($LASTEXITCODE){throw 'sheet'}
