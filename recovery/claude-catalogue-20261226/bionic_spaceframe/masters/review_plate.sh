#!/bin/bash
# usage: review_plate.sh <folder under plates/, e.g. v3>: copies the runtime plate, measures it, and
# makes the comparison sheets (film | real casting | ours), the squint view and the 1:1 crops. CPU only.
set -u
V="$1"; M=C:/FH6/dashes/bionic_spaceframe/masters; O="$M/plates/$V"; mkdir -p "$O"
REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/fervent-montalcini-04f822"
VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
B="$M/hero_bionic_spaceframe_plate_cockpit/beauty_0.png"; R=C:/FH6/dashes/bionic_spaceframe/references
F=D:/FH6/shared/references/film-bar_2026-12-21; BOARD=C:/FH6/dashes/bionic_spaceframe/boards/v3.1
for k in 0 1 2; do cp "$REPO/assets/clusters/bionic_spaceframe/plate_cockpit_k$k.png" "$O/k$k.png"; done
node "$M/measure_plate.mjs" "$O/k0.png" "$O/k1.png" "$O/k2.png" | tee "$O/measure.txt"
node "$M/compose_plate.mjs" "$O/k0.png" "$BOARD/02_build_up_overlay.png" "$O/frame_02.png"
"$VR" crop "$O/frame_02.png" --region 1170,1490,1500,610 --out "$O/crop_frame_02.png" | tail -1
"$VR" glance "$O/frame_02.png" --anchor cockpit --zone gear:-90,-130,180,260:7 --zone speed:-480,-52,180,96:4.5 --out "$O/glance" | tail -12
# Master px = 2 x (local + (720, 320)).
crop() { "$VR" crop "$B" --straight --region "$2" --zoom "$3" --out "$O/$1.png" | tail -1; }
crop z_hub 960,260,480,360 2      # the hub's left half with its bosses
crop z_window 380,20,480,170 2    # two beam windows with their milled lips
crop z_tyre 840,360,260,260 3     # the front left socket
crop z_foot 1020,900,480,220 2    # the left foot, webs, a lamp
crop z_pad 180,900,700,240 2      # the left pad and its plate
"$VR" sheet "$F/02-natural-aluminium-G04351.png@330,60,620,430" "$R/ref_25_czinger_biologic_node.jpg@1000,1280,1200,832" "$B@1020,860,500,347" \
  --straight --labels "film: natural aluminium|the real 21C casting (ref 25)|plate $V, 4x" --cols 3 --width 2100 --out "$O/sheet_fg1.png" | tail -1
"$VR" sheet "$R/ref_25_czinger_biologic_node.jpg@1040,1500,900,500" "$B@400,860,900,500" --straight \
  --labels "ref 25|plate $V" --cols 2 --width 1500 --out "$O/sheet_ref25.png" | tail -1
if [ -d "$M/plates/v2" ]; then "$VR" sheet "$M/plates/v2/k0.png" "$O/k0.png" --straight --labels "plate v2|plate $V" --cols 1 --width 1460 --out "$O/sheet_before_after.png" | tail -1; fi
ls -la "$O"
