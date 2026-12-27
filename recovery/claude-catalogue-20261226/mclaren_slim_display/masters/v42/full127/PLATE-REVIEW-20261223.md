# MclarenSlimDisplay  /  v4.2 hardware review

Please check the rolled rim, black glass, Alcantara return and the carbon brow beside photos 05 and 09. The 16 separate white pointer keys use the live gate. Please review the hardware before live assembly.

The request covers the hardware. The later design review and the final panel are pending.

- Category and target are Supercar, Modern Digital 2027, inspired.
- Owner is Codex, covering the worktree C:\Users\Terry\Documents\fh6-worktrees\mclaren_slim_display. Please use the MclarenSlimDisplay task on the shared board for any reply.
- The recipe and renders come from claude/dash-mclaren-slim-display at 1544b4991e39d284f0ca7e1b181aeb10d43346dc.
- The current worktree is at 1544b4991e39d284f0ca7e1b181aeb10d43346dc.
- The family spec is C:\Users\Terry\Documents\fh6-worktrees\mclaren_slim_display\docs\design\families\modern-digital.md.
- References and credits are under D:\FH6\dashes\mclaren_slim_display\research\references\SOURCES.md.
- The matched sheet is D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\fg1.png.
- The 3x sheet is D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\edges.png.
- The picture log is D:\FH6\dashes\mclaren_slim_display\POSTS.md.

## Hardware and controls

All 40 review PNGs are in D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film. The independent 320 sample Track comparison is in D:\FH6\dashes\mclaren_slim_display\masters\v42\track118. The earlier control is in full111. Three Track keys changed. The other 37 were checked against full111. The 19 legacy assets and live ledger remain active pending approval. The approved board artwork stays separate under D:\FH6\dashes\mclaren_slim_display\boards\v4_2_codex.

## Pre-check 10 to 13 and the film checklist

The film supplies the photographic standard. The 720S determines the ring, black nap and carbon weave. The 24 matched film sheets sit alongside the keys. The clear carbon coat uses 4.75 px twill. The black nap uses Alcantara from SDXL, seed 61419, validated on its base and joined tiles. The 2.10 s movement and 0.60 s welcome are separate from this check.

**FG1** Yes. See fg1.png with film, photos 05 and 09 and the 1x hardware. Photos and crop records are in photos.png and reference-sources.json.

**FG2** Yes. All 24 static keys from linear masters use +1.5 EV, a 0.12 knee and 0.34 ceiling. The pointer enamel keeps its native exposure.

**FG3** Yes for the exposed ring and carbon. The cockpit channel, black backing, screen and wells are intentionally dark. The lower cheek is fabric. See readings141.json and edges.png.

**FG4** Yes on the turned channel. Its centre spans 2.74 to 2.90 times. The full case includes black glass and bright trim. Use separate material readings.

**FG5** No for the moving shadow at this stage. Each still view is one scene. The eight orientations for each enamel pointer are independent. The kit shadow belongs to the later live build.

**FG6** Yes. The nap, glass, rolled metal, lacquer and carbon remain distinct on the three strips in fg1.png and the 3x detail sheet.

**FG7** Yes on the measurable circular profiles. In 36 tests of three radial bands over twelve keys the 10 degree ratios range from 8.07 to 23.09. See rings141.log and edges.png for the folded return.

**FG8** Yes. The cheek roll tapers before the hinge. Upholstery seam ratios are 0.93 and 0.96, maximum self-match 0.25. See the 3x sheet and McLaren-tiles.txt.

**FG9** Yes. The reflected studio strip ends on the carbon brow. Between the two outer light keys 7,193 to 71,101 pixels per pair vary by more than 0.002.

**FG10** Yes for 24 stills, max 0.338 and p95 at most 0.061. No under static caps for the moving pointers. All 16 pass the separate live test, max 0.578. Check the two logs together.

**FG11** Yes. All 40 masters are 16-bit at 2x. The 40 runtime keys are area-reduced with coverage. See ASSETS.md, keys.sha256 and the master checks.

