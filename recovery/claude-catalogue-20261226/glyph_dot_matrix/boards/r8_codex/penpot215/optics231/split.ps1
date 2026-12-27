param([string]$Board)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$planes=Get-Content "$PSScriptRoot\zones.json" -Raw|ConvertFrom-Json
$states=Get-Content "$Board\states.json" -Raw|ConvertFrom-Json
foreach ($state in $states) {
 $name=$state.file
 $frame=[Drawing.Bitmap]::FromFile("$Board\$name.png")
 try {
  $i=0
  foreach($plane in $planes) {
   $x,$y,$w,$h=$plane.b
   $box=[Drawing.Rectangle]::new([int]$x,[int]$y,[int]$w,[int]$h)
   $part=$frame.Clone($box,[Drawing.Imaging.PixelFormat]::Format24bppRgb)
   try{$part.Save("$PSScriptRoot\zones\$name-$i.png",[Drawing.Imaging.ImageFormat]::Png)}
   finally{$part.Dispose()}
   $i++
  }
 }finally{$frame.Dispose()}
}
