# One short hold of the card: every picture of both views with the parts of geo4 under the final light, film9 (about 2 min; finished ones are skipped).
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto; S=$SC/sprites7; mkdir -p $S
node sprites4.mjs $S 96 all; echo "EXIT $?"; ls $S | tr '\n' ' '
