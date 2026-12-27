#!/bin/sh
# everything after the painting: render, checks, measures, options, sheets: rerun.sh v10 opt10 CHECKDIR
cd "D:/FH6/dashes/z_nismo_sport/boards/r5"; mkdir -p "$1" "$2" "$3"
python render.py "D:/FH6/dashes/z_nismo_sport/boards/r5/$1" && (sh check_all.sh "$1" "$3" & python measure_r5.py "$1/02_mid_cruise.png" "$1/04_shift_held.png" > "$1/measure.txt" & python pods_vs_photo.py "$1/02_mid_cruise.png" > "$1/pods_light.txt" & python gaps.py "$1/02_mid_cruise.png" "$1/04_shift_held.png" > "$1/gaps.txt" & python rl_light.py "$1" > "$1/rl.txt" 2>&1 & python -I D:/FH6/orchestrators/reviewers/film-bar/beside_film.py "$1/02_mid_cruise.png" "$1/film_sheet.png" > "$1/film.txt" & wait)
sh options.sh "$2" > "$2.txt" 2>&1; python sheets.py "$1" "$2"; echo "rerun done"
