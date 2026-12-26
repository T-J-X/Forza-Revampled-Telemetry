param([string]$Folder,[string]$Out)
$ErrorActionPreference='Stop'
if(Test-Path $Out){throw 'proof exists'}
Add-Type -AssemblyName System.Drawing
$sheet=[Drawing.Bitmap]::new(1312,864)
$g=[Drawing.Graphics]::FromImage($sheet)
$face=[Drawing.Font]::new("Segoe UI Semibold",23,[Drawing.GraphicsUnit]::Pixel)
$small=[Drawing.Font]::new("Segoe UI",16,[Drawing.GraphicsUnit]::Pixel)
$white=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(238,238,238))
$info=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(185,186,192))
try{
 $g.Clear([Drawing.Color]::FromArgb(17,18,21))
 $g.TextRenderingHint=[Drawing.Text.TextRenderingHint]::AntiAliasGridFit
 $g.DrawString("GLYPH   /   5 × 7",$face,$white,23,14)
 $g.DrawString("Gear and speed at original scale",$small,$info,252,21)
 $g.DrawString("YELLOW",$small,$white,23,65)
 $g.DrawString("AMBER",$small,$white,667,65)
 $x=22
 foreach($c in @("yellow","amber")){
    $y=97
    foreach($keyName in @("02_mid_cruise","07_eighth")){
      $frame=[Drawing.Bitmap]::FromFile("$Folder\$($c)_$keyName.png")
      try{$g.DrawImage($frame,[Drawing.Rectangle]::new($x,$y,624,344),[Drawing.Rectangle]::new(1800,1578,624,344),[Drawing.GraphicsUnit]::Pixel)}finally{$frame.Dispose()}
      $y+=353
    }
    $x+=644
 }
 $g.DrawString("Design study    /    Both sets use the same pitch, glass and lighting geometry.",$small,$info,22,819)
 $sheet.Save($Out,[Drawing.Imaging.ImageFormat]::Png)
}finally{$info.Dispose();$white.Dispose();$small.Dispose();$face.Dispose();$g.Dispose();$sheet.Dispose()}
