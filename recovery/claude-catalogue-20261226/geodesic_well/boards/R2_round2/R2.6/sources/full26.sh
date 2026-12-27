# every frame of the board, one view after the other, below normal priority
S="%USERPROFILE%/AppData/Local/Temp/claude/s/290414211165/scratchpad/r26b"; cd $S; rm -f out/*.svg out/*.png out/*.win
export SPP=${SPP:-128} THREADS=3
for v in 'R26_C_' 'R26_H_' 'R26_K_(R|A|B|C|D1|D2|E|F|K|N)_'; do node gen_r26.js out "$v" 2>&1 | grep -v "^R26" ; done
L=$(cd out; ls R26_*.svg | grep -v add | sed 's/.svg//'); bash shot.sh out $L; ls out/env/R26_*.png | wc -l; date -u +%H:%M
