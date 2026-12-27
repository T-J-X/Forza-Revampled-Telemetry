param([string]$Stage="all")
$ErrorActionPreference="Stop"
Add-Type -AssemblyName System.Drawing
$env:RAYON_NUM_THREADS='1'
$dir=$PSScriptRoot
$sheetRoot=Join-Path $dir 'ref4i'
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$specs=@(
    @{id="gtr"; source="D:\FH6\orchestrators\scrim\compact\gtr_box_1to1.png";box=@(160,90,1280,720);s=526/1200;cx=801;cy=480.5;pad=4},
    @{id="legacy";source="D:\FH6\osd\plate-study\renders_game\plate-study\subaru_legacy\fill100lip_plate.png";box=@(240,300,1450,816);s=0.674;cx=964;cy=768;pad=8}
)
$notes=@()
foreach($car in $specs){
    $photo=[Drawing.Image]::FromFile($car.source)
    $x0,$y0,$w,$h=$car.box
    $sizeX=[int][Math]::Round(1200*$car.s);$sizeY=[int][Math]::Round(540*$car.s)
    $rx=[int][Math]::Round($car.cx-$x0-$sizeX/2);$ry=[int][Math]::Round($car.cy-$y0-$sizeY/2)
    $states=if($Stage -eq "trial"){@("limiter")}else{@('cruise','shift','limiter')}
    foreach($state in $states){
        $stem=Join-Path $sheetRoot ($car.id+'_fit_'+$state)
        $img=Join-Path $dir ("r4i\compact_"+$state+".svg")
        $svg=[IO.File]::ReadAllText($img)
        $s=$car.s.ToString('R',[CultureInfo]::InvariantCulture)
        $ox=1920+($sizeX%2)*.5;$oy=1080+($sizeY%2)*.5
        $svg=$svg.Replace("translate(1920 1795)","translate($ox $oy) scale($s)")
        if(!$svg.Contains("scale($s)")){throw 'layout anchor missing'}
        [IO.File]::WriteAllText("$stem.svg",$svg,[Text.UTF8Encoding]::new($false))
        & $vr render-svg "$stem.svg" --out ($stem+'_render.png') | Out-Null
        if($LASTEXITCODE){throw "render"}
        & (Join-Path $dir 'wordmark.exe') ($stem+'_render.png') ($stem+'_pearl.png') compact $s $ox $oy '.295'
        if($LASTEXITCODE){throw 'badge'}
        $screen=[Drawing.Image]::FromFile(($stem+'_pearl.png'))
        $canvas=[Drawing.Bitmap]::new($w,$h)
        $g=[Drawing.Graphics]::FromImage($canvas)
        $g.DrawImageUnscaled($photo,(-$x0),(-$y0))
        $p=$car.pad
        $ellipse=[Drawing.Drawing2D.GraphicsPath]::new()
        $dia=[int][Math]::Round(160*$car.s+2*$p)
        $xL=$rx-$p;$xR=$rx+$sizeX+$p-$dia;$yT=$ry-$p;$yB=$ry+$sizeY+$p-$dia
        $ellipse.AddArc($xL,$yT,$dia,$dia,180,90);$ellipse.AddArc($xR,$yT,$dia,$dia,270,90);$ellipse.AddArc($xR,$yB,$dia,$dia,0,90);$ellipse.AddArc($xL,$yB,$dia,$dia,90,90);$ellipse.CloseFigure()
        $g.SmoothingMode='AntiAlias'
        $g.FillPath([Drawing.Brushes]::Black,$ellipse)
        $g.SetClip($ellipse)
        $g.DrawImageUnscaled($screen,[int]($rx-($ox-$sizeX/2)),[int]($ry-($oy-$sizeY/2)))
        $g.ResetClip()
        $canvas.Save("$stem.png",[Drawing.Imaging.ImageFormat]::Png)
        $caps=((176,92,52,44,44) | ForEach-Object {[Math]::Round($_*$car.s,2)}) -join ' '
        $row="$($car.id) $state   "+$sizeX+" x "+$sizeY+"   at "+$rx+","+$ry+"   caps "+$caps+"   warning "+[Math]::Round(38*$car.s,2)+" px wide"
        Write-Output $row
        $notes+=$row
        $ellipse.Dispose();$g.Dispose();$screen.Dispose();$canvas.Dispose()
    }
    $photo.Dispose()
}
$notes | Set-Content "$sheetRoot\install.txt"
