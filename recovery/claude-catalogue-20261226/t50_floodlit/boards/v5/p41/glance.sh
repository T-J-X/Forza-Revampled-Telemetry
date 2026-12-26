#!/bin/bash
# glance.sh <state> ...: the 960x540 blur gate on board v5. Each zone is the figure plus 8 px of its own ground.
VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"; W="D:/FH6/dashes/t50_floodlit/boards/v5/p41"
cd "$(dirname "$0")"; for s in "$@"; do echo "== $s"
if [ "${s:0:2}" = 07 ]; then D="--zone redzone:1980,1582,52,50:3"; else D="--zone redzone:2008,1598,52,48:3"; fi
D="$D $(node zones.mjs "${s%_D[IA]*}" full)"
"$VR" glance "$W/full_${s}.png" --zone gear:1866,1727,108,116:7 --zone speed:1524,1806,122,56:4.5 --zone power:2404,1852,84,48:4.5 --zone temps:1318,1832,56,40:4.5 --zone peak:2464,1922,66,40:4.5 --zone gval:2256,1968,64,46:4.5 --zone rpm:1866,1872,110,40:2.5 --zone tyretemp:1884,1658,72,46:2.5 --zone mph:1544,1858,80,40:2.5 --zone hp:2482,1868,46,34:2.5 --zone peakcap:2376,1924,80,38:2.5 --zone tstat:1318,1994,200,40:2.5 --zone degf:1322,1882,48,42:2.5 --zone gcap:2308,1962,36,36:2.5 $D --out "$W/check/${s}" 2>&1 | grep "^zone [a-z0-9]* " | sed -E "s#at .*: bright#bright#; s#, needs #  needs #" | cut -c1-100; done
