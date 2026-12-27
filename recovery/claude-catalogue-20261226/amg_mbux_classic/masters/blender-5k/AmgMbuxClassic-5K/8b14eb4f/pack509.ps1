param([string]$HiRoot,[string]$Dest,[string]$Cam,[string]$Record,[string]$Script)
$ErrorActionPreference="Stop"
$blender="$env:USERPROFILE\Documents\Dash_Tools\blender-5.3.0-windows-x64\blender.exe"
if(!(Test-Path -LiteralPath $blender)){throw 'Blender missing'}
if(!(Test-Path "$HiRoot\finished\outputs.sha256")){throw 'need assembled plates'}
[void][IO.Directory]::CreateDirectory($Dest)
foreach($phase in 'pack','verify'){
 $log="$Dest\$Cam-$phase.log"
 if(Test-Path -LiteralPath $log){throw "existing $log"}
 & $blender -b --factory-startup --disable-autoexec --python-exit-code 21 -P "$Script" -- "$HiRoot" "$Dest" "$Cam" "$Record" "$phase" *> "$log"
 $r=$LASTEXITCODE;Get-Content "$log" -Tail 6
 if($r -or (Select-String -Pattern 'Traceback|ERROR.+[Mm]emory' -LiteralPath "$log")){throw "$phase $r"}
}
if(@(Get-ChildItem "$Dest\*-$Cam.json").Count -ne 1){throw 'manifest'}
