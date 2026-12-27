# bash after_render.sh: every check and every sheet of board v4.2, after render.sh (no lane needed, about 40 s)
C=D:/FH6/dashes/skyline_r34_mfd/boards/v4.2; P=$C/png; K=$C/check; VR=~/Documents/Dash_Tools/bin/visual-review.exe
bash $C/checks.sh > $K/pre-check-output.txt 2>&1 &
(python -I $C/measure/board_check.py | sed 's/np.float64(\([-0-9.]*\))/\1/g' > $K/board_check.txt) &
python -I $C/measure/same_method.py > $K/same_method.txt &
python -I $C/measure/pairs.py &
python -I D:/FH6/orchestrators/reviewers/film-bar/beside_film.py $P/02_mid_cruise.png $K/film_bar.png > $K/film_bar.txt &
$VR static $P/01_idle.png $P/02_mid_cruise.png $P/04_drift_braking.png $P/rev_a_rest_6600.png $P/rev_b_buildup_7400.png $P/rev_c_shift_8000.png $P/rev_e_limiter_off.png --view cockpit --out $K/static > $K/static.txt 2>&1 &
wait
$VR sheet $K/env_02_mid_cruise.png $K/env_rev_b_buildup_7400.png $K/env_rev_c_shift_8000.png $K/env_rev_d_limiter_on.png $K/env_rev_e_limiter_off.png $K/env_04_drift_braking.png --labels "Cruise|Build-up, 7400|Shift, 8050|Limiter, mark lit|Limiter, mark dark|Drift, braking" --cols 2 --width 1500 --out $K/sheet_rev.png >/dev/null &
$VR sheet $K/env_01_idle.png $K/env_preset_StockDay.png $K/env_preset_NismoBlack.png $K/env_preset_NismoWhite.png --labels "Idle|Stock day|Nismo black|Nismo white" --cols 2 --width 1500 --out $K/sheet_presets.png >/dev/null &
$VR sheet $K/env_car_6500_rest.png $K/env_car_6500_shift.png $K/env_car_12500_shift.png $K/env_past_the_scale_231mph.png $K/env_page_history.png $K/env_page_g.png $K/env_logo_name_TJX.png $K/env_alt_stock_180mph.png $K/env_housing_off.png --labels "Shift at 6500: rest|Shift at 6500: shift|Shift at 12500|231 mph, past the scale|Page: history and F-torque|Page: G|Logo zone: a name|Alternative: 180 mph face|Housing off in the OSD" --cols 2 --width 1500 --out $K/sheet_other.png >/dev/null &
wait
