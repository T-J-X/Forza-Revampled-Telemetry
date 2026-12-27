Add-Type -AssemblyName System.Drawing
$b="D:\FH6\dashes\gt7_cockpit_pro\boards"; $o="$b\r5_review_orch-reviewers\director"
foreach($n in "r4_02_mid_cruise","r4_04_braking","r5_02_mid_cruise","r5_03_redline","r5_04_braking"){
 $im=[System.Drawing.Image]::FromFile("$b\$n.png"); Write-Output "$n $($im.Width)x$($im.Height)"
 $bm=New-Object System.Drawing.Bitmap 3840,2160
 $g=[System.Drawing.Graphics]::FromImage($bm); $g.Clear([System.Drawing.Color]::Black)
 $g.InterpolationMode='NearestNeighbor'
 $g.DrawImage($im,1200,1515,$im.Width,$im.Height); $im.Dispose(); $g.Dispose()
 $bm.Save("$o\f_$n.png",[System.Drawing.Imaging.ImageFormat]::Png); $bm.Dispose()}
