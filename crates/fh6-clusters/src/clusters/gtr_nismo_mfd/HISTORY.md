# GtrNismoMfd: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-27 · Scaffold goldens for the code re-cut
Commit `49124801` wrote scaffold goldens for the 64 scaffold dashes, this one included.

### 2026-11-28 · Code re-cut: a new dash
Commit `2d1f114a` (72 dashes in 9 categories, 24 new scaffold modules) added this dash: Retro category, Modern Digital 2027 family, build #30, catalog row 58, cockpit. The brief records TJX's request of 2026-11-28 for Skyline and Nismo twists, "some retro and some modern".

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` (batch 2: manifests, READMEs, sprites), `e59abb14` (batch 3), `ecc75e5e` (batch 3b re-render: swatch exposure) and `7551d84f` (batch 3c re-render: seamless grain) added `assets/clusters/gtr_nismo_mfd/prebuild/` with `carbon_twill_surround` and `tach_ring_460`. RESEARCH.md section 8 names PR #18, branch `claude/project-thread-ib67x9`, as the kit's source.

### 2026-11-28 · Pre-research
Commit `482aa871` added `RESEARCH.md`, written by the thread "Research the upcoming dashes ahead". It finds five instruments, not three; a real MFM page of six small cells or one large plus two small; needle-less filled arcs, 20 s graphs and vertical bars, not horizontal bars; a real ring about 26 px wide, not 20 px; and the owner's-manual upshift logic. It sets out how the dash differs from `SkylineR34Mfd` and lists five LIBRARY GAP lines.

### 2026-11-28 · Brief corrected
Commit `f21404ad` swept the pre-research corrections into the catalog brief and `spec.md`; `796a0c62` and `77339b13` merged `main` into the pre-build branch. On 2026-12-01 `spec.md` still describes four slots of 250 × 200 while the catalog brief has six of 240 × 150.

### 2026-11-30 · Goldens on lavapipe
Commit `b9e65d5f` regenerated every golden on lavapipe in WSL, these four scaffold goldens included (TJX, 2026-11-30: "WSL lavapipe here").

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. In the same category it records TJX on the merged `PorscheAnalog`: "amater hour".

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" from the fact packet, `RESEARCH.md`, `spec.md`, `README.md`, the audit and the shared rule files. No thread, branch, pull request, board, render, bespoke asset or TJX verdict of its own exists yet. The fact packet's "Local work found" section lists nothing local to copy. The FH6 drive folder `D:\FH6\dashes\gtr_nismo_mfd\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `references\` (14 reference images with `SOURCES.md` and `FETCHED.md`), `masters\prebuild-worktree\computed\` (`aluminium_fresnel_lut` and `antiglare_matte_grain` masters) and `renders\goldens-main\` (the four scaffold goldens); `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\gtr_nismo_mfd\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\gtr_nismo_mfd\research\references\`, and everything else to `D:\FH6\dashes\gtr_nismo_mfd\masters\google-drive\`. On Drive the folder held: `hero_prebuild_gtr_nismo_mfd_carbon_twill_surround`, `hero_prebuild_gtr_nismo_mfd_tach_ring_460`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 · Board R4 (refine)
Lead · Efficiency's refine row 24: numerals on a black print ring ("3" now 2.8:1), the Blender rims and MFM bezel on the board, a thin NISMO red band; static at or under 0.20; "1" at 2.4:1 still open. Sent to Lead · Design for R0 (reviewers request, Round 4).

### 2026-12-16 · Build chat opened; board R5
The chat "Build GtrNismoMfd dash" opened (started by orch-retro). It was parked by the 07:05 usage order and unparked at 07:45 by orch-retro's mailbox row quoting TJX at 07:47: "thats fine we might aswell spank alot out". Board R5 (`D:\FH6\dashes\gtr_nismo_mfd\boards\r5\`):
- every tach numeral has a 3 px stroke in its own colour, so "1" goes from 2.4:1 to 3.0:1 and all numerals read 2.6 to 3.9:1;
- the four rev stages of the rev-limiter law on the car's own in-dial upshift lamp: rest, yellow build-up, steady red shift (red arc from shift_rpm to limiter_rpm at 5.3:1, gear frame lit), and a limiter where only the lamp strobes and the gear pulses;
- a glint clamp on the chrome rims, because lighting the gear frame showed R4's rim highlights at 1.0 (static p95 now tach 0.195, MFM 0.195, pod 0.168).
P1 and P2 posted (`D:\FH6\dashes\gtr_nismo_mfd\POSTS.md`); R0 asked (request 20261216-0802). `origin/main` merged into the branch (387bc1f3). Plates v2 recipe written: three light keys, a highlight roll-off under 0.30, and a ComfyUI carbon-twill face print.

### 2026-12-16 · Board r5 R0 HOLD, r5.1 R0 PASS
Lead · Design held r5 on the limiter on-phase only: the strobe measured 44x44 px and its on frame was the same picture as shift. It also turned down the flat glint clamp (it wanted a knee to 0.35) and asked for the numerals to light by the live span. r5.1 (`boards\r5_1\`) made the on-phase bars white-hot `#FFE8EC` with a red edge (strobe 38x38 px), lit numerals and ticks by the shift-to-limiter span (6,000-shift car shown), and knee-mapped the rims (static p95 0.195 / 0.195 / 0.173). **R0 PASS** on r5.1. Its condition: plates v2 show no pile at the 0.35 cap, at Asset check and at Lead · Design stage 4. Code starts after the plates pass.