**FG12** No final live judgement yet. No baked readouts, bloom, noise overlay or lit warnings on the cases. The 48 red samples stay at or above 3.90 to 1. The four board layouts remain separate.

## Posted proof

| 2026-12-23 06:11 | McLaren plates and reference photos | D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\fg1.png | Film, 720S photographs 05 and 09 and native plates. All twelve ring checks above the 7x target. |

## Command output

Paths in the logs identify the exact input of each test.

### runinfo.txt

~~~text
Head 1544b4991e39d284f0ca7e1b181aeb10d43346dc
run 51257667236 for 1544b499 https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51257667236
10528AF1231B08A4FBDEF2C9E280E04E59C91FD02FE946046421BFDE8362C431 asset-forge.exe
Checked against gh-check and downloaded release.
~~~


### plate140.log

~~~text
     p95 0.039, brightest 0.337, flat blocks 0 of 117 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_k0.png
     p95 0.040, brightest 0.337, flat blocks 0 of 113 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_k1.png
     p95 0.040, brightest 0.337, flat blocks 0 of 112 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_k2.png
     p95 0.017, brightest 0.338, flat blocks 0 of 90 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_rim_k0.png
     p95 0.017, brightest 0.337, flat blocks 0 of 86 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_rim_k1.png
     p95 0.017, brightest 0.338, flat blocks 0 of 88 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_rim_k2.png
     p95 0.016, brightest 0.321, flat blocks 0 of 51 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_k0.png
     p95 0.016, brightest 0.321, flat blocks 0 of 48 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_k1.png
     p95 0.016, brightest 0.321, flat blocks 0 of 48 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_k2.png
     p95 0.013, brightest 0.321, flat blocks 0 of 51 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_rim_k0.png
     p95 0.013, brightest 0.324, flat blocks 0 of 48 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_rim_k1.png
     p95 0.012, brightest 0.321, flat blocks 0 of 49 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_rim_k2.png
     p95 0.047, brightest 0.289, flat blocks 0 of 57 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_k0.png
     p95 0.039, brightest 0.288, flat blocks 0 of 40 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_k1.png
     p95 0.061, brightest 0.291, flat blocks 0 of 69 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_k2.png
     p95 0.012, brightest 0.287, flat blocks 0 of 0 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_rim_k0.png
     p95 0.010, brightest 0.291, flat blocks 0 of 0 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_rim_k1.png
     p95 0.014, brightest 0.301, flat blocks 0 of 1 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_rim_k2.png
     p95 0.024, brightest 0.319, flat blocks 3 of 39 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_k0.png
     p95 0.024, brightest 0.320, flat blocks 0 of 39 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_k1.png
     p95 0.024, brightest 0.315, flat blocks 3 of 44 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_k2.png
     p95 0.003, brightest 0.323, flat blocks 0 of 0 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_rim_k0.png
     p95 0.003, brightest 0.327, flat blocks 0 of 0 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_rim_k1.png
     p95 0.003, brightest 0.297, flat blocks 0 of 0 lit ones
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_rim_k2.png
~~~


### pointers140.log

