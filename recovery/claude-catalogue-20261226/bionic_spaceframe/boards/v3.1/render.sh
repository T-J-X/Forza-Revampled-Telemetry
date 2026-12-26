#!/bin/bash
# usage: render.sh [state-prefix]: build the 4K state PNGs and their 1500x610 envelope crops
cd "$(dirname "$0")"; VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
export FH6_FONTS="${FH6_FONTS:-$USERPROFILE/Documents/FOV and Dash digtal clusters/.claude/worktrees/fervent-montalcini-04f822/assets/fonts}"
export FH6_LOGO="${FH6_LOGO:-$USERPROFILE/Documents/FOV and Dash digtal clusters/.claude/worktrees/fervent-montalcini-04f822/assets/logos/svg/porsche.svg}"
node gen31.mjs . $1 </dev/null || exit 1
for f in ${1}*_overlay.svg; do n=${f%_overlay.svg}; $VR crop $n.png --region 1170,1490,1500,610 --out crop_$n.png >/dev/null; done
