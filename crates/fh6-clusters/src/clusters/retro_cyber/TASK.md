# RetroCyber: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- `main` holds the first build (merged 2026-11-28, PR #9), which the design sign-off board turned down (issue #102, 36 findings).
- The rework is on `claude/rework-retro_cyber`, draft PR #168, in the build chat "Build RetroCyber dash". `D:\FH6\dashes\retro_cyber\research\notes\PLAN.md` puts the 36 findings under workstreams W1 to W16; posts are logged in `D:\FH6\dashes\retro_cyber\POSTS.md`.
- Done: the research measured on four photos of the real meter; board R2.5 (Lead · Design, R0 PASS, 2026-12-22 11:19 UTC); `mod.rs` to that board, with the print at 0.25 and the kit's limiter light and hold; the recipe with Asset check's three fixes. Findings F4 (scale figures at 18 px) and F19 (left out by ruling: the real lens bends nothing) are settled.
- Not done: everything below that needs a render. The plates in the repo are still v2, which Asset check sent back.
- `main` must first hold the shared limiter style and limiter hold this branch is built on (`D:\FH6\orchestrators\MERGE-ORDER.md`).

## Where to pick up (saved 2026-12-22, for after the usage reset at 13:00 UTC)

1. Apply `D:\FH6\dashes\retro_cyber\research\notes\preview-export-motion.patch` (`git apply`) as one commit of its own with its test: the coordinator said yes, it goes in with this dash's merge. Build the program here through the build line; a program GitHub built may only be downloaded once TJX has said yes in this chat. The coordinator's row is in `D:\FH6\orchestrators\mail\RetroCyber.md`.
2. **Before any render or build:** read the three pages a specialist in this instrument has rewritten for this dash after measuring it against the real meter. They are on `main`, or until then in the worktree `project-folder-org-7c7149`, in this same folder. Named as still missing: bars 83 % of the pitch, slants at 17 degrees, no upper left segment in the unlit hundreds cell, cream and ochre unlit cells, the moulding's profile. Check each on the photos. What holds goes on one board (R2.6), with one R0 request that names the two passed calls it changes, before the plates are rendered. The moulding's profile is in the recipe, so the plates v3 wait for it.
3. Start GitHub's check of the branch's head (`gh-check.sh` asks for one). The code of board R2.5 (`fd5c35e0`) has never been compiled; its run was stopped to leave the seats to the merges.
4. Nothing of this chat stands in a line. After step 2: one build ticket for `asset-forge` and `preview-export`, one card job for the plates, one "kit render" in the build lane for the pictures.

## Next steps, in order

1. GitHub's checks green on the branch's head (first green run: 51029528124 on `517ecea6`).
2. Release builds of `asset-forge` and `preview-export` on the PC (one build lane).
3. Plates v3 on the PC's card, their light measured key by key, then Tools · Asset check.
4. Findings F25 (a hood sequence) and F29 (the boot in the review set) need a change to the shared review tools. It is written, and the coordinator said yes to it on 2026-12-22: `D:\FH6\dashes\retro_cyber\research\notes\preview-export-motion.patch`.
5. Renders in both views with the default car (the Porsche shield) and `--car 460` (a Toyota), the GPU time of every state against 0.5 ms, and the real, board and render sheets.
6. The shared Face light setting for the frames and the print, once it is on `main` (`face_light::print` in the two arguments of `Inks::new`).
7. Direction check, Lead · Design's stage 4, the final board on the Penpot page, goldens on lavapipe in WSL, closing review, panel, merge.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section RetroCyber (4K crop, mid cruise): items 1 to 4 below. The audit also notes the VFD look is convincing on the speed and the rev bar.

