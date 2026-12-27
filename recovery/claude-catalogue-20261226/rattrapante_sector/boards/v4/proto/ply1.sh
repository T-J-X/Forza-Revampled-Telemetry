set -e
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto
node comfy.mjs $SC/ply/layout_cockpit.png $SC/ply cockpit '[{"denoise":0.35,"seed":50031},{"denoise":0.5,"seed":50031},{"denoise":0.62,"seed":50032}]'
