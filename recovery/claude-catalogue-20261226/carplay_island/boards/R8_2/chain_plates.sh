# Build asset-forge with the final recipe, then run the plate set on the card.
G="$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"; T=C:/fh6-targets/carplay_island; L=D:/FH6/dashes/carplay_island/boards/R8_2/plates_r8_2.log
cd "$USERPROFILE/Documents/fh6-worktrees/carplay_island" || exit 9
rm -f $T/ready/asset-forge.exe
"$G" run --lane build --thread "CarplayIsland" --job "asset-forge release with the final plate recipe (~3 min)" --minutes 30 --wait-minutes 120 -- $T/build_forge.cmd > "$L.build" 2>&1
c=$?; echo "build exit $c at $(date -u +%H:%M)"; tail -4 "$L.build" | cut -c1-200; [ $c = 0 ] || exit $c
"$G" run --lane local --priority merge --thread "CarplayIsland plates" --job "final plates R8.2: cabin plate + studio (ComfyUI ~2 min, Blender ~3 min), 3 dials, light, car (Blender ~5 min)" --minutes 45 --wait-minutes 200 -- $T/ready/asset-forge.exe --masters carplay_island build --set carplay_island > "$L" 2>&1
c=$?; echo "plates exit $c at $(date -u +%H:%M)"; grep -v "^gpu-lock: waiting" "$L" | tail -40 | cut -c1-220; exit $c
