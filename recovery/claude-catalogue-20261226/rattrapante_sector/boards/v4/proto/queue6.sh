# one ticket at a time: the cockpit, then the hood
G="$HOME/Documents/Dash_Tools/bin/gpu-lock.exe"; J='D:\FH6\dashes\rattrapante_sector\boards\v4\proto\job6.sh'
"$G" run --thread RattrapanteSector --job "board v4: every cockpit part under the chosen light (one Blender launch, ~4 min)" --lane local --priority merge --minutes 5 --wait-minutes 240 -- "C:/Program Files/Git/bin/bash.exe" "$J" cockpit
"$G" run --thread RattrapanteSector --job "board v4: the hood's parts under the chosen light (one Blender launch, ~2 min)" --lane local --priority merge --minutes 4 --wait-minutes 240 -- "C:/Program Files/Git/bin/bash.exe" "$J" hood