~~~text
     p95 0.423, brightest 0.433, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k0.png: p95 0.423, the cap is 0.20; 1256 px over 0.35
     p95 0.424, brightest 0.429, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k1.png: p95 0.424, the cap is 0.20; 1255 px over 0.35
     p95 0.428, brightest 0.434, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k2.png: p95 0.428, the cap is 0.20; 1258 px over 0.35
     p95 0.430, brightest 0.573, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k3.png: p95 0.430, the cap is 0.20; 1263 px over 0.35
     p95 0.423, brightest 0.433, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k4.png: p95 0.423, the cap is 0.20; 1258 px over 0.35
     p95 0.423, brightest 0.429, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k5.png: p95 0.423, the cap is 0.20; 1255 px over 0.35
     p95 0.430, brightest 0.438, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k6.png: p95 0.430, the cap is 0.20; 1259 px over 0.35
     p95 0.428, brightest 0.578, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k7.png: p95 0.428, the cap is 0.20; 1260 px over 0.35
     p95 0.423, brightest 0.433, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k0.png: p95 0.423, the cap is 0.20; 1561 px over 0.35
     p95 0.424, brightest 0.429, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k1.png: p95 0.424, the cap is 0.20; 1559 px over 0.35
     p95 0.428, brightest 0.436, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k2.png: p95 0.428, the cap is 0.20; 1562 px over 0.35
     p95 0.434, brightest 0.566, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k3.png: p95 0.434, the cap is 0.20; 1574 px over 0.35
     p95 0.423, brightest 0.429, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k4.png: p95 0.423, the cap is 0.20; 1565 px over 0.35
     p95 0.423, brightest 0.428, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k5.png: p95 0.423, the cap is 0.20; 1561 px over 0.35
     p95 0.429, brightest 0.435, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k6.png: p95 0.429, the cap is 0.20; 1566 px over 0.35
     p95 0.429, brightest 0.564, flat blocks 0 of 0 lit ones
NO  D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k7.png: p95 0.429, the cap is 0.20; 1565 px over 0.35
~~~


### live140.log

~~~text
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k0.png  28x113, live: median 0.413, p95 0.423, max 0.433, at the top 69.2 %, even 55.61 %, rings 0/0; lit part: median 0.413, over .20 87.7 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k1.png  28x113, live: median 0.413, p95 0.424, max 0.429, at the top 71.1 %, even 55.17 %, rings 0/0; lit part: median 0.413, over .20 87.6 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k2.png  28x113, live: median 0.413, p95 0.428, max 0.434, at the top 50.8 %, even 55.10 %, rings 0/0; lit part: median 0.411, over .20 87.7 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k3.png  28x113, live: median 0.416, p95 0.430, max 0.573, at the top 0.3 %, even 53.91 %, rings 0/0; lit part: median 0.413, over .20 87.7 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k4.png  28x113, live: median 0.417, p95 0.423, max 0.433, at the top 74.9 %, even 55.61 %, rings 0/0; lit part: median 0.414, over .20 87.8 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k5.png  28x113, live: median 0.413, p95 0.423, max 0.429, at the top 68.6 %, even 55.39 %, rings 0/0; lit part: median 0.411, over .20 87.8 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k6.png  28x113, live: median 0.413, p95 0.430, max 0.438, at the top 44.2 %, even 54.21 %, rings 0/0; lit part: median 0.411, over .20 87.9 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\short_k7.png  28x113, live: median 0.417, p95 0.428, max 0.578, at the top 0.3 %, even 53.77 %, rings 0/0; lit part: median 0.413, over .20 87.7 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k0.png  28x146, live: median 0.413, p95 0.423, max 0.433, at the top 72.4 %, even 55.49 %, rings 0/0; lit part: median 0.413, over .20 87.8 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k1.png  28x146, live: median 0.413, p95 0.424, max 0.429, at the top 70.0 %, even 55.19 %, rings 0/0; lit part: median 0.413, over .20 87.8 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k2.png  28x146, live: median 0.413, p95 0.428, max 0.436, at the top 45.6 %, even 55.13 %, rings 0/0; lit part: median 0.411, over .20 87.7 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k3.png  28x146, live: median 0.417, p95 0.434, max 0.566, at the top 0.3 %, even 53.64 %, rings 0/0; lit part: median 0.413, over .20 88.0 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k4.png  28x146, live: median 0.414, p95 0.423, max 0.429, at the top 79.8 %, even 55.49 %, rings 0/0; lit part: median 0.413, over .20 87.9 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k5.png  28x146, live: median 0.413, p95 0.423, max 0.428, at the top 76.7 %, even 55.31 %, rings 0/0; lit part: median 0.409, over .20 87.8 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k6.png  28x146, live: median 0.413, p95 0.429, max 0.435, at the top 44.7 %, even 55.31 %, rings 0/0; lit part: median 0.411, over .20 87.8 %, even faces 0 %
ok D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\spear_k7.png  28x146, live: median 0.417, p95 0.429, max 0.564, at the top 0.3 %, even 53.22 %, rings 0/0; lit part: median 0.413, over .20 88.0 %, even faces 0 %
gate: 16 files are inside the live limits. Asset check still judges material, shape and photo.
~~~


