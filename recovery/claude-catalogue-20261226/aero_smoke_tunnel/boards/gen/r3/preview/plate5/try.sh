# usage: try.sh <tag> [spp] [ceiling.f32] : three close-ups of the full layout, and one sheet
S=/c/Users/Terry/AppData/Local/Temp/claude/s/555853837447/scratchpad; cd $S/plate5; T=$1; N=${2:-32}; C=${3:-ceil_a.f32}
THREADS=4 ./look.exe full -75 -135 150 270 3.2 $N car_$T.raw 2>/dev/null &
THREADS=3 ./look.exe full 395 -255 110 280 3.2 $N plug_$T.f32 2>/dev/null &
THREADS=2 ./look.exe full -45 -262 115 115 6 $N noz_$T.f32 2>/dev/null &
wait
./look.exe glaze full -75 -135 150 270 3.2 0 $C g_$T.f32 && node add.mjs car_$T.raw g_$T.f32 car_$T.f32
node view.mjs car_$T.f32 car_$T.png full -75 -135 3.2; node view.mjs plug_$T.f32 plug_$T.png full 395 -255 3.2; node view.mjs noz_$T.f32 noz_$T.png full -45 -262 6
~/Documents/Dash_Tools/bin/visual-review.exe sheet car_$T.png plug_$T.png noz_$T.png --labels "car $T|tube end|nozzle and frame" --cols 3 --width 1560 --out sheet_$T.png >/dev/null 2>&1
