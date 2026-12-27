param([string]$Thread,[string]$CaseDir,[string]$Exe,[string]$Tool)
$ErrorActionPreference='Stop'
$wait= & $Exe wait --lane penpot --thread $Thread 2>&1
$wait
$mark=[regex]::Match(($wait -join " "), 'LOCKED penpot-(\d+)\.lock')
if(!$mark.Success){throw "Check the seat"}
$n=$mark.Groups[1].Value
try {
  function Invoke-ProofFile([string]$key,[string]$output){
    node $Tool $n run --thread $Thread --file "$CaseDir\$key.js" --out "$CaseDir\$output"
    if($LASTEXITCODE){throw "Seat $n failed $key"}
    $s=[IO.File]::ReadAllText("$CaseDir\$output")
    if($s -match '(?i)wrong page|page missing|not found|syntaxerror|referenceerror|typeerror|cannot access|error executing'){throw "Check return from $key"}
  }
  $names=Get-Content -LiteralPath "$CaseDir\list.txt"
  if(!$names.Count){throw 'Missing source list'}
  $until=[datetime]::UtcNow.AddMinutes(8)
  do {
    Invoke-ProofFile 'open' 'open.txt'
    $first=[IO.File]::ReadAllText("$CaseDir\open.txt")
    if($first.Contains($Thread.Substring(6))){break}
    if($first -notmatch 'No Penpot sessions|No active Penpot|No sessions|no connection' -or [datetime]::UtcNow -gt $until){throw "Inspect seat $n. $first"}
    "waiting for the seat to open"
    Start-Sleep -Seconds 19
  }while($true)
  $page=[IO.File]::ReadAllText("$CaseDir\open.txt")
  $page.Substring(0,[Math]::Min($page.Length,180))
  if(!$page.Contains($Thread.Substring(6))){throw 'Wrong page at preflight'}
  foreach($k in $names){
    Invoke-ProofFile ('place_'+$k) ('meas\'+$k+'-made.txt')
    $data=[IO.File]::ReadAllText("$CaseDir\meas\$k-made.txt")
    if($data -notmatch '[a-fA-F0-9]{8}-[a-fA-F0-9]{4}-'){throw "No board id for $k"}
  }
  Invoke-ProofFile 'check' 'list-actual.txt'
  foreach($k in $names){
    $output='meas\'+$k+'-proof.txt'
    Invoke-ProofFile ('proof_'+$k) $output
    $r=[IO.File]::ReadAllText("$CaseDir\$output")
    $m=[regex]::Match($r,'PICBEGIN([a-zA-Z0-9+/=]+)PICEND')
    if(!$m.Success){throw "No captured export for $k"}
    $bytes=[Convert]::FromBase64String($m.Groups[1].Value)
    if($bytes.Length -lt 4096 -or $bytes[0] -ne 137){throw "Unexpected export for $k"}
    [IO.File]::WriteAllBytes("$CaseDir\export\$k.png",$bytes)
  }
}finally{& $Exe release --lane penpot --thread $Thread}
