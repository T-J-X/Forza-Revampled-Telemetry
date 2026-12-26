param([string]$InputRoot)
$ErrorActionPreference='Stop'
$env:RAYON_NUM_THREADS=1
$vr="$env:USERPROFILE\Documents\Dash_Tools\bin\visual-review.exe"
$path="$InputRoot\carbon"
[void][IO.Directory]::CreateDirectory($path)
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @"
using System;
public static class WeaveLevels {
 public static int Sweep(byte[] lit, byte[] bare, double fraction) {
  byte[] curve = new byte[256];
  for(int i=0;i<256;i++){
   double srgb=i/255.0;
   double linear=fraction*(srgb<=.04045?srgb/12.92:Math.Pow((srgb+.055)/1.055,2.4));
   curve[i]=(byte)Math.Round(255*(linear<=.0031308?linear*12.92:1.055*Math.Pow(linear,1/2.4)-.055));
  }
  int count=0;
  for(int i=0;i<lit.Length;i+=4) {
   if (bare[i+3]!=0 || lit[i+3]==0)continue;
   for(int k=0;k<3;++k) lit[i+k]=curve[lit[i+k]];
   ++count;
  }
  return count;
 }
}
"@
$src=[Drawing.Bitmap]::FromFile("$InputRoot\Folded-on.png")
$off=[Drawing.Bitmap]::FromFile("$InputRoot\Folded-off.png")
$area=[Drawing.Rectangle]::new(1180,1770,1480,175)
$format=[Drawing.Imaging.PixelFormat]::Format32bppArgb
function Read-FrameSection([Drawing.Bitmap]$b){
 $data=$b.LockBits($area,[Drawing.Imaging.ImageLockMode]::ReadOnly,$format)
 try{
   if($data.Stride -le 0){throw 'pixel order'}
   $dst=[byte[]]::new($area.Height*$area.Width*4)
   for($j=0;$j -lt $area.Height;$j++){
    [Runtime.InteropServices.Marshal]::Copy([IntPtr]::Add($data.Scan0,($j*$data.Stride)),$dst,($j*$area.Width*4),($area.Width*4))
   }
   return ,$dst
 }finally{$b.UnlockBits($data)}
}
$arr=Read-FrameSection $src
$mask=Read-FrameSection $off
$rows=@()
foreach($value in 100,90,80,70,60,50,40,30,20,10,0){
 $buf=$arr.Clone()
 $n=[WeaveLevels]::Sweep($buf,$mask,($value/100.0))
 if($n -ne 64725){throw "mask $n"}
 $b=[Drawing.Bitmap]::new($src)
 $data=$b.LockBits($area,[Drawing.Imaging.ImageLockMode]::WriteOnly,$format)
 try{
   for($j=0;$j -lt $area.Height;$j++){
    [Runtime.InteropServices.Marshal]::Copy($buf,($j*$area.Width*4),[IntPtr]::Add($data.Scan0,($j*$data.Stride)),($area.Width*4))
   }
 }finally{$b.UnlockBits($data)}
 $col=$b.GetPixel(1792,1839)
 if($col.R -ne 255 -or $col.G -ne 84 -or $col.B -ne 69){throw "emitter"}
 $b.Save("$path\level$value.png",[Drawing.Imaging.ImageFormat]::Png);$b.Dispose()
 & $vr glance "$path\level$value.png" --zone 'redWide:1684,1821,219,36:3' --zone 'redOnly:1714,1816,161,32:3' --zone 'redBoth:1714,1818,161,42:3' --zone 'redLower:1714,1830,161,32:3' --out "$path\glance" *> "$path\level$value.txt"
 $metrics=@(Get-Content "$path\level$value.txt"|Where-Object {$_ -like 'zone * at *'} |ForEach-Object { if($_ -match 'bright ([\d.]+), dark ([\d.]+), contrast ([\d.]+):1'){$Matches[3]}})
 if($metrics.Count -ne 4){throw "measurements"}
 $item="$value,"+($metrics -join ',')
 $item
 $rows+=$item
}
$src.Dispose();$off.Dispose()
@("surround_pct,wide,above,both,below")+$rows|Set-Content "$path\sweep.csv" -Encoding utf8
& $vr sheet "$path\level100.png@1480,1790,655,120" "$path\level70.png@1480,1790,655,120" "$path\level40.png@1480,1790,655,120" "$path\level0.png@1480,1790,655,120" --cols 2 --width 1340 --labels "Surround 100%|Surround 70%|Surround 40%|No reflected light" --out "$path\red-constant.png" > "$path\sheet.txt"
