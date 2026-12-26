param([string]$Plan)
$ErrorActionPreference="Stop"
Add-Type -AssemblyName System.Drawing
$info=Get-Content $Plan -Raw |ConvertFrom-Json
$sheet=[Drawing.Bitmap]::new([int]$info.w,[int]$info.h)
$g=[Drawing.Graphics]::FromImage($sheet)
$big=[Drawing.Font]::new("Segoe UI Semibold",23,[Drawing.GraphicsUnit]::Pixel)
$face=[Drawing.Font]::new("Segoe UI Semibold",17,[Drawing.GraphicsUnit]::Pixel)
$note=[Drawing.Font]::new("Segoe UI",15,[Drawing.GraphicsUnit]::Pixel)
try{
$g.Clear([Drawing.Color]::FromArgb(15,17,21))
$g.TextRenderingHint=[Drawing.Text.TextRenderingHint]::AntiAliasGridFit
$g.DrawString($info.title,$big,[Drawing.Brushes]::White,14,11)
$g.DrawString($info.note,$note,[Drawing.Brushes]::LightGray,14,45)
$g.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::Half
foreach($cell in $info.items){
 $path=$cell[0];$label=$cell[1];$x=[int]$cell[2];$y=[int]$cell[3];$sx=[int]$cell[4];$sy=[int]$cell[5];$w=[int]$cell[6];$h=[int]$cell[7];$zoom=[double]$cell[8]
 $g.DrawString($label,$face,[Drawing.Brushes]::White,$x,($y-28))
 $g.InterpolationMode=if($zoom -lt 1){[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic}else{[Drawing.Drawing2D.InterpolationMode]::NearestNeighbor}
 $im=[Drawing.Bitmap]::FromFile($path)
 try{
 if($sx -lt 0 -or $sy -lt 0 -or $sx+$w -gt $im.Width -or $sy+$h -gt $im.Height -or $x+$w*$zoom -gt $sheet.Width -or $y+$h*$zoom -gt $sheet.Height){throw "bounds $label"}
 $g.FillRectangle([Drawing.Brushes]::Black,$x,$y,[int]($w*$zoom),[int]($h*$zoom))
 $g.DrawImage($im,[Drawing.Rectangle]::new($x,$y,[int]($w*$zoom),[int]($h*$zoom)),[Drawing.Rectangle]::new($sx,$sy,$w,$h),[Drawing.GraphicsUnit]::Pixel)
 }finally{$im.Dispose()}
}
$doc=Join-Path (Split-Path -Parent $Plan) $info.file
if(Test-Path -LiteralPath $doc){throw 'existing sheet'}
$sheet.Save($doc,[Drawing.Imaging.ImageFormat]::Png)
}finally{$note.Dispose();$face.Dispose();$big.Dispose();$g.Dispose();$sheet.Dispose()}
