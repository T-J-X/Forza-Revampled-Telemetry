# the look test's meshes: three crops, polished (p) and hand-finished (w)
export FH6_REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-isochromatic-load-path-43781f" ISO_CACHE="C:/Users/Terry/AppData/Local/Temp/claude/s/004759273185/scratchpad/r31" ISO_LAYOUT=full ISO_SRC="D:/FH6/dashes/isochromatic_load_path/boards/src/r31"
L="D:/FH6/dashes/isochromatic_load_path/renders/2026-12-22_look-sheet"; cd "$ISO_SRC/sheet3d"; touch "$ISO_CACHE/car.npz"
python -c "import mesh; print({k: len(v) for k, v in mesh.curves().items()})"
for v in p:0 w:1.6; do a=${v#*:}; n=${v%%:*}
python mesh.py -546 -270 -366 -120 0.25 $a "$L/front_$n.npz" & python mesh.py 236 60 446 236 0.25 $a "$L/rear_$n.npz" & python mesh.py -300 -160 -130 0 0.25 $a "$L/body_$n.npz" & wait; done; date -u +"done %T"
