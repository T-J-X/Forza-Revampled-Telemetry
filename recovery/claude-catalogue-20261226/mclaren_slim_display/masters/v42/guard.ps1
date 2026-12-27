param([Parameter(Mandatory)][string]$Release,[Parameter(Mandatory)][string]$Label,[Parameter(Mandatory)][string]$Selection,[Parameter(Mandatory)][string]$DashName,[Parameter(Mandatory)][string]$HomeDir,[Parameter(Mandatory)][string]$WorkDir,[Parameter(Mandatory)][string]$Checksum)
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Get-Location).Path)
if ($root -ne [IO.Path]::GetFullPath($WorkDir)) {throw "unexpected current folder $root"}
if (-not (Test-Path "D:\FH6\LAYOUT.md")) {throw 'disk missing'}
$head = git rev-parse HEAD
if (!$head.StartsWith($Label)) {throw "wrong branch head $head"}
$exe = Join-Path $Release "asset-forge.exe"
if ((Get-FileHash $exe).Hash -ne $Checksum) {throw 'release checksum changed'}
if ((git status --porcelain -- "tools/asset-forge/src/recipes/$DashName.rs" "tools/asset-forge/src/recipes/$DashName")) {throw 'recipe has changed'}
$files = @("assets/ASSETS.md","assets/assets.json","assets/contact-sheet.html","assets/forge.lock.json")
if (git status --porcelain -- @files) {throw 'modified ledgers before render'}
$bk = Join-Path $HomeDir ("archive\forge-" + $Label + "-" + $Selection + "-" + [DateTime]::UtcNow.ToString("yyyyMMddHHmmssfff"))
[void][IO.Directory]::CreateDirectory($bk)
foreach ($p in $files) {
    $item = Get-Item -LiteralPath $p
    if ($item.LinkType) {throw "unexpected link at $p"}
    [IO.File]::Copy($item.FullName,(Join-Path $bk $item.Name),$false)
}
$opts = @("--masters",$DashName,"build","--set",$DashName)
if ($Selection -ne 'all') {$opts += @("--only",$Selection)}
$result = 1
try {
    & $exe @opts
    $result = $LASTEXITCODE
} finally {
    foreach ($p in $files) {
        $original = Join-Path $bk (Split-Path $p -Leaf)
        $dest = Join-Path $root $p
        if ((Get-FileHash $original).Hash -ne (Get-FileHash $dest).Hash) {
            [IO.File]::Copy($dest,($original + '.generated'),$false)
            [IO.File]::Copy($original,$dest,$true)
        }
    }
    if (git status --porcelain -- @files) {throw "check generated files in $bk"}
}
exit $result