Design sign-off issue: [#102](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/102), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF RetroCyber: no`, 36 confirmed findings on the build of `main` 5fbe5a14.

## What is left, in order

### 1. Bring the GPU time back under 0.5 ms
The audit measured p50 0.506 ms, p99 0.512 ms on `main` (limit 0.5). The rework's build of board R2 (2026-12-16) was slower still: 0.588 to 0.602 ms in the cockpit view, 0.536 to 0.545 ms in the hood. The build since board R2.3 draws the glass only along the lens's edge, one halo per run of cells and no second fill of the panel; it has not been measured yet.
- Done when: every state of both views, parked and dimmed included, is under 0.5 ms p50 and p99 on the card, recorded in the handover.
- Done: no

### 2. Make the unlit VFD segments read as hardware
The audit sees the unlit slip, power, boost and brake segments as near-invisible smudges. Keep the 7 % ghosts of the family spec but render the VFD packages so unlit segments read as dark phosphor behind the filter, not dirt.
- Done when: a 3x macro crop (AHP12) and the full-frame cockpit render show unlit segments as segments, and `static` stays at or under 0.20.
- Done: no

### 3. Rework the shift bracket so it does not read as a leftover
In code since 2026-12-22: the bracket is gone, and the scale arc's own red zone is the cue (`RESEARCH.md` change D). What asked for it: the audit reads the small upper rev block at 6 to 9 as a leftover; the closing cold reviewer found the strip small and crowded on the 7 and 8 (finding 2), and the closing cold look's premortem said "the shift pods looking added on". Draw the change on the board first.
- Done when: the closing cold reviewer reads the bracket as the shift light and the board shows the change before the code.
- Done: no

### 4. Resolve the white gear against the VFD colour set
The gear is amber, the A70's own (`RESEARCH.md` changes C and E): 11.8:1 at a glance on board R2.3, 9.1:1 with two cells. To confirm on the render.
- Done when: the gear's colour is a period phosphor at 7:1 or more in every state, or the sign-off issue records the reason white stays.
- Done: no

### 5. Add the Retro rule's OSD colour key
DESIGN_BAR §3 and the Retro wish ask every Retro dash for OSD keys. `RetroCyberPhosphor` (`a70`, `lime`, `amber`, `ice`) is in `mod.rs` and `spec.md`; the dash has no needle or dial face, so those keys do not apply. Left: `HANDOVER.md`, its OSD row, and a glance check with each choice.
- Done when: the key exists, is listed in the three files, shows in the OSD, and a glance check passes with each choice.
- Done: no

### 6. Run the six-lead review panel
The dash never had one. Run it on the reworked build as [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) says, post `REVIEW PANEL RetroCyber`, write `## Review panel` in `HANDOVER.md` and take `retro_cyber` off `BEFORE_THE_PANEL`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with `retro_cyber` removed from the list.
- Done: no

### 7. Check the goldens on lavapipe in WSL
The handover says the eight goldens were rendered and checked in the cloud at `f5a33f2`. DESIGN_BAR §5.5 and [docs/goldens.md](../../../../../docs/goldens.md) now give goldens to lavapipe in WSL only.
- Done when: the goldens are written or confirmed on lavapipe in WSL and pass twice in a row without rewriting.
- Done: no

### 8. Answer the open closing-review noes
V5 (rpm zone not given on 3 of 8 glances; the limiter tick too small at glance size), V13 (the car not named) and V15 (different from R1 and R2 in both orders). The surround's material reads only at 2x (cold look). Re-run them once after the rework and report each.
- Done when: each has a fresh answer in the rework's `## Visual review`.
- Done: no

### 9. Close the rust review's open points
The SDXL cache fingerprint no longer applies: the recipe has no SDXL step left. Open: the recipe's geometry is hand-copied from the dash; the display font revert pattern (shared with LiquidGlass and Gt7HoodPro).
- Done when: each is fixed or reported again in the rework's handover with its reason.
- Done: no

### 10. Rework the dash through the remaining steps
Steps 2 to 10 of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) on a `claude/rework-*` branch: board first, ComfyUI then Blender, direction check, verify (both views, parked and dimmed bench), product page, handover, closing review, panel, rule 16 merge.
- Done when: the Done rule holds on `origin/main` with the rework's handover sections and `MERGED RetroCyber` is posted.
- Done: no

