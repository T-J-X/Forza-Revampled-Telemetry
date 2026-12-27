param([string]$Source,[string]$Label,[string]$Destination)
$ErrorActionPreference="Stop"
if(Test-Path -LiteralPath $Destination){throw "existing frame"}
Add-Type -AssemblyName System.Drawing
$im=[Drawing.Bitmap]::FromFile($Source)
$mark=[Drawing.Bitmap]::FromFile($Label)
try{
 if($im.Width -ne 3840 -or $im.Height -ne 2160 -or $mark.Width -ne 1024 -or $mark.Height -ne 457){throw 'source dimensions'}
 $g=[Drawing.Graphics]::FromImage($im)
 try{
  $g.CompositingMode=[Drawing.Drawing2D.CompositingMode]::SourceOver
  $g.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::HighQuality
  $g.DrawImage($mark,[Drawing.Rectangle]::new(2445,1598,166,74))
 }finally{$g.Dispose()}
 $im.Save($Destination,[Drawing.Imaging.ImageFormat]::Png)
}finally{$mark.Dispose();$im.Dispose()}
