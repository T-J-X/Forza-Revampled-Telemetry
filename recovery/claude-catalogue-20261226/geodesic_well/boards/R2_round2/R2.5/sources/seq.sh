# seq.sh GEN OUT VIEW STATE N: a moving run of the board, rendered, cropped to the envelope, audited for flashes
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/290414211165/scratchpad/gw"
VR=~/Documents/Dash_Tools/bin/visual-review.exe; F="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/frosty-bardeen-df00f1/assets/fonts"
O=$2; mkdir -p $O/svg $O/full $O/seq; SEQ="$3:$4:$5" node $1 $O/svg porsche.svg
case $3 in H) r=1040,1540,1760,400;; K) r=1320,1565,1200,540;; *) r=1200,1515,1440,560;; esac
ls $O/svg/frame_*.svg | xargs -P 3 -I{} "$VR" render-svg {} --fonts "$F" --out $O/full >/dev/null 2>&1
for f in $O/full/frame_*.png; do "$VR" crop $f --region $r --out $O/seq/$(basename $f) >/dev/null 2>&1; done
echo "$(ls $O/seq | wc -l) frames"; "$VR" flash $O/seq --out $O/flash.png 2>&1 | tail -30
