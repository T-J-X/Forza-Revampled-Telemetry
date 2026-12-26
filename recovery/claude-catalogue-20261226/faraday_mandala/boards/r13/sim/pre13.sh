# Pre-check of board r13 on the composed frames: pre13.sh <frames dir> <out dir>
cd "$1"; O="$2"; mkdir -p "$O"; VR=/c/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe
python 'D:\FH6\orchestrators\tools\preflight\check.py' board --shift shift.png --on lim_on.png --off lim_off.png > "$O/check_board.txt" 2>&1 &
for f in rest build cruise full drift shift lim_on lim_off; do $VR glance $f.png --anchor cockpit --zone gear:-60,-70,120,140:7 --zone speed:380,-45,220,80:4.5 --zone rpm:-560,-42,220,64:4.5 --zone rpmunit:-425,-28,75,40:2.5 --zone mph:520,-28,80,40:2.5 --zone legend:-235,198,100,40:2.5 --zone brand:290,155,310,60:2.5 --out "$O/glance_$f" > "$O/glance_$f.txt" 2>&1 & done
$VR static rest.png build.png cruise.png full.png drift.png shift.png lim_on.png lim_off.png --out "$O/static" > "$O/static.txt" 2>&1 &
wait; cat "$O/check_board.txt"; for f in rest build cruise full drift shift lim_on lim_off; do echo "$f: $(grep -iE "gear|speed|rpm|mph|legend|brand" "$O/glance_$f.txt" | sed 's/  */ /g' | cut -c1-70 | tr '\n' '|')"; done; tail -12 "$O/static.txt" | cut -c1-200
