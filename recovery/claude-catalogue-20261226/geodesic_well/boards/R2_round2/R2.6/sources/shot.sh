# usage: bash shot.sh OUTDIR name... : draws both sheets of each frame, puts the hardware between them, cuts the envelope at 1:1
S="%USERPROFILE%/AppData/Local/Temp/claude/s/290414211165/scratchpad/r26b"; cd $S
VR=~/Documents/Dash_Tools/bin/visual-review.exe; F="%USERPROFILE%/Documents/FOV and Dash digtal clusters/.claude/worktrees/frosty-bardeen-df00f1/assets/fonts"; PY=~/Documents/Dash_Tools/ComfyUI_windows_portable/python_embeded/python.exe
d=$1; shift; mkdir -p $d/png $d/env $d/svg
one() { mkdir -p $d/tmp_$1; "$VR" render-svg $d/$1.svg --fonts "$F" --out $d/tmp_$1 >/dev/null 2>$d/tmp_$1/err || cat $d/tmp_$1/err; "$VR" render-svg $d/$1.add.svg --fonts "$F" --out $d/tmp_$1 >/dev/null 2>>$d/tmp_$1/err; mv $d/tmp_$1/$1.png $d/png/$1.under.png; mv $d/tmp_$1/$1.add.png $d/png/$1.add.png; "$PY" -I $S/comp.py $d $1 && rm -f $d/png/$1.under.png $d/png/$1.add.png $d/tmp_$1/err && rmdir $d/tmp_$1; }
n=0; for f in "$@"; do one $f & n=$((n+1)); [ $((n%3)) = 0 ] && wait; done; wait
