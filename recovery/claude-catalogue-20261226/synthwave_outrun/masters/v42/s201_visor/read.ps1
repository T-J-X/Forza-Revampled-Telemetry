param([string]$Stem,[int]$Count)
$ErrorActionPreference='Stop'
$trial=$PSScriptRoot;$q=Split-Path $trial -Parent
$proof="$q\exact130\proof.exe"
if((Get-FileHash $proof).Hash -ne "3A1A789C66E315B23CCCE711EC7A5F5AE203843732E9B678817E117AA428DDD0"){throw 'wrong exe'}
$env:SYNTH_KEYS="$trial\jobs.txt"
if(Test-Path $env:SYNTH_KEYS){throw "existing jobs"}
$env:RAYON_NUM_THREADS=1;$env:OPENBLAS_NUM_THREADS=1;$env:OMP_NUM_THREADS=1
$files=@(Get-ChildItem "$trial\keys" -Recurse -File -Filter 'beauty_?.png'|Sort-Object FullName)
if ($files.Count -ne $Count) {throw 'wrong count'}
$outputs=@();$lines=@()
foreach ($src in $files){
 $i=$src.BaseName[-1]
 $outPath="$($src.DirectoryName)\$($Stem)_k$i.png"
 $lines+="$i|$($src.FullName)|$outPath";$outputs+=$outPath
}
[IO.File]::WriteAllLines($env:SYNTH_KEYS,$lines)
& $proof native_lighting_proof --nocapture --test-threads=1 *> "$trial\exact.log"
if($LASTEXITCODE){throw 'proof'}
if(@(Get-Content "$trial\exact.log"|Select-String '^KEY ').Count -ne $Count){throw 'failed proof'}
Get-Content "$trial\exact.log" |Select-String '^KEY |^PROOF ' |ForEach-Object {$_.Line -replace '^(.+?max [\d.]+),.*$','$1'}
python -I "$trial\read.py" @outputs 2>&1 | Tee-Object "$trial\readings.log";if($LASTEXITCODE){throw 'readings'}
