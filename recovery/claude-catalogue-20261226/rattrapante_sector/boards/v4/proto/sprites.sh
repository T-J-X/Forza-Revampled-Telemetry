# One hold of the local lane: SDXL draws both views' ply layouts (denoise 0.5, 4x), then every sprite in Blender. The maps are CPU work and run beside the GPU's next job.
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto; S=$SC/sprites; mkdir -p $S; J='[{"denoise":0.5,"seed":50031,"up":true}]'
node comfy.mjs $SC/ply3/layout_cockpit.png $SC/ply3 cockpit "$J" || echo "comfy cockpit failed"
(test -f $SC/ply3/sdxl_cockpit_d50_s50031_4x.png && node ply.mjs cockpit $SC/ply 1 $SC/ply3/sdxl_cockpit_d50_s50031_4x.png) & M1=$!
node comfy.mjs $SC/ply3/layout_hood.png $SC/ply3 hood "$J" || echo "comfy hood failed"
wait $M1
(test -f $SC/ply3/sdxl_hood_d50_s50031_4x.png && node ply.mjs hood $SC/ply 1 $SC/ply3/sdxl_hood_d50_s50031_4x.png) & M2=$!
node sprites.mjs $S 96 cockpit; E1=$?
wait $M2
node sprites.mjs $S 96 hood; echo "EXIT cockpit $E1 hood $?"
