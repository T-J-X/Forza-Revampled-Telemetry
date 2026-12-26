set -e
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SC=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto
node all.mjs $SC/t2a 1 48 '{"plate":"carbon"}'
node all.mjs $SC/t2b 1 48 '{"plate":"geneva"}'
