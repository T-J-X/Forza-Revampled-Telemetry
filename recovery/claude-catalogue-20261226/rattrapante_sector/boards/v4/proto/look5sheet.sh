# grades look test 5 and puts it beside the photos
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
S=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto; VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"; R=D:/FH6/dashes/rattrapante_sector/references
node grade_scene.mjs $S/t5 $S/t5/g -480,-250,800,490 || exit 1
for i in 0 1 2 3; do [ -f $S/t5/g/rig_$i.png ] || continue
  "$VR" crop $S/t5/g/rig_$i.png --region 50,60,400,190 --zoom 3 --out $S/t5/g/gold_$i.png > /dev/null
  "$VR" crop $S/t5/g/rig_$i.png --region 150,350,500,140 --zoom 2 --out $S/t5/g/move_$i.png > /dev/null
done
"$VR" sheet $S/t5/g/rig_0.png $S/t5/g/rig_1.png $S/t5/g/rig_2.png $S/t5/g/rig_3.png --labels "light A|light B|light A, key swung 25 degrees|old studio" --cols 2 --width 1640 --title "Look test 5, 1:1" --out $S/t5/g/all.png | tail -1
