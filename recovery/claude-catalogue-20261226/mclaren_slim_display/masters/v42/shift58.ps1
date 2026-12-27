param([string]$Output)
$ErrorActionPreference='Stop'
$here=$PSScriptRoot
$base=(Resolve-Path "$here\..\..\boards").Path
$src="$base\v4_2_codex\seating361"
[void][IO.Directory]::CreateDirectory($Output)
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$env:RAYON_NUM_THREADS=1
Add-Type -AssemblyName System.Drawing
$caps=@(Get-Content -Raw "$here\edges.json"|ConvertFrom-Json)+@(Get-Content -Raw "$here\compact-edges.json"|ConvertFrom-Json)
function New-AperturePath($Points,$Cy){
 $p=[Drawing.Drawing2D.GraphicsPath]::new()
 $array=[Drawing.PointF[]]::new($Points.Count)
 for($j=0;$j -lt $Points.Count;$j++){$array[$j]=[Drawing.PointF]::new(1920+$Points[$j][0],$Cy+$Points[$j][1])}
 $p.AddPolygon($array)
 return $p
}
function Get-BoardContext($art){
 $ctx=[Drawing.Graphics]::FromImage($art)
 $ctx.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::AntiAlias
 $ctx.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
 $ctx.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::Half
 return $ctx
}
function New-BoardFrame {return [Drawing.Bitmap]::new(3840,2160,[Drawing.Imaging.PixelFormat]::Format32bppArgb)}
function New-Emitter([string]$dye,[double]$drive){
 $srgb=foreach($ix in 0,2,4){
   $u=[convert]::ToInt32($dye.Substring($ix,2),16)/255.
   $y=if($u -lt .04045){$u/12.92}else{[Math]::Pow(($u+.055)/1.055,2.4)}
   $y*=$drive
   $v=if($y -lt .0031308){12.92*$y}else{1.055*[Math]::Pow($y,1./2.4)-.055}
   [int]([math]::Round($v*255))
 }
 [Drawing.Color]::FromArgb($srgb[0],$srgb[1],$srgb[2])
}
$work=$Output
foreach($stage in 'before','shift','limiter','limiter_off'){
 $source=if($stage -eq 'before'){'shift'}else{$stage}
 $Output="$work\$stage"
 [void][IO.Directory]::CreateDirectory($Output)
 foreach($view in 'Sport','Track','Folded','Compact'){
 $cx=1920;$windows=$null
 switch($view){
  'Sport'  {$part='cockpit';$cy=1795;$image="$base\v4_2_codex\draft\v41_cockpit_$source.png";$area=@(330,-241.25,282.5,75);$windows=@(@(-376,84,104,34),@(343,97,230,38))}
  'Track'  {$part='track';$cy=1740;$image="$base\v4_2_codex\review\post_r0\v42_hood_$source.png";$area=@(338,-144,202,36);$windows=@(@(-365,106,98,30),@(-477,105,60,30),@(258,14,58,31),@(579,14,61,31))}
  'Folded' {$part='strip';$cy=1740;$image="$base\v4_2_codex\review\post_r0\v42_slim_$source.png";$area=@(414,98,144,52)}
  'Compact'{$part='compact';$cy=1795;$image="$base\v4_2_codex\draft\v41_compact_$source.png";$area=@(208,-236,376,76)}
 }
 $caseShape=$caps|Where-Object name -eq $part
 if($caseShape.w.Count -ne 4096){throw "shape $part"}
 $ap=New-AperturePath $caseShape.w $cy
 $hull=New-AperturePath $caseShape.o $cy
 $bevelPath=[Drawing.PointF[]]::new(4096)
 $trim=if($part -eq 'strip'){4.1}else{4.8}
 for($i=0;$i -lt 4096;$i++){
   $x,$y=$caseShape.w[$i];$a,$b=$caseShape.o[$i]
   $dx=$a-$x;$dy=$b-$y;$s=[math]::Min(.37,$trim/[math]::Max(1.,[math]::Sqrt($dx*$dx+$dy*$dy)))
   $bevelPath[$i]=[Drawing.PointF]::new((1920+$x+$s*$dx),($cy+$y+$s*$dy))
 }
 $bevel=[Drawing.Drawing2D.GraphicsPath]::new()
 $bevel.AddPolygon($bevelPath)
 $layer=New-BoardFrame
 $ctx=Get-BoardContext $layer
 $ctx.Clear([Drawing.Color]::Black)
 $original=[Drawing.Image]::FromFile($image)
 if($original.Width -eq 3840){$ctx.DrawImageUnscaled($original,0,0)}
 else{$ctx.DrawImageUnscaled($original,[int](1920-$original.Width/2),[int]($cy-$original.Height/2))}
 if($windows){
  $native=[IO.File]::ReadAllText("$here\$view-native.svg").Replace('scale(.74)','scale(1)')
  [IO.File]::WriteAllText("$Output\$view-type.svg",$native,[Text.UTF8Encoding]::new($false))
  & $vr render-svg "$Output\$view-type.svg" --out "$Output\$view-type.png" > "$Output\$view-type.txt"
  if($LASTEXITCODE){throw 'type layer'}
  $new=[Drawing.Bitmap]::FromFile("$Output\$view-type.png")
  foreach($r in $windows){
    $x,$y,$w,$h=$r;$rect=[Drawing.Rectangle]::new($cx+$x,$cy+$y,$w,$h)
    $ctx.FillRectangle([Drawing.Brushes]::Black,$rect)
    $ctx.DrawImage($new,$rect,$rect,[Drawing.GraphicsUnit]::Pixel)
  }
  $new.Dispose()
 }

 if($view -eq 'Sport'){
    # Reserve the whole earlier manufacturer's wordmark box within
    # the dark matrix. The supplied pearl is narrower than that box.
    $ctx.FillRectangle([Drawing.Brushes]::Black,2246,1566,292,49)
 }
 if($view -in 'Folded','Track'){
   $gain=if($stage -eq 'before'){.55}elseif($stage -eq 'shift'){1.}else{.60}
   if($view -eq 'Track'){
     $left=-282;$step=188.;$height=22;$row=-153;$dyes=@('43c657','ff5445','45a8ff')
   }else{
     $left=-430;$step=608./3.;$height=18;$row=90;$dyes=@('45c85b','ff5445','5ab9ff')
   }
   # Reset the exact LED rail before the three beds. Avoid carrying a
   # fractional border of blue into the preceding frame from the sample.
   $ctx.FillRectangle([Drawing.Brushes]::Black,[int](1920+$left),[int]($cy+$row),[int]($step*3),$height)
   for($i=0;$i -lt 3;$i++){
     $color=New-Emitter $dyes[$i] $gain
     if($i -eq 2 -and $stage -eq 'before'){$color=[Drawing.Color]::FromArgb(7,26,48)}
     $brush=[Drawing.SolidBrush]::new($color)
     $ctx.FillRectangle($brush,[single](1920+$left+$step*$i+.75),[single]($cy+$row),[single]($step-1.5),[single]$height)
     $brush.Dispose()
   }
 }
 if($stage -in 'before','shift'){
   $sheet=[Drawing.Image]::FromFile("$work\$view-$stage-ink.png")
   # render-svg flattens on black. Copy just the stationary gear cell.
   $box=switch($view){
     'Sport'  { [Drawing.Rectangle]::new(1828,1727,184,144) }
     'Compact'{ [Drawing.Rectangle]::new(1806,1705,228,180) }
     'Track'  { [Drawing.Rectangle]::new(1810,1711,174,134) }
     'Folded' { [Drawing.Rectangle]::new(1353,1831,118,72) }
   }
   $ctx.DrawImage($sheet,$box,$box,[Drawing.GraphicsUnit]::Pixel)
   $sheet.Dispose()
 }
 $ctx.Dispose()
 $layer.Save("$Output\$view-base.png",[Drawing.Imaging.ImageFormat]::Png);$layer.Dispose()
 & "$here\badge60.exe" "$Output\$view-base.png" "$Output\$view-ink.png" $view 1 1920 $cy .50 @area
 if($LASTEXITCODE){throw 'badge'}
 $page=[Drawing.Bitmap]::FromFile("$Output\$view-ink.png")
 $rim=[Drawing.Bitmap]::FromFile("$src\$view-off.png")
 foreach($state in 'on'){
    $frame=New-BoardFrame
    $ctx=Get-BoardContext $frame
    if($state -eq 'on'){
      $ghost=[Drawing.Bitmap]::FromFile("$src\$view-on.png");$ctx.SetClip($hull);$ctx.DrawImageUnscaled($ghost,0,0);$ctx.ResetClip();$ghost.Dispose()
      if($original.Width -eq 3840){
        $ctx.SetClip($hull)
        $ctx.DrawImageUnscaled($original,0,0)
        $ctx.ResetClip()
      }
    }
    $ctx.SetClip($bevel)
    $ctx.DrawImageUnscaled($rim,0,0)
    $ctx.ResetClip()
    $ctx.SetClip($ap)
    $ctx.DrawImageUnscaled($page,0,0)
    $ctx.Dispose()
    $frame.Save("$Output\$view-$state.png",[Drawing.Imaging.ImageFormat]::Png);$frame.Dispose()
 }
 $page.Dispose();$original.Dispose();$rim.Dispose();$bevel.Dispose();$ap.Dispose();$hull.Dispose()
 Write-Output "$stage $view ready"
}
}
