S="C:/Users/Terry/AppData/Local/Temp/claude/s/290414211165/scratchpad/gw"; cd $S
VR=~/Documents/Dash_Tools/bin/visual-review.exe; REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/frosty-bardeen-df00f1"
d=$1; shift; mkdir -p $d/png
for f in "$@"; do "$VR" render-svg $d/$f.svg --fonts "$REPO/assets/fonts" --out $d/png >/dev/null 2>&1
case $f in R22_H*) r=1040,1540,1760,400;; R22_K*) r=1320,1565,1200,540;; *) r=1200,1515,1440,560;; esac
"$VR" crop $d/png/$f.png --region $r --out $d/png/${f}_env.png 2>&1 | tail -1 | cut -c1-90; done