### 11. Fix the design sign-off board's findings (issue #102)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 36 findings. Each is a checklist item on [issue #102](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/102), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (design director, HMI/UX, cold reviewer) At the limiter the lit shift pods are dimmer than the tach and the G readout.
- F2 (HMI/UX, cold reviewer) The printed labels, the scale figures and the rev numerals 0 to 7 are under 4.5:1.
- F3 (HMI/UX) The lit power and boost slants are under 3:1 at glance size in cruise: 2.7:1 in the cockpit view and 2.9:1 in the hood view (gauges zone in `D:\FH6\dashes\retro_cyber\review\seat_ux\glance_02_mid_cruise\` and `glance_hood_02_mid_cruise\`).
- F4 (HMI/UX) The power-scale figure re-ranges ("200 HP" in state 02, "500 HP" in state 03), so it is a dynamic readout.
- F5 (design director, cold reviewer) The G readout is drawn as hollow outline digits and is brighter than the speed: p95 0.765 at 1462,1878 against the speed's 0.524 (`D:\FH6\dashes\retro_cyber\review\seat_director\gload_3x.png`; `mod.rs:1307-1313`).
- F6 (HMI/UX) Gear 10 draws as "0." in one cell (`crates/fh6-clusters/src/common/seg7.rs:130`; the test at lines 1308 to 1312 asserts "10th gear reads 0.").
- F7 (cold reviewer; confirmed in part) The lit pods' halo comes within about 1 px of the top of the numeral 7 and about 10 px of the 8 (`D:\FH6\dashes\retro_cyber\review\seat_checker\pods_f40_3x.png`).
- F8 (cold reviewer; confirmed in part) The boost zero tick and its "0" sit in the gap between the POWER and BOOST slants (about 2470,1895; `mod.rs:1659-1669`).
- F9 (research scout, cold reviewer) The tach is not the A70's shape, and the change is not logged.
- F10 (research scout, cold reviewer) The red zone is described wrongly, and the render copies the error.
- F11 (design director, research scout) The hues depart from the A70 with no logged change.
- F12 (research scout) The pictograms that `RESEARCH.md` table row 14 promises ("Titillium Web labels (OFL) with drawn pictograms") are not drawn.
- F13 (research scout) The shift bracket departs from `RESEARCH.md:71`.
- F14 (cold reviewer; confirmed in part) The gear and the speed use different digit styles, and only the colour is logged.
- F15 (research scout) The match table in `RESEARCH.md` (lines 53 to 63) marks rows "matched" with no measured render value beside the reference value.
- F16 (design director) The family spec and the 3C mandate still describe the old pattern-setter.
- F17 (design director, HMI/UX, research scout, cold reviewer; confirmed in part) What `RESEARCH.md` change F calls the 2027 step does not show at glance scale.
- F18 (design director, research scout, cold reviewer) The A70's lens cannot be seen as a material and shows no reflections.
- F19 (design director; the technical artist notes it cannot be tested) No render shows the lens bending anything.
- F20 (research scout) The lens is palette-tinted sapphire, not the smoked acrylic the research sourced.
- F21 (technical artist) The ComfyUI phosphor plate is a foam of round domes, 10 to 60 px across, not powdery phosphor (`assets/clusters/retro_cyber/phosphor_grain.png`; `D:\FH6\dashes\retro_cyber\review\seat_artist\asset_phosphor_1to1.png`).
- F22 (technical artist) The plate tiles through a 20% crossfade (`img::make_seamless(&grey, 0.2)`, recipe line 409).
- F23 (cold reviewer, technical artist; confirmed in part) The rendered surround is 12 px wide, and 10 px in the hood view, so at glance size it reads as a line.
- F24 (design director; confirmed in part) Bright strokes stay lit in all 54 pictures of the cockpit static audit (`D:\FH6\dashes\retro_cyber\review\static_cockpit.txt`), above the 0.20 cap: the first tach bars (area 1 at 1420,1691, p95 0.510) and the G readout's "0." (areas 3 and 4 at 1462,1878,…
- F25 (technical artist) The hood static audit ran on 4 pictures only, so its result (static p95 0.290, "no") is unconfirmed.
- F26 (HMI/UX) After the upshift the pods show stages the rpm no longer calls for.
- F27 (HMI/UX) Twelve halo pixels at the bracket's edge flash at 12 to 15 Hz with uneven phases: 8 px at 1 on / 3 off and 4 px at 2 on / 3 off, the fastest at 15.0 Hz (`D:\FH6\dashes\retro_cyber\review\flash.txt`).
- F28 (cold reviewer; confirmed in part) In the strobe's off phase a single glance shows no shift cue.
- F29 (design director, HMI/UX, research scout) The family's signature moment, the sector boot, is not in the review sequence.
- F30 (design director, research scout) The dash has no Retro OSD colour key. A search of `crates/fh6-clusters/src/clusters/retro_cyber/` for "extra" or "config." finds nothing, `spec.md` and `README.md` list no key, and the only colour control is the global palette. `docs/DESIGN_BAR.md` section…
- F31 (design director, research scout, technical artist) `RESEARCH.md` has no five-golden inspection note, names no reference packet, and has no sibling-uniqueness section and no reuse inventory.
- F32 (research scout; confirmed in part) Two source attributions in `RESEARCH.md` do not match the cited pages.
- F33 (research scout; confirmed in part) The tach scale clamps at 12,000 rpm (`MAX_THOUSANDS = 12`, `mod.rs:80` and `mod.rs:375`), so a car whose limiter is above 12,000 rpm saturates the tach before its limiter.
- F34 (design director; confirmed in part) No render shows a square emblem or the Toyota mark in the logo zone.
- F35 (technical artist) The asset recipe bypasses the hero library.
- F36 (technical artist; confirmed in part) The Blender surround is written 8-bit at 2 px per local px (`depth='8'`, recipe line 281; 2864x1092 and 3520x772), and `assets/clusters/retro_cyber/ASSETS.md` has no column that names the masters.

- Done when: every item is ticked on issue #102, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF RetroCyber: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
