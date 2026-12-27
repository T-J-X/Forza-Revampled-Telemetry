#!/bin/sh
# paints, renders, checks and measures the whole board: full_run.sh v8 opt8 CHECKDIR
cd "D:/FH6/dashes/z_nismo_sport/boards/r5"; (python zn_hw_r5.py hw_black.png & python zn_hw_r5.py hw_white.png white & python zn_scr_r5.py & wait)
python render.py "D:/FH6/dashes/z_nismo_sport/boards/r5/$1" && (sh check_all.sh "$1" "$3" & python measure_r5.py "$1/02_mid_cruise.png" "$1/04_shift_held.png" > "$1/measure.txt" & python pods_vs_photo.py "$1/02_mid_cruise.png" > "$1/pods_light.txt" & python -I D:/FH6/orchestrators/reviewers/film-bar/beside_film.py "$1/02_mid_cruise.png" "$1/film_sheet.png" > "$1/film.txt" & wait)
sh options.sh "$2" > "$2.txt" 2>&1; echo "full run done"
