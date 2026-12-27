# flash26.sh VIEW:STATE:N : a moving 60 fps run of the board, drawn, cut to the envelope and audited for flashes
S="%USERPROFILE%/AppData/Local/Temp/claude/s/290414211165/scratchpad/r26b"; cd $S; VR=~/Documents/Dash_Tools/bin/visual-review.exe
v=${1%%:*}; r=${1#*:}; s=${r%%:*}; n=${1##*:}; O=mv_${v}_${s%%_*}; mkdir -p $O
SPP=128 THREADS=3 SEQ="$1" node gen_seq26.js $O 2>&1 | grep "line rate"
bash shot.sh $O $(ls $O/frame_*.win | xargs -n1 basename | sed 's/.win//') >/dev/null 2>&1
echo "$O: $(ls $O/env/*.png | wc -l) frames"; "$VR" flash $O/env --out $O/flash.png 2>&1 | grep "^general\|^red\|^flashing\|on /\|NOT\|worst\|yes\|no " | cut -c1-260
