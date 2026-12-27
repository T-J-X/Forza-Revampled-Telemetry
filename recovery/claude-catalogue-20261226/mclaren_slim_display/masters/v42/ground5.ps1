$ErrorActionPreference='Stop'
$dir=$PSScriptRoot
Add-Type -AssemblyName System.Drawing
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$env:RAYON_NUM_THREADS='1';$env:OMP_NUM_THREADS='1';$env:OPENBLAS_NUM_THREADS='1'
$points=Get-Content -Raw "$dir\cabin-coordinates.json"|ConvertFrom-Json
$dest=Join-Path $dir 'pearl'
$cx=1920;$cy=1795
function Get-SportCurve {
  param($pts)
  $p=[Drawing.Drawing2D.GraphicsPath]::new()
  $coords=[Drawing.PointF[]]::new($pts.Count)
  for($j=0;$j -lt $pts.Count;$j++){
    $coords[$j]=[Drawing.PointF]::new($cx+$pts[$j][0],$cy+$pts[$j][1])
  }
  $p.AddPolygon($coords)
  return $p
}
$rim=Get-SportCurve $points.outer
$aperture=Get-SportCurve $points.inner
$src=[Drawing.Image]::FromFile("$dest\sport_cruise.png")
$case=[Drawing.Bitmap]::new(3840,2160,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g=[Drawing.Graphics]::FromImage($case)
$g.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::AntiAlias
$fill=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.Point]::new(1510,$cy-286),[Drawing.Point]::new(1880,$cy+400),[Drawing.Color]::FromArgb(52,53,58),[Drawing.Color]::FromArgb(10,11,14))
$fill.WrapMode=[Drawing.Drawing2D.WrapMode]::TileFlipXY
$edge=[Drawing.Pen]::new([Drawing.Color]::FromArgb(71,73,79),1.65)
$liner=[Drawing.Pen]::new([Drawing.Color]::FromArgb(11,12,14),3.4)
$g.FillPath($fill,$rim)
$g.DrawPath($edge,$rim)
$g.DrawPath($liner,$aperture)
$g.SetClip($aperture)
$g.FillRectangle([Drawing.Brushes]::Black,1200,1515,1440,560)
$g.Dispose()
$rim.Dispose();$aperture.Dispose();$edge.Dispose();$liner.Dispose();$fill.Dispose();$src.Dispose()
$case.Save("$dest\ground5.png",[Drawing.Imaging.ImageFormat]::Png)
$case.Dispose()
