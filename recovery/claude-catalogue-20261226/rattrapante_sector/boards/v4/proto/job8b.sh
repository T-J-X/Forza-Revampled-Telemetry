# The Blender half of job8.sh (its SDXL half is done): one launch of 13 variants.
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto || exit 1
P=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto
node look8.mjs $P/t8 $P/ply4; echo "EXIT $?"; ls $P/t8/*/beauty_0.png | wc -l
