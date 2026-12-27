param([string]$Exe,[string]$Parent,[string]$Study,[string]$Repo,[switch]$Check)
$ErrorActionPreference='Stop'
if(!(Test-Path 'D:\FH6\LAYOUT.md')){throw 'Disk missing'}
if((Get-FileHash $Exe).Hash -ne '206C656AFA69C034368C929E6EFE52E715DA41937CCE3E8F93F70C8CA0090550'){throw 'release'}
if([IO.Path]::GetFullPath((Get-Location).Path) -ne [IO.Path]::GetFullPath($Repo)){throw 'wrong worktree'}
$env:RAYON_NUM_THREADS='2';$env:OPENBLAS_NUM_THREADS='1'
function Invoke-LightTest([string]$Plate,[double]$Span,[string[]]$Settings){
 $src=Join-Path $Parent ("hero_mclaren_slim_display_42_"+$Plate+"_look.json")
 $folder=Join-Path $Study $Plate
 function Select-Px([double]$Factor){ [Math]::Round($Factor*$Span,1) }
 $params1=@("hero-scene",$src,$folder,"--samples","36")
 if($Check){$params1+='--check'}
 foreach ($i in $Settings) {
  $params1+=@('--try',$i)
  $changes=@('rigs.exposure=-1.75','rigs.hdri=0.055',
   'rigs.key.az=-151','rigs.key.el=32','rigs.key.power=1.64',"rigs.key.dist=$(Select-Px 2.15)","rigs.key.size=[$(Select-Px 1.05),$(Select-Px .52)]",
   'rigs.sky.az=-112','rigs.sky.el=79','rigs.sky.power=0.133',"rigs.sky.size=[$(Select-Px 4.6),$(Select-Px 4.1)]",
   'rigs.sky2.power=0.018','rigs.cyc_n.power=0.15','rigs.cyc_s.power=0.075','rigs.cyc_e.power=0.09','rigs.cyc_w.power=0.21',
   'rigs.kick.az=-25','rigs.kick.el=23','rigs.kick.power=0.79',"rigs.kick.dist=$(Select-Px 1.6)","rigs.kick.size=[$(Select-Px 1.6),$(Select-Px 0.14)]",
   'rigs.rim.az=41','rigs.rim.el=24','rigs.rim.power=1.12',"rigs.rim.dist=$(Select-Px 1.62)","rigs.rim.size=[$(Select-Px 1.9),$(Select-Px 0.23)]",
   'materials.ar_cover_glass.rough=0.083','materials.black_polariser.spec=0.031','materials.edge_glint.rough=0.138',
   'materials.clear_twilled_brow.rough=0.32','materials.lip_land.rough=0.236',
   'materials.black_suede_return.grain=2.25','materials.black_suede_return.sheen=0.68','materials.black_suede_return.tint=[1.46,1.43,1.40]','materials.black_suede_return.tile_px=1180')
  if ($Plate -eq 'binnacle'){
   $changes+=@('materials.anthracite.color=[0.105,0.119,0.133]','materials.anthracite.rough=0.295','materials.anthracite.coat_rough=0.19','materials.turned_lip.rough=0.12','materials.turned_land.rough=0.24','materials.edge_light.rough=0.195')
  }
  if($i -eq 'edge'){
   $changes+=@('rigs.key.az=-138','rigs.key.el=28',"rigs.key.dist=$(Select-Px 1.5)",'rigs.key.power=2.25','rigs.rim.power=1.62','rigs.kick.power=0.54','materials.black_suede_return.grain=3.4','materials.black_suede_return.tile_px=1460','materials.black_suede_return.tint=[1.72,1.69,1.66]','materials.clear_twilled_brow.rough=0.35')
  }
  foreach($pair in $changes){$params1+=@('--set',$pair)}
 }
 & $Exe @params1
 if($LASTEXITCODE){throw "study $Plate"}
}
Invoke-LightTest 'binnacle' 1440 @('arc','edge')
Invoke-LightTest 'track' 1480 @('arc')
Invoke-LightTest 'cowl' 1480 @('edge')
