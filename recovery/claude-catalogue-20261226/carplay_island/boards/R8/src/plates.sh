# the three double-size dial renders, side by side on the processor (about 70 s)
B="$USERPROFILE/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe"; D="D:/FH6/dashes/carplay_island/boards/R8/draft"; F="C:/Users/Terry/Documents/fh6-worktrees/carplay_island/assets/fonts/inter-tight/InterTight[wght].ttf"; export CAR_CPU=1 GLASS=1
"$B" -b -t 4 --factory-startup -P dial_study.py -- "$D/n_rev.png" beauty 0 1000 28 "RPM × 1000" "$F" > "$D/m1.log" 2>&1 &
"$B" -b -t 4 --factory-startup -P dial_study.py -- "$D/n_speed.png" beauty 0 1000 28 > "$D/m2.log" 2>&1 &
"$B" -b -t 4 --factory-startup -P dial_study.py -- "$D/n_light.png" light 0 1000 28 > "$D/m3.log" 2>&1 &
wait; for k in rev speed light; do mv -f "$D/n_$k.png" "$D/m_$k.png"; done; grep -h "Error\|Traceback" "$D"/m?.log; echo plates done