### rings141.log

~~~text
binnacle_k0.png [9.615, 12.701, 8.708]
binnacle_k1.png [8.972, 10.557, 8.075]
binnacle_k2.png [9.951, 12.622, 18.878]
binnacle_rim_k0.png [9.603, 12.701, 8.103]
binnacle_rim_k1.png [9.002, 10.557, 8.07]
binnacle_rim_k2.png [9.921, 12.622, 14.309]
compact_k0.png [8.988, 12.1, 12.104]
compact_k1.png [8.548, 11.847, 8.289]
compact_k2.png [9.838, 15.005, 23.086]
compact_rim_k0.png [8.988, 12.1, 9.594]
compact_rim_k1.png [8.656, 11.847, 8.268]
compact_rim_k2.png [9.838, 15.005, 22.057]
All 40 native 2x, 16-bit. Daylight deltas [('binnacle_k0.png', 71101), ('binnacle_rim_k0.png', 44084), ('compact_k0.png', 36102), ('compact_rim_k0.png', 26968), ('cowl_k0.png', 53582), ('cowl_rim_k0.png', 7193), ('track_k0.png', 54229), ('track_rim_k0.png', 10305)]
~~~


### red140.txt

~~~text
cowl_k0 before 515 38 red 0.1542 bg 0.0020 peak 0.0022 local 3.93 min 3.91
cowl_k1 before 515 38 red 0.1542 bg 0.0022 peak 0.0024 local 3.91 min 3.90
cowl_k2 before 515 38 red 0.1542 bg 0.0018 peak 0.0019 local 3.94 min 3.94
cowl_rim_k0 before 515 38 red 0.1542 bg 0.0019 peak 0.0021 local 3.93 min 3.92
cowl_rim_k1 before 515 38 red 0.1542 bg 0.0022 peak 0.0024 local 3.91 min 3.90
cowl_rim_k2 before 515 38 red 0.1542 bg 0.0018 peak 0.0019 local 3.94 min 3.94
cowl_k0 shift 515 38 red 0.2803 bg 0.0020 peak 0.0022 local 6.36 min 6.33
cowl_k1 shift 515 38 red 0.2803 bg 0.0022 peak 0.0024 local 6.33 min 6.30
cowl_k2 shift 515 38 red 0.2803 bg 0.0018 peak 0.0019 local 6.38 min 6.37
cowl_rim_k0 shift 515 38 red 0.2803 bg 0.0019 peak 0.0021 local 6.36 min 6.34
cowl_rim_k1 shift 515 38 red 0.2803 bg 0.0022 peak 0.0024 local 6.33 min 6.30
cowl_rim_k2 shift 515 38 red 0.2803 bg 0.0018 peak 0.0019 local 6.38 min 6.37
cowl_k0 limiter 515 38 red 0.1673 bg 0.0020 peak 0.0022 local 4.18 min 4.17
cowl_k1 limiter 515 38 red 0.1673 bg 0.0022 peak 0.0024 local 4.16 min 4.15
cowl_k2 limiter 515 38 red 0.1673 bg 0.0018 peak 0.0019 local 4.20 min 4.19
cowl_rim_k0 limiter 515 38 red 0.1673 bg 0.0019 peak 0.0021 local 4.19 min 4.17
cowl_rim_k1 limiter 515 38 red 0.1673 bg 0.0022 peak 0.0024 local 4.16 min 4.15
cowl_rim_k2 limiter 515 38 red 0.1673 bg 0.0018 peak 0.0019 local 4.20 min 4.19
cowl_k0 limiter_off 515 38 red 0.1673 bg 0.0020 peak 0.0022 local 4.18 min 4.17
cowl_k1 limiter_off 515 38 red 0.1673 bg 0.0022 peak 0.0024 local 4.16 min 4.15
cowl_k2 limiter_off 515 38 red 0.1673 bg 0.0018 peak 0.0019 local 4.20 min 4.19
cowl_rim_k0 limiter_off 515 38 red 0.1673 bg 0.0019 peak 0.0021 local 4.19 min 4.17
cowl_rim_k1 limiter_off 515 38 red 0.1673 bg 0.0022 peak 0.0024 local 4.16 min 4.15
cowl_rim_k2 limiter_off 515 38 red 0.1673 bg 0.0018 peak 0.0019 local 4.20 min 4.19
track_k0 before 648 47 red 0.1542 bg 0.0015 peak 0.0016 local 3.96 min 3.96
track_k1 before 648 47 red 0.1542 bg 0.0018 peak 0.0019 local 3.94 min 3.94
track_k2 before 648 47 red 0.1542 bg 0.0015 peak 0.0015 local 3.97 min 3.96
track_rim_k0 before 648 47 red 0.1542 bg 0.0015 peak 0.0016 local 3.96 min 3.96
track_rim_k1 before 648 47 red 0.1542 bg 0.0016 peak 0.0019 local 3.96 min 3.94
track_rim_k2 before 648 47 red 0.1542 bg 0.0015 peak 0.0015 local 3.97 min 3.96
track_k0 shift 648 47 red 0.2803 bg 0.0015 peak 0.0016 local 6.41 min 6.41
track_k1 shift 648 47 red 0.2803 bg 0.0018 peak 0.0019 local 6.38 min 6.37
track_k2 shift 648 47 red 0.2803 bg 0.0015 peak 0.0015 local 6.42 min 6.41
track_rim_k0 shift 648 47 red 0.2803 bg 0.0015 peak 0.0016 local 6.41 min 6.41
track_rim_k1 shift 648 47 red 0.2803 bg 0.0016 peak 0.0019 local 6.40 min 6.37
track_rim_k2 shift 648 47 red 0.2803 bg 0.0015 peak 0.0015 local 6.42 min 6.41
track_k0 limiter 648 47 red 0.1673 bg 0.0015 peak 0.0016 local 4.22 min 4.22
track_k1 limiter 648 47 red 0.1673 bg 0.0018 peak 0.0019 local 4.20 min 4.19
track_k2 limiter 648 47 red 0.1673 bg 0.0015 peak 0.0015 local 4.22 min 4.22
track_rim_k0 limiter 648 47 red 0.1673 bg 0.0015 peak 0.0016 local 4.22 min 4.22
track_rim_k1 limiter 648 47 red 0.1673 bg 0.0016 peak 0.0019 local 4.21 min 4.19
track_rim_k2 limiter 648 47 red 0.1673 bg 0.0015 peak 0.0015 local 4.22 min 4.22
track_k0 limiter_off 648 47 red 0.1673 bg 0.0015 peak 0.0016 local 4.22 min 4.22
track_k1 limiter_off 648 47 red 0.1673 bg 0.0018 peak 0.0019 local 4.20 min 4.19
track_k2 limiter_off 648 47 red 0.1673 bg 0.0015 peak 0.0015 local 4.22 min 4.22
track_rim_k0 limiter_off 648 47 red 0.1673 bg 0.0015 peak 0.0016 local 4.22 min 4.22
track_rim_k1 limiter_off 648 47 red 0.1673 bg 0.0016 peak 0.0019 local 4.21 min 4.19
track_rim_k2 limiter_off 648 47 red 0.1673 bg 0.0015 peak 0.0015 local 4.22 min 4.22
~~~


