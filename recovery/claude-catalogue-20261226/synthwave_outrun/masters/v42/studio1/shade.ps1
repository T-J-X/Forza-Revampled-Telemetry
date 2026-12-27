param([string]$Exe,[string]$Parent,[string]$Study,[string]$Repo,[switch]$Check)
$ErrorActionPreference='Stop'
if(!(Test-Path 'D:\FH6\LAYOUT.md')){throw 'Disk missing'}
if((Get-FileHash $Exe).Hash -ne '48FC14709FB55578BD8A5837B12F51BC298CBD30F9B9A15B93570EF2CE79DE11'){throw 'release'}
if([IO.Path]::GetFullPath((Get-Location).Path) -ne [IO.Path]::GetFullPath($Repo)){throw 'wrong worktree'}
$env:RAYON_NUM_THREADS='2';$env:OPENBLAS_NUM_THREADS='1'
$src=Join-Path $Parent 'hero_synthwave_outrun_r4g_cabinet.json'
if((Get-FileHash $src).Hash -ne '840CAE7915675B7ACBCC2C28524CCFFA2717DF14086E5886445EAFC954DFFC25'){throw "different scene"}
$items=(Get-Content -LiteralPath "$Study\settings.json" -Raw |ConvertFrom-Json -AsHashtable)
$params1=@("hero-scene",$src,$Study,"--samples","40")
if($Check){$params1+='--check'}
foreach($name in @('port','wash','rim','shade')){
 $params1+=@('--try',$name)
 foreach($p in $items[$name].GetEnumerator()){
  $params1+=@('--set',($p.Key+'='+ (ConvertTo-Json -InputObject $p.Value -Compress)))
 }
}
& $Exe @params1
if($LASTEXITCODE){throw "check trial"}
