param([string]$Root)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$dest=Join-Path $PSScriptRoot "proof240\compare-packages.png"
if(Test-Path $dest){throw 'review already exists'}
$plate=[Drawing.Bitmap]::new(1200,539)
$g=[Drawing.Graphics]::FromImage($plate)
$face=[Drawing.Font]::new("Segoe UI Semibold",23,[Drawing.GraphicsUnit]::Pixel)
$type=[Drawing.Font]::new("Segoe UI Semibold",17,[Drawing.GraphicsUnit]::Pixel)
$sub=[Drawing.Font]::new("Segoe UI",15,[Drawing.GraphicsUnit]::Pixel)
function Show-DashWindow([string]$file,[string]$title,[int]$x,[int]$y) {
 $im=[Drawing.Bitmap]::FromFile($file)
 try {
  if($im.Width -ne 3840 -or $im.Height -ne 2160){throw "wrong source $file"}
  $g.DrawString($title,$type,[Drawing.Brushes]::White,$x,($y-29))
  $pkgX=if($file.Contains('r7_hyst')){2036}else{2040}
  $g.FillRectangle([Drawing.Brushes]::Black,$x,$y,376,160)
  $g.DrawImage($im,[Drawing.Rectangle]::new($x,$y,376,160),[Drawing.Rectangle]::new($pkgX,1700,376,160),[Drawing.GraphicsUnit]::Pixel)
 }finally{$im.Dispose()}
}
function Show-RegisteredWindow([string]$file,[string]$title,[int]$x,[int]$y,[double[]]$corners) {
 # Homography of the four outside corners into the native display frame.
 # Warp only the two reference planes in this measurement view. Use the nearest
 # captured colour for each sample, four samples to each destination pixel.
 $im=[Drawing.Bitmap]::FromFile($file)
 try {
  $x0,$y0,$x1,$y1,$x2,$y2,$x3,$y3=$corners
  $dx1=$x1-$x2;$dx2=$x3-$x2;$dx3=$x0-$x1+$x2-$x3
  $dy1=$y1-$y2;$dy2=$y3-$y2;$dy3=$y0-$y1+$y2-$y3
  $det=$dx1*$dy2-$dx2*$dy1
  $gg=($dx3*$dy2-$dx2*$dy3)/$det;$hh=($dx1*$dy3-$dx3*$dy1)/$det
  $a=$x1-$x0+$gg*$x1;$b=$x3-$x0+$hh*$x3;$d=$y1-$y0+$gg*$y1;$e=$y3-$y0+$hh*$y3
  $g.DrawString($title,$type,[Drawing.Brushes]::White,$x,($y-29))
  $g.Flush()
  for($j=0;$j -lt 160;$j++){
   for($i=0;$i -lt 376;$i++){
    $red=$green=$blue=0
    foreach($sy in .25,.75){
     $v=($j+$sy)/160
     foreach($sx in .25,.75){
      $u=($i+$sx)/376;$z=1+$gg*$u+$hh*$v
      $px=$im.GetPixel([int](($a*$u+$b*$v+$x0)/$z),[int](($d*$u+$e*$v+$y0)/$z))
      $red+=$px.R;$green+=$px.G;$blue+=$px.B
     }
    }
    $plate.SetPixel($x+$i,$y+$j,[Drawing.Color]::FromArgb([int]($red/4),[int]($green/4),[int]($blue/4)))
   }
  }
 } finally {$im.Dispose()}
}

try {
 $g.Clear([Drawing.Color]::FromArgb(15,17,21))
 $g.TextRenderingHint=[Drawing.Text.TextRenderingHint]::AntiAliasGridFit
 $g.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::Half
 $g.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
 $g.DrawString("Glyph Dot Matrix     /     Four-character display",$face,[Drawing.Brushes]::White,16,11)
 $g.DrawString("Each frame is 376 × 160 pixels. The two photographs are aligned by their outer corners. The dashboard crops are at native 4K scale.",$sub,[Drawing.Brushes]::LightGray,16,45)
 Show-RegisteredWindow "$Root\references\ref_26_ia_yellowhpdisplay.jpg" "26    /    HP yellow, lit" 17 108 @(20,211,495,18,589,196,96,403)
 Show-RegisteredWindow "$Root\references\ref_34_commons_hdsp2000.jpg" "34    /    HDSP-2000, unlit" 17 315 @(389,41,1865,533,1573,1124,83,579)
 Show-DashWindow "$Root\renders\2026-12-16_r7_hyst\GlyphDotMatrix\02_mid_cruise.png" "R7    /    Previous build" 412 108
 Show-DashWindow "$PSScriptRoot\proof240\yellow_02_mid_cruise.png" "R8    /    Yellow" 807 108
 Show-DashWindow "$PSScriptRoot\proof240\yellow_09_unlit.png" "R8    /    Unlit" 412 315
 Show-DashWindow "$PSScriptRoot\proof240\amber_02_mid_cruise.png" "R8    /    Amber" 807 315
 $g.DrawString("R8 keeps a dark bond pad at each centre. The clear gap between adjacent characters is 35.4 pixels. Both colours use the same die positions.",$sub,[Drawing.Brushes]::LightGray,16,499)
 $plate.Save($dest,[Drawing.Imaging.ImageFormat]::Png)
} finally {$sub.Dispose();$type.Dispose();$face.Dispose();$g.Dispose();$plate.Dispose()}
