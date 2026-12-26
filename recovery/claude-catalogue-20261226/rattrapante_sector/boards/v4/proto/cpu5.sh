# node previews of the light variants on the processor: bash cpu5.sh <out dir> <rigs...>
O=$1; shift; mkdir -p $O
for r in "$@"; do
  node prev4.mjs $O/gold_$r.png "{\"plate\":\"ply\",\"rig\":\"$r\",\"crop\":[-430,-180,480,180],\"ss\":2,\"spp\":40,\"zoom\":2,\"gain2\":2.2,\"knee\":0.2,\"cap\":0.75}" &
  node prev4.mjs $O/move_$r.png "{\"plate\":\"ply\",\"rig\":\"$r\",\"crop\":[-340,100,480,140],\"ss\":2,\"spp\":40,\"zoom\":2,\"gain2\":2.2,\"knee\":0.2,\"cap\":0.75}" &
  wait
done