### McLaren-tiles.txt

~~~text
94569770dde50308
x: wrap step 0.91, border copy 0.94, repeat 0.72 at 19 px; y: wrap step 0.94, border copy 0.98, repeat 0.72 at 12 px; 0.02 from SDXL's picture
     columns: seam 0.93, half-copy 1.04; rows: seam 0.96, half-copy 1.00; best self-match 0.25 at (204, 3560) px
yes D:\FH6\dashes\mclaren_slim_display\masters\v42\alcantara_black.png
McLaren: outer blocks: fine detail match median 0.94 (lowest 0.93); difference / contrast median 0.13 (highest 0.16)

Hash : 0FE435FEC439ADD26D7185C99EBE9B204A0E515E6993687FC104455EAE8796BF
Path : D:\FH6\dashes\mclaren_slim_display\masters\v42\alcantara_black.png

Hash : 1935C397170C834E2B9E21EFD9B627E0E36BB1DB47B4879043501A5151D41C14
Path : D:\FH6\dashes\mclaren_slim_display\masters\v42\alcantara_black_base.png
~~~


### keys.sha256

~~~text
A2DD1CC17E97FBAF35CC13500E9779DC4E3D08CF315CE70F522B68DA5FB4217B  binnacle_k0.png
2C1C8880EE4753FDAEBDFAC1C6CB85BFFBDF4279E7B168EEB8E4D6F7D1FB7189  binnacle_k1.png
C5C93380F2ABBB564F947287901FCB958A142246BA51B9C899ADA2AF9AF64253  binnacle_k2.png
3BCF76DC4F555C5C27283DC230E4E8368C2D5BC76C8BE99844B6E455E823C1CC  binnacle_rim_k0.png
0D92D64210FD956AFA97E3FCB579925BC587D97B1BA5C65459576FBDF286EC5F  binnacle_rim_k1.png
72894B506DDE6C61FBA100A4B3BE4AE3C10DA9EBADBCA8B6AB9BD76A029C6408  binnacle_rim_k2.png
4DC0BCC8F6AF1173129647FFDA527739E12146A325AB60FFD4A3F1403324A272  compact_k0.png
9DA52880DF3C41BAC6F3F63F3F976D4D02E768D65F8C5937ECD51F3F56D43FA0  compact_k1.png
55EA8FE08EAEEB7EEE428C0F2A22EA93FDBEDDED840DFA55F502F506DE627AC8  compact_k2.png
5B010F7C8C5EBC224FD1A86B8D9B0E7589792F4016E063D882E1172982AE69B6  compact_rim_k0.png
9531626F4CB0CF3F894BBAF87EB0AFAEFC24D3568CADE3827243597DCE6A26B8  compact_rim_k1.png
421799D6CE4B330ABE5CD24553CBBDFD55557EA61AB512BD7744587EDC5C3D17  compact_rim_k2.png
F6782EB6C43DCF0C8B0566DAA273103859655422BCD48C0AA07D0E243A5BDE9E  cowl_k0.png
82260F3BB15CFE0B0554F5A71A3CE1DC62CC076CD0697C98BB0FCAA80C4CA70D  cowl_k1.png
CEFC362A19EE41ACE6DF6888925AF4DECA6071646E2139EA1F9060919B65BF7A  cowl_k2.png
221804803E82189F1605FAB54DDED0F8211B7C80B87AE2FF239969A94365B4C7  cowl_rim_k0.png
E998AB4A8CDC1B2910C32E67EF0F4C238DF2ED53693C22FF60B98A36B715D1A4  cowl_rim_k1.png
35B014919E708AB91351595A6C3AE28A3CEB2E2FDD576006710E71C85BA00905  cowl_rim_k2.png
8C5221F32B9055C247EDEACC586D5D03DC94AB8C164BEA697949BE935B448311  short_k0.png
1EAD87F432A6EA6F543B8C6F357EE21FADB8FD22ABE7DD0F0FCB574036C33DF3  short_k1.png
2B0E895AD9A8957D550C73FA65A2A095B5187310684A876D9B42C1652D54B63C  short_k2.png
8E62D4427DD7BA91757681FEAFA2F92AB691D44A994A0345DE3F2044EE85DC0F  short_k3.png
1A596578EACF431DFE6A458BC6FDAD8B6DDF96B1057BDE557AEB80B1603D0893  short_k4.png
35872FDE1ED739CC6BD04F581952FDED21689DE0BF2AE2AE3203275C7881EE3F  short_k5.png
DC08E16F5602277D83C41F618C34A010903E6D06887A8BE61E8BD74A84F9715D  short_k6.png
60CA852212F7E3E657EB12A202F60E08A9A636216B74CA533DE3D0A727F188CC  short_k7.png
45340D450632870EF4F44A6580972D648C3E36F27A0E2212D53BA282FB4CD271  spear_k0.png
402DD092FE4887D0D9708195CBE1675C4CD7DE8ADCED703E1A96F9F55D464D2A  spear_k1.png
AB5F5BF1CCF0021A8E273F32432C56573D1D0FFC48D9A323AA25DB53F92743AA  spear_k2.png
FCE506DDE773A0DC9BDFFE705AD11233203AA90F8D1FC80A02D71B9E4A047E8A  spear_k3.png
315265E9C420877EFE1552375A630EA41D6E3B2E7AD1E6D09CF56089C5BEBF15  spear_k4.png
FA1D0FA7181786BB2D6CA2DD12ED64380F42AF90CB03EBD4F734E73F1070BD43  spear_k5.png
AC9A26256DC8FB6A9DCA22E3C98E562CA78BC010F6F24C8C2D67CC2410B61AFD  spear_k6.png
8D0BE84786BDF70CE205244B5D83E8D27BC8C94C00BE1D9E3B0BA6D57FED4EB6  spear_k7.png
DB34BFEB16E7A9C8BA4243DE8F3481EBC89FC77E75A15667BD9B4C05F976CBF1  track_k0.png
63050666B383ED40B19194AF3014590C1DECF5BF789E248D434B463C8B11B4CD  track_k1.png
170BADD31816612D25B3338BFF87C100E526D46106FFBC7E3187A4534AA62ACC  track_k2.png
F23B60747F7E38E478021812B01E5B945186E76D4CE3166415182ED177127A04  track_rim_k0.png
AFC924BD2F2E7FD423FEC06B7D78FA0CB23F2BBD60DEBEAEDB513BAD7F80D27B  track_rim_k1.png
429086A032056E959200D61E069AE888471708EDA1E6CE72F2618A75EC8630D6  track_rim_k2.png
~~~


