param([string]$Exe,[string]$Parent,[string]$Study,[string]$Repo,[switch]$Check)
$ErrorActionPreference='Stop'
if(!(Test-Path 'D:\FH6\LAYOUT.md')){throw 'Disk missing'}
if((Get-FileHash $Exe).Hash -ne '206C656AFA69C034368C929E6EFE52E715DA41937CCE3E8F93F70C8CA0090550'){throw 'release'}
if([IO.Path]::GetFullPath((Get-Location).Path) -ne [IO.Path]::GetFullPath($Repo)){throw 'wrong worktree'}
$env:RAYON_NUM_THREADS='2';$env:OPENBLAS_NUM_THREADS='1'
function Invoke-LightTest([string]$Plate,[double]$Span,[string[]]$Settings){
 $src=Join-Path $Parent ("hero_mclaren_slim_display_42_"+$Plate+"_look.json")
 $folder=Join-Path $Study $Plate
 $w=[math]::Round($Span*5.2,1);$h=[math]::Round($Span*4.0,1)
 $params1=@("hero-scene",$src,$folder,"--samples","36")
 if($Check){$params1+='--check'}
 foreach($i in $Settings){
   $params1+=@('--try',$i)
   $changes=switch($i){
    'diffuse' {@('rigs.exposure=-2.0',"rigs.sky.size=[$w,$h]",'rigs.sky.el=81','rigs.sky.power=0.165','materials.ar_cover_glass.rough=0.080')}
    'raking' {@('rigs.exposure=-1.65',"rigs.sky.size=[$w,$h]",'rigs.sky.el=81','rigs.sky.power=0.16','rigs.key.az=-148','rigs.key.el=34','rigs.sky2.power=0.023','rigs.cyc_s.power=0.12','rigs.cyc_n.power=0.25','materials.ar_cover_glass.rough=0.092','materials.black_polariser.spec=0.033','materials.edge_glint.rough=0.14')}
    'brow' {@('rigs.exposure=-1.55',"rigs.sky.size=[$w,$h]",'rigs.sky.el=81','rigs.sky.power=0.16','rigs.key.az=-148','rigs.key.el=34','rigs.sky2.power=0.023','rigs.cyc_s.power=0.12','rigs.cyc_n.power=0.25','materials.ar_cover_glass.rough=0.092','materials.black_polariser.spec=0.033','materials.edge_glint.rough=0.14','materials.clear_twilled_brow.rough=0.24')}
   }
   foreach($pair in $changes){$params1+=@('--set',$pair)}
 }
 & $Exe @params1
 if($LASTEXITCODE){throw "study $Plate"}
}
Invoke-LightTest 'binnacle' 1440 @('diffuse','raking')
Invoke-LightTest 'track' 1480 @('raking')
Invoke-LightTest 'cowl' 1480 @('brow')
