param([string]$App,[string]$Study,[string]$Subdir='read')
$ErrorActionPreference="Stop"
$out=Join-Path $Study $Subdir
if(Test-Path -LiteralPath $out){throw 'read results exist'}
[void][io.directory]::CreateDirectory($out)
$rows=@(foreach($file in Get-ChildItem -LiteralPath $Study -File -Filter '*.json'){
  $state=Get-Content -LiteralPath $file.FullName -Raw|ConvertFrom-Json -AsHashtable
  if(!$state.bounds){continue}
  $stem=$file.BaseName
  $argv=@('glance',"$Study\$stem.png",'--out',$out)
  foreach($k in $state.bounds.Keys){
   if($k -like 'light*'){continue}
   $threshold=switch($k){'gear'{7}'speed'{4.5}'force'{4.5}default{2.5}}
   $a,$b,$c,$d=$state.bounds[$k].box
   $x=[math]::Floor($a)-7;$y=[math]::Floor($b)-7;$w=[math]::Ceiling($c)-$x+7;$h=[math]::Ceiling($d)-$y+7
   $argv+=@('--zone',"${k}:${x},${y},${w},${h}:${threshold}")
  }
  & $App @argv *> "$out\$stem.log"
  $lines=Get-Content "$out\$stem.log"
  $n=0;foreach($line in $lines){
   if($line -match '^zone (\S+) at .+contrast ([.0-9]+):1, needs ([.0-9]+):1: (yes|no)'){
    $n++;[pscustomobject]@{state=$stem;zone=$matches[1];contrast=[double]$matches[2];minimum=[double]$matches[3];result=$matches[4]}
   }
  }
  if($n -ne ($argv.Length-4)/2){throw "missing zones for $stem"}
})
$rows |Export-Csv "$out\glance.csv" -NoTypeInformation
$rows |Group-Object zone|ForEach-Object{"$($_.Name)  $((($_.Group|Measure-Object -Property contrast -Minimum).Minimum))  $(@($_.Group|Where-Object result -eq 'no').Count) failed"}
"Total $($rows.Length), $(@($rows|Where-Object result -eq 'no').Count) misses"
