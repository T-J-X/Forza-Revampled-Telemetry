# look test 5: the corrected shapes and colours in Cycles, under the light chosen on the processor (two strengths, one swing of it) and the old studio
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto
node all4.mjs $SC/t5 2 48 '{"plate":"ply","frame":[-480,-250,800,490],"rigs":[{"rig":"film5","exposure":-5},{"rig":"film6","exposure":-5},{"rig":"film5","az":-110,"exposure":-5},{"rig":"studio","exposure":-5}]}'
echo "EXIT $?"; ls $SC/t5
