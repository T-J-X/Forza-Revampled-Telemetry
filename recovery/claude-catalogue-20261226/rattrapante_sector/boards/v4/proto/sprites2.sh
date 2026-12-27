# The scenes a first hold of the lane did not reach (finished ones are skipped). The parts that change with the movement photos
# (batons, wheel, arms, bar) wait for the marker file, so a hold never renders a half-drawn part.
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto; S=$SC/sprites5; mkdir -p $S; J='[{"denoise":0.5,"seed":50031,"up":true}]'
test -f $SC/ply3/sdxl_hood_d50_s50031_4x.png || { node comfy.mjs $SC/ply3/layout_hood.png $SC/ply3 hood "$J" && node ply.mjs hood $SC/ply 1 $SC/ply3/sdxl_hood_d50_s50031_4x.png; }
N="hand_,split_,setting_,crystal_,lume_"; P=sprites.mjs; test -f $SC/parts.ready && { N=""; P=sprites3.mjs; }
node $P $S 96 cockpit $N; E1=$?
node $P $S 96 hood $N; echo "EXIT cockpit $E1 hood $? ($P, names: ${N:-all})"
