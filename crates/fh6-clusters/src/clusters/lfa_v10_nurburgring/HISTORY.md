# LfaV10Nurburgring: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
The Phase 7 setup scaffolded the dash among the 48 dashes of the Phase 3 catalog (catalog row 10). Evidence: commit `33dcc78a`.

### 2026-11-27 · v1 module removed
Root AGENTS.md records that the v1 tiny-skia clusters were removed in Rust fix phase E on this date; this dash's v1 module can be read at commit `21e8a06` (`crates/fh6-clusters/src/legacy/lfa_v10_nurburgring.rs`). The brief's Risk line describes it: "an opaque panel of text lists with an off-palette yellow arc".

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Supercar category (build #47, shelf 4), target `recreation`, and kept its scaffold module and an empty registered recipe. Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-build kit
Kit made: `spun_titanium` and `titanium_ring_480`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3), `ecc75e5e` (batch 3b) and `7551d84f` (batch 3c, seamless spun and sunray grain), made on the branch `claude/project-thread-ib67x9` (PR #18), whose history is in `main`; [manifest.json](../../../../../assets/clusters/lfa_v10_nurburgring/prebuild/manifest.json).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the real LFA meter from the press release, the owner's manual, Commons photos and the Yazaki booth video; the two real scales measured; the Rev Peak ghost, Rev Indicator, red band and right-hand menu slide; the brief's inventions named. Drive references folder with `SOURCES.md`. Evidence: commit `af2f8b84`.

### 2026-11-28 · No pre-research line in the brief
The catalog sweep of the pre-research corrections (`f21404ad`) did not change this dash: its brief carries no "Checked by pre-research" line, so RESEARCH.md §9 holds the corrections.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash. It records TJX's verdict on the family's pattern-setter `PorscheAnalog`: "amater hour".

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\lfa_v10_nurburgring\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\lfa_v10_nurburgring\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\lfa_v10_nurburgring\research\references\`, and everything else to `D:\FH6\dashes\lfa_v10_nurburgring\masters\google-drive\`. On Drive the folder held: `hero_prebuild_lfa_v10_nurburgring_spun_titanium`, `hero_prebuild_lfa_v10_nurburgring_titanium_ring_480`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-08 · Board v1 and its review
orch-supercar's subagents drew board v1 (`D:\FH6\dashes\lfa_v10_nurburgring\boards\v1\`) and added references 13 to 20. orch-reviewers (seat 1, hat 3B) answered no on 2026-12-09 (`boards\v1_review_orch-reviewers\FINDINGS.md`): SPORT faces mauve, grey and pink instead of the real white annulus or red bath; a short needle stub; flat navy wing panels; a smooth grey bezel; no shift-stage board; no ring slide; two board sets that disagree; wing labels about 14 px. A board v2 was drawn the same day (`boards\v2\`) and never filed.

### 2026-12-16 · Build chat opened; board v3
The chat "Build LfaV10Nurburgring dash" took the dash (TJX 07:47: "thats fine we might aswell spank alot out"). v2 still kept the backing-panel wings, ran the needle across the speed digits and showed an opaque red face, so the chat drew board v3 from one generator (`boards\v3\gen_v3.mjs`, rendered by `visual-review render-svg`): the white SPORT annulus with its light lifted by the revs, the real red bath at the shift (ref 14), a tapered needle from inside the disc edge, the real wing arcs with no panels, a machined satin-titanium ring with 12 through-slots, the AUTO face and the OSD ring slide. The rev limiter is built into the face and the ring (REV-LIMITER-SPEC change row): an outer-edge rev-indicator band and slot pairs closing on 12 o'clock at 0.75, 0.85 and 0.93 of shift_rpm, a steady red bath at the shift, the 12 slots strobing at the limiter. Measured: glance 0 fails over 13 states (gear 13.0:1, speed 8.0:1, static print 2.5:1 or more), static p95 0.197, strobe 16 px tall, worst 10° field 1.2 %. CHECK table and departures D1 to D7: `boards\v3\check\CHECK_v3.md`. P1 posted (POSTS.md 08:42); R0 filed in `mail\orch-supercar.md`.

## 2026-12-16 · R0 on board v3: HOLD (narrow); board v3.1
- Orchestrator · Supercar (`review\R0_v3\R0.md` on D:) held board v3 for three board fixes and passed two rule calls to Lead · Design: A, RL18 against the real white face; B, RL11/S5 against the drop from white to the red bath.
- v3.1 (`boards\v3_1\`) fixes the three items:
  1. the rev-indicator band ends at the shift, so the red bath is whole as in ref 14;
  2. the Rev Peak ghost is a dim needle-blue pointer on the band track only;
  3. static print is bigger and bolder, minimum 2.657.
- Glance: 0 fails over 208 reads. Static p95 0.197; flash unchanged. P2 posted, re-check row filed.
- Carried to code: fade the wing fill-bar roots; the AUTO needle goes white or is logged as D8.

## 2026-12-16 · Lead · Design ruling; board v3.2
- **R0 re-check of v3.1:** fixes 1 to 3 all yes.
- **Lead · Design ruling:** both exceptions granted as a recreation exception for this dash (RL18 white face, RL11 shift to the bath), on conditions.
  - Reason, quoted: the golden rule, and TJX on 2026-12-16, "copy the real look over house rules".
- **Board v3.2 (`boards\v3_2\`) meets the conditions:**
  - one constant face level, 0.721;
  - a Face light setting: Real (default) 0.721, Dim 0.360, and Dark 0.012 with house print, slots dark until stage 3, and the full Dark ladder;
  - at the shift, the slots (0.956) and the disc edge (0.181) are brighter than any build-up frame;
  - the limiter strobes ONE white-hot lamp over the real red sector (29 px, worst field 12.6 %); the bath and the 12 slots hold steady;
  - limiter off keeps its own steady element (12 slots against the shift's 5).
- **Checks:** glance 0 fails over 355 reads; luminance-only and deuteranopia views read. P2b posted; re-check filed.

## 2026-12-16 · B3 tightened; board v3.3; plate recipe written
- Lead · Design held v3.2 on B3 only. RL13 was tightened at 11:27: the strobe's on/off box must be at most 42 px on its longest side, glow included. v3.2's lamp was 145x112.
- Board v3.3 (`boards\v3_3\`) changes only the limiter:
  - the red-sector arc stays steady white-hot through the limiter;
  - only a 7° keystone at 9,500 rpm strobes, white-hot on and a dark notch off.
- Results: on/off box 29x29 px; red flash 0 px; worst field 1.7 %; on phase 4.9:1. P2c posted; B3 re-check filed.
- The plate recipe is in `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs`, with unit tests and not rendered until Lead · Design passes:
  - the satin-titanium ring as one mesh with 12 open through-slots;
  - the neutral paper grain for the white face.

## 2026-12-16 to 2026-12-22 · v3.3 passes R0; the first plate refused by this chat; board v4
- Lead · Design passed v3.3 at 11:38 on 2026-12-16. The pause of 2026-12-16 ended on 2026-12-22 (TJX: "Then get to work", as relayed by the chat "Project folder organization").
- The first ring plate (three keys and the paper grain, rendered on 2026-12-16) never went to Asset check: beside `ref_13` it reads as a flat washer. Archived in `archive\plate_v1_2026-12-16\` on D:; none of it is in the repo.
- The real meter was measured on the photos (RESEARCH.md section 11): the ring is two bevels meeting at a crest over a barrel of six steps, with 12 light pipes standing in raised lugs.
- Board v4 (`boards\v4\`) redraws the dash from those measurements and keeps every condition of v3.3's ruling:
  - the needle is long and passes behind the speed;
  - Saira for the thin type and Geist for the bold, matched on the photos' own glyphs;
  - side gauges and the AUTO face from `ref_13`;
  - the 12 pipes carry the rev stages, and the ring is a Blender render composited over the drawn display.
- The compact layout for small binnacles (`boards\v4\compact\`): the gear alone in the dial, the speed to its right, lap and stopwatch to its left. At the GT-R's 0.438x: gear 15:1, speed 12:1, strobe box 28x28 before scaling.
- Logic written before the plates: `scale.rs`, `revs.rs` and `motion.rs`, 19 tests. `mod.rs` does not use them yet.

## 2026-12-22 · Second ring look test, the other readouts, one Face light for all dashes
- **Ring look test 2:** the form is right (steps, crest, lugs with pipes) and it reads as machined metal beside `ref_13`. Refused for its finish: the metal is too warm (`ref_13` measures neutral to cool), the six steps are too dark, the spun grain breaks the inner bevel into lines, and the lugs carry a hard black outline. Look test 3 changes those four.
- **Paper grain:** the first SDXL texture was a drawn dial with numerals, not a grain; refused.
- **No clock:** the game sends no time of day and a cluster may not read the PC's. Its place shows the race position in an event and the time driven in free roam (RESEARCH.md section 5, `readouts.rs`).
- **Face light:** Lead · Design set one rule for every recreation (`common/face_light.rs`): Dim is the geometric mean of Real and Dark, Dark is 0.195 for print, and metal gets one factor. Board v4 follows it, with larger and heavier labels on Dark.
- **The red face keeps black numerals with a white edge**, as photo 14 shows. The first drawing's edge was too thin (1.6 to 2.3:1 at the glance size). Measured again, the real edge is as wide as the stroke; drawn so, every numeral passes (2.9:1 or more), and the lit white ones are not needed.
- **The board against the photos at high zoom:** SPORT, the gear and AUTO's numerals were too light and in the wrong cut, the side gauges' outlines and red shoulders too bright, a dark track stood behind the bars and the fuel pump was an outline. All fixed (RESEARCH.md 11.4 to 11.7).
- **The ring's marks are lit white at rest**, as on every photo, under general rule A of 2026-12-22 (a part copied from a named photo may use the recreation levels). From 60 to 75 % of the shift rpm they give way to the rev lamps, so the ring reads as in v3.3 from stage 1 on.
- **No paper grain:** general rule B of the same day allows a surface texture only where a photo shows one, and none does. The dash's ComfyUI asset becomes the cabin picture that the ring's metal mirrors.
- **The recipe holds the measured ring.** GitHub's check found a fault the stand-in tests had missed: the highlight knee worked on encoded values instead of light. Fixed.
- **The scale follows the ring's marks (proposed for the R0).** On other cars v3.3's law put numerals between the ring's 12 marks, and a learned peak power could have moved the scale while driving. Board v4 draws one mark as one step of 500, 1,000 or 2,000 rpm: the end is 1.1 times the limiter, rounded up; SPORT's top stands two steps under it and the knee four steps under the top. The review car's face is the same as before, file for file.
- **The peak marker** was a small wedge in the needle's own blue. The real one is the needle's afterimage in the opposite colour (manual p. 71), so it is now a red needle on SPORT and a blue one on AUTO.
- **The limiter's flash box** measured 70x70 px, because the drawn metal reflected the strobing keystone. The reflection now takes the lit state in both frames: 29x29 px.
- **The menu:** the real meter's right-hand gauges go out when the ring slides. Our OSD glides the whole dash aside instead, and a dash is not told that the OSD is open. The R0 decides whether the ring's own slide stays.