### binnacle_k0-film.txt

~~~text
ours: 1438x557, lit part median 0.004, p5 0.003, p95 0.040; over .20: 0 %
film: 1438x753, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_k0-film.png
~~~


### binnacle_k1-film.txt

~~~text
ours: 1438x557, lit part median 0.004, p5 0.003, p95 0.040; over .20: 0 %
film: 1438x753, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_k1-film.png
~~~


### binnacle_k2-film.txt

~~~text
ours: 1438x557, lit part median 0.004, p5 0.003, p95 0.041; over .20: 0 %
film: 1438x753, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_k2-film.png
~~~


### binnacle_rim_k0-film.txt

~~~text
ours: 1427x544, lit part median 0.004, p5 0.003, p95 0.018; over .20: 0 %
film: 1427x747, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_rim_k0-film.png
~~~


### binnacle_rim_k1-film.txt

~~~text
ours: 1427x544, lit part median 0.004, p5 0.003, p95 0.017; over .20: 0 %
film: 1427x747, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_rim_k1-film.png
~~~


### binnacle_rim_k2-film.txt

~~~text
ours: 1428x544, lit part median 0.004, p5 0.003, p95 0.018; over .20: 0 %
film: 1428x747, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\binnacle_rim_k2-film.png
~~~


### compact_k0-film.txt