## 2026-12-16 · Plates v3

- Plates v2 failed the thread's own check before Asset check. The rims clipped at linear 1.0 on 1.4 % of their opaque pixels even in a 16-bit PNG two stops under exposure (tach 1,907 px, pod 730 px; the real scene peak is 47), so the knee stacked them at the cap (tach 2,482 px in 0.340-0.345). The SDXL face (seed 3302) drew diagonal knitted cord, not a 2x2 twill (KPR8).
- v3: the rims render to float EXR. One exposure per part covers its three keys (tach x0.520, pod x0.490, MFM x0.629), setting the opaque p95 to 0.18. A log shoulder from 0.20 carries each part's peak onto 0.34 with slope 1 at the knee.
- Measured per plate: opaque p95 0.172-0.186, max 0.34, and the top 0.005 bin always holds fewer pixels than the bin below (tach 32-34 vs 48-51, pod 14-15 vs 24-30, MFM none).
- The face is a 2x2 twill drawn by the recipe: 64 tows per 1024 tile, weft 0.6 of warp, seamless by construction.
- Sheets: `D:\FH6\dashes\gtr_nismo_mfd\plates_v3\`.

## 2026-12-16 · Face v4 (Asset check BACK on face_carbon)

- Asset check passed the three rim plates of v3 (no pile at 0.345-0.355, max 0.342). It sent face_carbon BACK as "sticks": flat rectangular tows, straight fibre stripes, and an exact 64 px stamp (a shift by one weave repeat differed by 0.023, against 0.155 at a random offset).
- v4 draws the twill as a lit heightfield, with every noise periodic on the tile:
  - crowned tows that sink where they dive under the cross tow;
  - tow boundaries that wander by up to 9 %, so the fibres run wavy and the widths vary;
  - a low-frequency drape;
  - anisotropic sheen from each fibre's tangent times its surface normal, with no stripe baked in.
- Measured: a shift by one weave repeat differs by 0.066, against 0.186 at a random offset (ratio 0.35, was 0.15). The tile edge steps like any other tow boundary.
- The classic `carbon_twill` already on main reads as sticks too, so it was not reused.
- The recipe now honours `--only`. `build --set gtr_nismo_mfd --only face_carbon` rebuilds just the face on the CPU and replaces only its own row in the folder ledger. The Blender EXRs are cached by a fingerprint of the script and its parameters.

## 2026-12-22 · The car wins: board r6, R0 PASS, and new plates

- Asset check sent face v4 BACK a second time (it read as wicker) and withdrew the PASS of the rings and the bezel: held against the photos they did not match the car. Its first carbon list (crowned tows, a drape) was withdrawn too; only its list of 2026-12-22 counts.
- Lead · Design ruled that the rings, the trim, the numerals and the scale follow the car on the recreation terms: print and scale at one level up to 0.75, metal highlights up to 0.75 through a knee, the red band 0.20 or less. The carbon keeps the normal caps.
- Board r6 (`D:\FH6\dashes\gtr_nismo_mfd\boards\r6\`) was drawn again from measurements on ref_01, ref_03, ref_09, ref_11 and the Auto Express close-up of the 2014 NISMO (RESEARCH.md section 12). The needle is the instrument. The red teeth, the car's own bar-and-block lamp and the pod's ring light at the shift and hold. On the limiter one tooth flashes white-hot and nothing else moves.
- **R0 PASS on r6 at 08:42 UTC**, in place of r5.1, with seven small changes that need no new R0: the boost scale of ref_03, solid LCD figures, the pod ring at 60 % on the limiter, lighter rings (at least 0.15 all round, highlights up to 0.75 in two places), one polished inner edge about 5 px wide, and in the compact layout MPH and BOOST at 42 px and the boost figure at 4.5:1. The driver's name never stands there twice.
- Board r6.1 (`boards\r6_1\`) has all seven, and one more found beside the photo: on the carbon face the light fell at the upper right, where the car has it at the lower left, and the car's red zone there is ticks without a band. Checks in `boards\r6_1\checks\checks.txt`.
- Carbon face: v5 climbed the wrong way and had resin lines, v6 had square, equal steps that read as pixels at 8x, and v7 has the car's tilted, uneven step ends and its contrast, grain and flecks (table in RESEARCH.md 12.2). Its light is measured off the photo and comes as two plates the dash lays over the tile.
- The hardware is one Blender scene of swept cross-sections with seven light groups, mixed and toned per material by the recipe. It waits for the graphics card.
- Builds and tests now run on GitHub (`check.yml`); the asset-forge program comes from the run of this branch.
