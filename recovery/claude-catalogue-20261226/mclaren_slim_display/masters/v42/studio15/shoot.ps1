param([string]$Exe,[string]$Study,[string]$Repo,[switch]$Check)
$ErrorActionPreference='Stop'
if(!(Test-Path 'D:\FH6\LAYOUT.md')){throw 'Disk missing'}
if([IO.Path]::GetFullPath((Get-Location).Path) -ne [IO.Path]::GetFullPath($Repo)){throw 'wrong worktree'}
$env:RAYON_NUM_THREADS='2';$env:OPENBLAS_NUM_THREADS='1';$env:OMP_NUM_THREADS='1'
$matrix=Get-Content "$Study\settings.json" -Raw|ConvertFrom-Json -AsHashtable
if((Get-FileHash $Exe).Hash -ne $matrix.exe){throw 'release'}
if((git rev-parse HEAD).Substring(0,8) -ne $matrix.head){throw 'changed head'}
foreach($entry in $matrix.scenes.GetEnumerator()){
 $plate=$entry.Key
 $src=Join-Path "$Study\scenes" "$plate.json"
 if(!(Select-String -LiteralPath "$Study\scenes\hashes.txt" -SimpleMatch "$((Get-FileHash -LiteralPath $src).Hash)  $plate.json")){throw "unknown scene $plate"}
 $params1=@("hero-scene",$src,(Join-Path $Study $plate),"--samples","40","--level","live")
 if($Check){$params1+='--check'}
 foreach($variant in $entry.Value.GetEnumerator()){
  $params1+=@('--try',$variant.Key)
  foreach($p in $variant.Value.GetEnumerator()){
   $params1+=@('--set',($p.Key+'='+ (ConvertTo-Json -InputObject $p.Value -Compress)))
  }
 }
 & $Exe @params1
 if($LASTEXITCODE){throw "study $plate"}
}
