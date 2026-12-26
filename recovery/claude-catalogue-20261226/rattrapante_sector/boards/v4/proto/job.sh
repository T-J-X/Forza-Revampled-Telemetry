# One short hold of the card: the named pictures of one view with the parts of geo3 (finished ones are skipped).
# bash job.sh <cockpit|hood> <name,name,...>
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto; S=$SC/sprites5; mkdir -p $S
node sprites3.mjs $S 96 $1 $2; echo "EXIT $1 $? ($2)"; ls $S | tr '\n' ' '
