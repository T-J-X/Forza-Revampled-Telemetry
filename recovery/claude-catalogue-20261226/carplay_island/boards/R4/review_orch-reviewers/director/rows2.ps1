Add-Type -AssemblyName System.Drawing
$jobs = @(
 @('toast-all','R4_B_cruise_toast.png',570,168,300,34,80),
 @('toast-N','R4_B_cruise_toast.png',578,170,20,32,80),
 @('rpm-digits-B','R4_B_cruise_toast.png',1195,440,85,40,80),
 @('trip-digits-B','R4_B_cruise_toast.png',232,440,70,40,80),
 @('G-val-B','R4_B_cruise_toast.png',700,445,70,40,80),
 @('chevron-C','R4_C_shift_point.png',680,52,80,30,120),
 @('emblem','R4_A_idle.png',620,515,200,35,60),
 @('gear-B','R4_B_cruise_toast.png',1120,193,150,170,120),
 @('rpmlabel-B','R4_B_cruise_toast.png',1120,168,150,24,60),
 @('speed-B','R4_B_cruise_toast.png',150,230,190,100,120),
 @('MPH','R4_B_cruise_toast.png',200,340,100,30,60),
 @('hot-tri','R4_D_limiter_lateral.png',518,240,24,24,80)
)
foreach($jb in $jobs){
 $b = [System.Drawing.Bitmap]::FromFile("D:\FH6\dashes\carplay_island\boards\R4\" + $jb[1])
 $x=[int]$jb[2];$y=[int]$jb[3];$w=[int]$jb[4];$h=[int]$jb[5];$t=[int]$jb[6]
 $r0=-1;$r1=-1;$c0=99999;$c1=-1
 for($j=0;$j -lt $h;$j++){ for($i=0;$i -lt $w;$i++){ $p=$b.GetPixel($x+$i,$y+$j); if([math]::Max($p.R,[math]::Max($p.G,$p.B)) -ge $t){ if($r0 -lt 0){$r0=$y+$j}; $r1=$y+$j; if($x+$i -lt $c0){$c0=$x+$i}; if($x+$i -gt $c1){$c1=$x+$i} } } }
 "$($jb[0]): rows $r0..$r1 (h $($r1-$r0+1)) cols $c0..$c1 (w $($c1-$c0+1))"
 $b.Dispose()
}
