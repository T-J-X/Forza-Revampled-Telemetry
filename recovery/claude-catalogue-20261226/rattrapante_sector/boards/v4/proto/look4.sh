set -e
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto
node all.mjs $SC/t4 2 96 '{"plate":"ply","track":"ply","rigs":[{"rig":"studio"},{"rig":"studio","az":-160}]}'
node all.mjs $SC/t4h 1 96 '{"view":"hood","track":"ply","rigs":[{"rig":"studio"}]}'
