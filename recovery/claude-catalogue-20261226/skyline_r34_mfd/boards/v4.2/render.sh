# bash render.sh [name-start ...]: write the SVGs, render them four at a time, crop each envelope
cd /d/FH6/dashes/skyline_r34_mfd/boards/v4.2 && node gen42.mjs "$@" || exit 1
B=D:/FH6/dashes/skyline_r34_mfd/boards/v4.2; export B VR=~/Documents/Dash_Tools/bin/visual-review.exe; cd /c/Users/Terry/Documents/fh6-worktrees/slot-5-r34
L=""; for n in "$@"; do for s in $B/svg/$n*.svg; do L="$L $s"; done; done; [ -z "$L" ] && L=$(ls $B/svg/*.svg)
one() { b=$(basename "$1" .svg); "$VR" render-svg "$1" --out $B/png 2>&1 | grep -i "warn\|error"; "$VR" crop $B/png/$b.png --region 1190,1505,1460,580 --out $B/check/env_$b.png >/dev/null; }
export -f one; echo $L | tr ' ' '\n' | xargs -P 4 -I{} bash -c 'one {}'
