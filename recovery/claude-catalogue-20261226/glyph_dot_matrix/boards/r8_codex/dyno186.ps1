param([string]$Folder,[string]$Out)
$ErrorActionPreference='Stop'
if(Test-Path $Out){throw 'proof exists'}
Add-Type -AssemblyName System.Drawing
$sheet=[Drawing.Bitmap]::new(1464,808)
$g=[Drawing.Graphics]::FromImage($sheet)
$face=[Drawing.Font]::new("Segoe UI Semibold",21,[Drawing.GraphicsUnit]::Pixel)
$small=[Drawing.Font]::new("Segoe UI",16,[Drawing.GraphicsUnit]::Pixel)
$white=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(238,238,238))
$info=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(185,186,192))
try{
 $g.Clear([Drawing.Color]::FromArgb(17,18,21))
 $g.TextRenderingHint=[Drawing.Text.TextRenderingHint]::AntiAliasGridFit
 $g.DrawString("GLYPH   /   DYNO",$face,$white,23,14)
 $g.DrawString("Standard test drive    /    Power, torque and gear",$small,$info,252,21)
 $g.DrawString("1     Idle     /     No readings yet",$small,$white,23,65)
 $g.DrawString("2     Third     /     21 ranges recorded",$small,$white,743,65)
 $j=0
 foreach($k in @("00","18","44","59")){
  $x=22+720*($j%2)
  $y=97+[int]([Math]::Floor($j/2))*335
  if($j -gt 1){
    $lbl=if($j -eq 2){"3     Into fourth     /     25% throttle"}else{"4     Fourth     /     100% throttle"}
    $g.DrawString($lbl,$small,$white,$x,($y-28))
  }
  $frame=[Drawing.Bitmap]::FromFile("$Folder\review_$k.png")
  try{$g.DrawImage($frame,[Drawing.Rectangle]::new($x,$y,700,248),[Drawing.Rectangle]::new(1186,1596,842,298),[Drawing.GraphicsUnit]::Pixel)}finally{$frame.Dispose()}
  $j++
 }
 $g.DrawString("The curve learns at full throttle. Solid dots show power, rings show torque and the bright square follows the operating point.",$small,$info,22,758)
 $sheet.Save($Out,[Drawing.Imaging.ImageFormat]::Png)
}finally{$info.Dispose();$white.Dispose();$small.Dispose();$face.Dispose();$g.Dispose();$sheet.Dispose()}