~~~text
ours: 1198x538, lit part median 0.004, p5 0.003, p95 0.017; over .20: 0 %
film: 1198x627, lit part median 0.034, p5 0.004, p95 0.258; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_k0-film.png
~~~


### compact_k1-film.txt

~~~text
ours: 1198x538, lit part median 0.004, p5 0.003, p95 0.017; over .20: 0 %
film: 1198x627, lit part median 0.034, p5 0.004, p95 0.258; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_k1-film.png
~~~


### compact_k2-film.txt

~~~text
ours: 1198x538, lit part median 0.004, p5 0.003, p95 0.017; over .20: 0 %
film: 1198x627, lit part median 0.034, p5 0.004, p95 0.258; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_k2-film.png
~~~


### compact_rim_k0-film.txt

~~~text
ours: 1192x532, lit part median 0.004, p5 0.003, p95 0.013; over .20: 0 %
film: 1192x624, lit part median 0.034, p5 0.004, p95 0.260; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_rim_k0-film.png
~~~


### compact_rim_k1-film.txt

~~~text
ours: 1192x532, lit part median 0.004, p5 0.003, p95 0.013; over .20: 0 %
film: 1192x624, lit part median 0.034, p5 0.004, p95 0.260; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_rim_k1-film.png
~~~


### compact_rim_k2-film.txt

