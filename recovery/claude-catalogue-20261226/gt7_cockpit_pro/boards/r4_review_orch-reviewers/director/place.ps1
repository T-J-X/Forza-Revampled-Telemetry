Add-Type -AssemblyName System.Drawing
$b="D:\FH6\dashes\gt7_cockpit_pro\boards"; $o="$b\r4_review_orch-reviewers\director"
foreach($n in "r4_02_mid_cruise","r4_03_redline","r4_04_braking","r3_02_mid_cruise"){
 $bm=New-Object System.Drawing.Bitmap 3840,2160
 $g=[System.Drawing.Graphics]::FromImage($bm); $g.Clear([System.Drawing.Color]::Black)
 $im=[System.Drawing.Image]::FromFile("$b\$n.png"); $g.DrawImage($im,1200,1515,1440,560); $im.Dispose(); $g.Dispose()
 $bm.Save("$o\f_$n.png",[System.Drawing.Imaging.ImageFormat]::Png); $bm.Dispose()}
