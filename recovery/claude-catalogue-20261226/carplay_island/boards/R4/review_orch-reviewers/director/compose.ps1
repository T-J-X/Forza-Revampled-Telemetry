Add-Type -AssemblyName System.Drawing
$src = 'D:\FH6\dashes\carplay_island\boards\R4'
$dst = 'D:\FH6\dashes\carplay_island\boards\R4\review_orch-reviewers\director\frames'
foreach ($n in 'R4_A_idle','R4_B_cruise_toast','R4_C_shift_point','R4_D_limiter_lateral') {
  $img = [System.Drawing.Image]::FromFile("$src\$n.png")
  $bmp = New-Object System.Drawing.Bitmap 3840,2160,([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.Clear([System.Drawing.Color]::FromArgb(255,0,0,0))
  $g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver
  $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
  $g.DrawImage($img, (New-Object System.Drawing.Rectangle 1200,1515,$img.Width,$img.Height))
  $g.Dispose()
  "$n $($img.Width)x$($img.Height) $($img.PixelFormat)"
  $bmp.Save("$dst\$n.png",[System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose(); $img.Dispose()
}