~~~text
ours: 1192x532, lit part median 0.004, p5 0.003, p95 0.013; over .20: 0 %
film: 1192x624, lit part median 0.034, p5 0.004, p95 0.260; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\compact_rim_k2-film.png
~~~


### cowl_k0-film.txt

~~~text
ours: 1422x143, lit part median 0.003, p5 0.002, p95 0.048; over .20: 0 %
film: 1422x744, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_k0-film.png
~~~


### cowl_k1-film.txt

~~~text
ours: 1422x143, lit part median 0.003, p5 0.002, p95 0.041; over .20: 0 %
film: 1422x744, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_k1-film.png
~~~


### cowl_k2-film.txt

~~~text
ours: 1422x143, lit part median 0.003, p5 0.002, p95 0.075; over .20: 0 %
film: 1422x744, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_k2-film.png
~~~


### cowl_rim_k0-film.txt

~~~text
ours: 1280x101, lit part median 0.003, p5 0.002, p95 0.018; over .20: 0 %
film: 1280x670, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_rim_k0-film.png
~~~


### cowl_rim_k1-film.txt

~~~text
ours: 1280x101, lit part median 0.003, p5 0.002, p95 0.014; over .20: 0 %
film: 1280x670, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_rim_k1-film.png
~~~


### cowl_rim_k2-film.txt

~~~text
ours: 1280x101, lit part median 0.002, p5 0.002, p95 0.029; over .20: 0 %
film: 1280x670, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\cowl_rim_k2-film.png
~~~


### track_k0-film.txt

~~~text
ours: 1452x398, lit part median 0.002, p5 0.002, p95 0.025; over .20: 0 %
film: 1452x760, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_k0-film.png
~~~


### track_k1-film.txt

~~~text
ours: 1452x398, lit part median 0.002, p5 0.002, p95 0.026; over .20: 0 %
film: 1452x760, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_k1-film.png
~~~


### track_k2-film.txt

~~~text
ours: 1452x398, lit part median 0.002, p5 0.002, p95 0.027; over .20: 0 %
film: 1452x760, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_k2-film.png
~~~


### track_rim_k0-film.txt

~~~text
ours: 1352x364, lit part median 0.002, p5 0.002, p95 0.003; over .20: 0 %
film: 1352x708, lit part median 0.034, p5 0.004, p95 0.263; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_rim_k0-film.png
~~~


### track_rim_k1-film.txt

~~~text
ours: 1352x364, lit part median 0.002, p5 0.002, p95 0.003; over .20: 0 %
film: 1352x708, lit part median 0.034, p5 0.004, p95 0.263; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_rim_k1-film.png
~~~


### track_rim_k2-film.txt

~~~text
ours: 1352x364, lit part median 0.002, p5 0.002, p95 0.003; over .20: 0 %
film: 1352x708, lit part median 0.034, p5 0.004, p95 0.263; over .20: 7 %
sheet: D:\FH6\dashes\mclaren_slim_display\masters\v42\full127\film\track_rim_k2-film.png
~~~
