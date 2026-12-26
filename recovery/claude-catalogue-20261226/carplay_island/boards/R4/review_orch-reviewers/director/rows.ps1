param($file,$x,$y,$w,$h,$thr=80)
Add-Type -AssemblyName System.Drawing
$b = [System.Drawing.Bitmap]::FromFile($file)
$rows=@(); $cols=@()
for($j=0;$j -lt $h;$j++){ $c=0; for($i=0;$i -lt $w;$i++){ $p=$b.GetPixel($x+$i,$y+$j); if([math]::Max($p.R,[math]::Max($p.G,$p.B)) -ge $thr){$c++} }; if($c -gt 0){$rows+=($y+$j)} }
for($i=0;$i -lt $w;$i++){ $c=0; for($j=0;$j -lt $h;$j++){ $p=$b.GetPixel($x+$i,$y+$j); if([math]::Max($p.R,[math]::Max($p.G,$p.B)) -ge $thr){$c++} }; if($c -gt 0){$cols+=($x+$i)} }
"$file rows $($rows[0])..$($rows[-1]) (h $($rows[-1]-$rows[0]+1)) cols $($cols[0])..$($cols[-1]) (w $($cols[-1]-$cols[0]+1))"
$b.Dispose()
