param([string]$Target)
$ErrorActionPreference="Stop"
if(Test-Path -LiteralPath $Target){throw 'preserve prior'}
Add-Type -AssemblyName System.Drawing
$canvas=[Drawing.Bitmap]::new(1288,536)
$pen=[Drawing.Graphics]::FromImage($canvas)
$hd=[Drawing.Font]::new("Segoe UI Semibold",23,[Drawing.GraphicsUnit]::Pixel)
$bodyFont=[Drawing.Font]::new("Segoe UI",19,[Drawing.GraphicsUnit]::Pixel)
$idx=[Drawing.Font]::new("Segoe UI Semibold",19,[Drawing.GraphicsUnit]::Pixel)
$accent=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(250,197,36))
$line=[Drawing.Pen]::new([Drawing.Color]::FromArgb(53,58,67),1)
try{
 $pen.Clear([Drawing.Color]::FromArgb(15,17,21))
 $pen.TextRenderingHint=[Drawing.Text.TextRenderingHint]::AntiAliasGridFit
 $pen.DrawString('Glyph Dot Matrix     /     Timing and signals',$hd,[Drawing.Brushes]::White,20,12)
 $pen.DrawString('The six pull frames use a synthetic test sequence. These drawings show key positions only.',$bodyFont,[Drawing.Brushes]::LightGray,20,52)
 $rows=@(
  @('Gear','Show the whole character on the first frame. Raise row intensity from 60% to 100% in 50 ms.'),
  @('Speed','Change whole digits. Hold a 0.6-unit deadband to prevent chatter near a boundary.'),
  @('Engine speed','Advance by whole columns. The end bank and the gear rim light together at the shift point.'),
  @('Shift','Keep the rim steady through the warning. Release after engine speed drops by 120 rpm.'),
  @('Limiter','Only the central pair changes. Modes are 10 Hz strobe, 2 Hz breath and steady light.'),
  @('Power and torque','Learn per car at 95% throttle or more. Show power as dots and torque as rings. Leave unseen bins dark.'),
  @('Boost and brake','Reveal boost after 0.5 psi. The brake row follows pedal input from left to right.')
 )
 $i=0
 foreach($row in $rows){
   $y=97+60*$i
   if($pen.MeasureString($row[1],$bodyFont).Width -gt 1045){throw $row[0]}
   $pen.DrawLine($line,22,$y,1264,$y)
   $pen.DrawString($row[0],$idx,$accent,20,($y+15))
   $pen.DrawString($row[1],$bodyFont,[Drawing.Brushes]::White,230,($y+15))
   $i++
 }
 $canvas.Save($Target,[Drawing.Imaging.ImageFormat]::Png)
}finally{$line.Dispose();$accent.Dispose();$bodyFont.Dispose();$idx.Dispose();$hd.Dispose();$pen.Dispose();$canvas.Dispose()}
