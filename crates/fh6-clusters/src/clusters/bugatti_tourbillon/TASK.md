# BugattiTourbillon: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-16 (13:40 UTC)

- Status on `main`: ☐ (the scaffold). Draft PR #135, branch `claude/admiring-cray-fd889f`.
- **Board first** (TJX, 13:20, in Lead · Design's chat: "it does wowrk biy biulding a board first is usually better when this complex"). No code or recipe change beyond what the plate renders need until the board passes R0.
- Board v2.9a (`D:\FH6\dashes\bugatti_tourbillon\boards\v2.9a\`, Penpot page `07 · BugattiTourbillon` at y 20560 and 25300) carries Lead · Design's four fixes, with the 13:27 plate at 1:1 beside ref 02. **Its blind read fails** (`review\v2.9a\BLIND_2526.md`): gear and speed 8/8; revs called high 0/6; the rpm hand is lost in the X's bright bevels. R0 has not been asked.
- The code and recipe of v2.9a are committed as work in progress: the release build compiles and renders. The dash tests, the recipe tests, clippy, `dash_gates` and the goldens have **not** run on it.
- **TJX at 13:36: "your missing fdepth, materials, cluster accuracy".** Ref 02 was traced (`boards\\v2.9b\\MEASURED.md`). The v2.9a hull, all four openings, the rev ring, the window and the left carrier are wrong; the dial centres and radii are right.
- **TJX at about 14:24 on round 2: "its close but as you see bevels ,issing, inside bevels, depth and complexcity, accuracy".** Round 3 (commit c24c7aef) adds the bevels, rolled rims, milled X and V brackets. Round 4 fixes the X grain, the gold seats, the pod gap, the hands and the ring sheen.
- **TJX at about 14:32 to 14:35 on round 3: "so close", then "also cutouts are off", then "how theyre milled, on bevels / depth there , location".** Round 5 rebuilds the four cut-outs as milled pockets from two edges traced at 5x on ref 02 (`UPPER_OUT` / `UPPER_IN`, `LOWER_OUT` / `LOWER_IN`): roll-down, dark ledge, fine bright inner land, then the hole. The overlay check is `cut.py` in `boards\\v2.9b\\`.
- **TJX at about 14:59: "dont forget alot of the text is just been slapped on not careflly placed and like all our dashes we have the current cars logo somewhere".** The board's lettering is now placed by measurement at 4x: the right dial's two scales run -135 to +135 degrees (the code still has -140/280 and -120/240), torque figures at 0.612 of its radius, power figures at 0.903, curved PUISSANCE V16, CHARGE on the steel ring, speed figures by clearance from their tick. The car's logo sits in the digital window opposite the gear (zone 50 x 34 px, centre +76, +135 from the dial centre); zone.rs moves there with the code.
- **Blind read 2916 (14:57): not a pass.** Gear 8/8, speed 8/8, rpm hand 7/8 (hidden under the speed hand; it now draws on top). Record in `review\\v2.9b\\blind_read_2916.md`; packet 2917 has two overlaps. Lead · Design is asked whether 82-84 % means of the shift point or of the limiter (mail row 14:58).
- **TJX at about 15:02: "also the red jewels dont look exact. not only that but i think we can now add out own unique 100x better than the original spin on things whilst tightening everything".** So the real hardware stays 1:1 and our own light goes on top. Board v2.9c (`boards\\v2.9c\\gen29c.mjs`, sheet `P1_living_movement.png`): (1) the rev ring heat-colours behind the rpm hand (straw, bronze, purple, blue, scaled to the car's shift point); (2) the bearing rubies light at 80, 86, 92 and 97 % of the shift point (12, 3, 6, 9 o'clock), the top one at the shift; (3) rubies drawn by the kit from the photo: smooth dark stone, pivot hole, one glint, black shadow ring, radius 7.8 px at 0.282 R/0, 0.335 R/85, 0.267 R/180, 0.342 R/275 degrees, and 5.8 px at 0.647 R/0. Recipe still to do: a fourth bracket at 275 degrees, the 3 o'clock one to 85, no baked rubies or raised seats.
- **TJX at about 15:04: "yes we can also try different metals / materials / colorways etc and implement the easy switch to kilometers if people have that set but can be switched in the osd its mph by default".**
  - km/h: the app already has it (`SpeedUnit`, default MPH, OSD row "Speed units"), and this dash already has a 550 km/h scale (every 50, minor 10). With the code move: keep both faces, place the figures by clearance, and test the live switch in the OSD.
  - Colourways: `gen29c.mjs` takes JEWEL and UNIT, `ways.py` tints the housing only (dials stay). Four shown: aluminium/ruby (default), black titanium/ruby, rose gold/sapphire, blue titanium/emerald. For the code: tint the housing at run time from one mask, no second plate set; look first at what the OSD's colour modes already offer. Whatever the stone, the shift itself must still read red.
- **Lead · Design, 15:03 (replaces "it now draws on top" above):** the speed hand stays on top, as on the real car; boards changed back. Round 12 makes the rpm hand readable at overlap by its own form: tail and counterweight past the hub, a taper wider than the speed shaft so an outlined edge shows on both sides, a different length. 82-84 % is the brief's bands: shift and limiter frames each right in at least 7/8, the 82-84 % frames called mid or rising in at least 7/8, rpm hand 8/8 with two overlaps.
- **TJX at about 15:05: "as we normally do, use the porsche logo we have or TJX for brand".** Boards and review renders show Porsche (ordinal 3667), or the name TJX; the live dash still follows the car. The zone moved to the window's bottom row (96 x 13 px, centre 0, +165.5 from the dial centre; this replaces the 50 x 34 zone above), the unit went to +76, +142, the speed to baseline +155 at size 45. Still to do: a badge-shaped logo (Bugatti's oval) is too small there, so wide wordmarks and the name take the row, and badges take the right slot with the unit under the speed.
- **Plate round 11 is rendered** (recipe tests 5 passed) and its assets are committed.
- **TJX, about 15:08 to 15:12:** "we have usuage for different materials and styles, id also like a complete switchup and after youve rendered each new skin, to try a more digital cluster approach just see ow it goes and maybe even the neon having a type of siri glow"; on the first picture "not bad for a first try you know where refinements can be made"; then "the arms could have a siri styled bevel maybe easier to see im unsure you decide per skin / material design as having like 7 would be cool af with there own colorway / metals etc".
  - Plate round 12 is rendered and committed (02b207f9): wide rev hand, four ruby brackets; sheet `boards\\v2.9c\\P4_round12_vs_real.png`.
  - Skins: `BUGATTI_SKIN=<name>` renders only the plate to `D:\\FH6\\dashes\\bugatti_tourbillon\\skins\\<name>\\`. Seven: aluminium/ruby (the real car, no arm light), black titanium/ruby (ember bevel), rose gold/sapphire (no arm light), forged carbon/amber (amber bevel), burnt titanium/amethyst (heat-coloured bevel), white ceramic/emerald (no arm light), obsidian digital (full flowing light).
  - Digital study: `boards\\digital\\digi2.py` (picture and `mp4`). These are studies; the shipped dash stays the 1:1 aluminium one, and how skins are picked in the OSD is not designed yet.
- **Blind reads on board v2.9c:** 2918 not a pass; 2919 gear, speed and zones 8/8, shift and limiter right, rpm hand 7/8, so not a pass (records in `review\\v2.9c\\`). Lead · Design is asked (mail, about 15:19) whether the rev ring's edge may carry the revs at overlap.
- **Plate round 13 (in the recipe, rendering at 15:20):** spear-headed rev hand, the real bored hub collar, crisper anglage, darker gear train, top jewel's cock in the tabs' steel. Board: the whole rev ring burns red at the limiter, the red line is 3 px at 0.478 R up to the 10 (measured on ref 02), the lit index outside the ring is gone. Next: read 2920, then R0. Still open from the reads: numerals' relief, the left dial's engraving, CHARGE, cover glass.
- **Seven skins sheet sent** (`boards\\v2.9c\\P4_seven_skins.png`, `seven.py` in the scratchpad's copy there); ceramic gets gold bezels and bevels, carbon gets metal bezels.
- **Lead · Design, 15:24, rules (a):** at a full overlap the revs may be read from the end of the heat ring; no arrowhead (round 14 puts the real hand back). Term for the next read: revs right within 0.3k from the hand or the ring's end in 8/8; the hand itself in every frame with the hands more than 5 degrees apart; the ring's end a crisp edge. RL13: the ring all red at the limiter only if steady, strobe at most 42 px with no red on its on-phase. RL1: the rubies part of the movement. The ring may not lift the static p95 at rest. Quote TJX's "own unique 100x better than the original spin" in the R0 request.
- **TJX, 15:21 to 15:28, on the skins and the digital study:** "black titanium no offense doesnt need that amber all over and even the forged carbon ?"; "the forged carbon loooks almost rusty"; "just to add the digital should yes be modern and i like the outer glows but just as elegant, easy to read, modern motorsport font"; "you can use comfy ui for 2d". So: no arm light on black titanium and forged carbon, carbon from a clean ComfyUI flake tile with diamond stones and metal rims, digital in Saira SemiCondensed with a finer ribbon (`digi3.py`) and a ComfyUI silk-light texture along the rev ring.
- **TJX, 15:33, on the digital animation:** "yes also the digital animation does look abit too AI dont you agree instead of modern". So: no rainbow, no wobbling strands, no travelling light, no silk texture. `digi4.py`: one colour (Bugatti blue, or ice white), a crisp light pipe cut at every 1000 rpm with a white index at the revs, frame light steady, all red at the shift point.
- **TJX, 15:35 to 15:40, on the digital study:** "could we have another version of ice white that is slightly cold blue it does change on the rev limiter to red near gear change"; "nice and maybe bar and torque could also be represented in a modern way"; "the glow looks good but rev limit gets abit crazy on the material". Now `digi5.py`: glacier (cold ice white), the red runs back from the marker near the shift, boost as 20 compressor blades (0.1 bar each), power and torque as two bars meeting at the top, red on the frame only a thin dim line.
- **Blind read 2920 on round 14: PASS** (gear, speed, revs 8/8; shift and limiter right; record in `review\\v2.9c\\`). Its findings taken into round 15 (rendering at 15:40): slotted hands, top jewel's cock traced on ref 02, one clean red arc to the 10. Still open: the heat ring from 0 to 4 looks like an overlay, gear depth, cover glass, deep walls in the lower openings, the gear figure's size. Next: file R0 with Lead · Design, Penpot board.
- **TJX, 15:41, after asking for the ETA on Blender and the animations:** "make sure you have it for ALL SKINS AFTER". So: every skin is re-rendered with round 15's details and gets its own animation (the six analog skins from the board, the digital from `digi5.py`).
- **Order now:** round 11 render (right-dial batons, blue-grey X) with `build7.sh`; recipe round 12 = fourth bracket at 275 degrees, the 3 o'clock one at 85, baked rubies and raised seats out; then the blind read on board v2.9c (packet 2917's states, logo masked; gen_blind.mjs must take v2.9c's layers), then Lead · Design's R0 and the Asset check row, then code.
- **Exact next step, board v2.9b** (TJX: "Bugatti finishes today"; `--priority merge` on every lane, Project Lead 14:03):
  0. State at 14:52 UTC: round 7 is rendered and committed (3e596186), sent to TJX as round 6 plus an evened X. Round 8 levels the hands (they clipped to flat white) and caps the steel sprites at 0.75; `build7.sh` then `blind.py` (both in `boards\\v2.9b\\`) render it and rebuild packet 2916. Steps 2 to 4 below are next. The build slot and the 3070 are held for this dash until merge (Project Lead, 14:33).
  1. Done for rounds 4 to 7: render, then run `sheet29b.py` (copied to `boards\\v2.9b\\`): it composites the plate with `gen29b.mjs` beside ref 02 and measures it. Compare at 3x, post to TJX.
  2. Blind read of the board: seed 2916, glances are the full 4K frame at 1430 x 804 (`mockups/blind/2916`, key in `review\\v2.9b\\`; rebuild the packet on the new plate). Revs right in at least 7/8, the rpm hand 8/8. Then Lead · Design's R0, Asset check's row, Penpot.
  3. Dash code: move mod.rs, draw.rs, train.rs and zone.rs to `MEASURED.md` and `gen29b.mjs` (window, rev ring 0.522 R, zone 0.447 R, sub-dials, wheel 26 px with 30 teeth at 0.283 / 0.337 / 0.263 R, no centre wheel, the new `brackets` sprite over the wheels, new hand sizes). Not started; the code still draws v2.9a on the new plate.
  4. Dash tests, clippy, dash_gates, goldens twice on WSL lavapipe, HANDOVER, then ring orch-hypercar at each step (its 14:35 row).

## What is left, in order

### 1. Look at the real cluster (step 1)
- Done: yes (RESEARCH.md §11, orch-hypercar, 2026-12-01; v2.7 measurements on reference 02 and the MPH plate of reference 12).

### 2. Run the reuse gate (step 1b)
- Done: yes (RESEARCH.md §11.5).

### 3. Draw the board (step 2)
- Done: no. The realism rework reopened it: v2.8a passed R0 at 11:39, v2.9 was held at 12:54, and v2.9a fails its blind read (13:35).

### 4. Blender and ComfyUI assets (steps 3 and 4)
- Done: no, until Asset check passes plate v3 and the sprites, and Lead · Design passes stage 4.

### 5. First build and direction check (step 5)
- Done: yes (the first code render, 2026-12-16; TJX: "yoo nice dont drift from the real one needs 1:1 we do mph", which became board v2.7).

### 6. Build the dash (step 6)
- Done: yes (`b40389d2`; no `Scaffold::new`; `dash_gates` warm-frame allocation green).

### 7. Test the maths (step 7)
- Done: yes (`cargo test -p fh6-clusters --lib bugatti`: 23 passed).

### 8. Verify (step 7)
- Done: no (goldens twice on lavapipe, live bench active, scaffold and parked, flash audit on the held limiter, product page).

### 9. Product page, handover, closing review and panel (steps 8 to 10)
- Done: no.

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- Asset check 12-16 (Check 4): plate v3.2 and the 14 sprite stems PASS at 9efbe36f. Nit: 2-23% of the movement sprites' pixels clip at 255 (rack k1 23%), so bake `cap_highlights` into the next re-render.

## TJX, 2026-12-16, 15:58 to 16:11 UTC

- "yes the bevel in the middle i think could be tidied with the outer body dont you think? the same for the digital it really needs to go through comfy ui and blender": the housing runs flat into the main dial (round 18, reference 02); the digital is modelled in Blender with ComfyUI stone and ice (`digital_scene`).
- "yes also middle main circle bevel look at the bottom with the body what do you think": one slim strip of metal runs under the main dial, as on the real car.
- "we can do way better like with the white gold way better": each skin's metals now run through the whole movement and its sprites; white and gold has emerald dials.
- "in the left cluster this text thats in the fabric can we change to "Crafted by TJX"  keep "1/250" just make this cleaner and the other cluster Change this V16 to idk something creative and fitting": CRAFTED left and BY TJX right of the bottom, as a watch splits SWISS MADE; 1/250 stays; the right dial first read FORCE VIVE, which TJX turned down at 16:12 ("no force vive is so gay lol"), then UNLEASHED, then 99 – ∞ ("No change it to 99 - infinity or something cool a word from underachievers or joey badass").
- "also can you present a graphic of the first model but blown up showing each layer right at the end": an exploded view of the aluminium dash, sent last (`build_exploded`).
- "i dislike the green on the gold": white and gold takes black onyx dials and diamond stones; the emerald is dropped.
- 16:17, "if anythinng is every embossed or woven make sure to do that or imprinted instead of the crafted by TJX etx as white text": 1/250, CRAFTED and BY TJX are cut into the plate and 99 – ∞ stands on the power ring in polished metal, all modelled in Blender (`Lettering`), not printed.
- 16:21, "lowkey digital did look good with oled black backgrounds": the digital skin's screens are pure black, `#000000`, behind every figure.
- 16:30, "the exploded could be much better and in depth, explaining animation , the process and credit me in blender or comfy ui making this", then "dont forget the penpot drawings and the remakes always credit me or talk in first person like i": a making-of film outside the repo (`D:\FH6\dashes\bugatti_tourbillon\film\`): the layers one by one, the Penpot drawing, the remakes, Blender, ComfyUI, the seven skins; first person, credited to TJX only.

## TJX 2026-12-16 17:02 to 17:10 UTC: skins in the OSD

- "eta on films and also to change skin of this and analog to digital let the OSD do this": the OSD gets a Skin row for this dash (Aluminium by default, the other metals and colourways, Digital), live on the D-pad. Not built yet: needs a config field per dash, the skins' plates as runtime assets, and the OSD row (orch-osd).
- "show how you can change skin also via the OSD in the video its like a showcase": a chapter in the making-of film.
- "i have 99% usage i just want this priority and the dashes etc nothing else".

State: the code port of board v2.9c is written (draw.rs, train.rs, zone.rs, art.rs, mod.rs) and compiles. Next: compare its render with boards\v2.9c\round20, then dash_gates, clippy, stage 4, blind read, bench, goldens, HANDOVER.

## State saved 2026-12-16 17:20 UTC (weekly usage at 99%; continue after the reset, 2026-12-22 13:00 UTC)

Done: plate round 20 passed Asset check (the brackets at 0.90 ink are in the code, `LEVEL_BRACKETS`); Lead - Design R0 passed; board v2.9c is in code; 30 dash tests, 15 dash_gates and clippy on fh6-clusters pass. Code renders: `D:\FH6\dashes\bugatti_tourbillon\renders\code_v2.9c`. Only the aluminium skin is in this build.

Next, in this order:

1. orch-hypercar step (a) re-walk (`mail\BugattiTourbillon.md`, 17:45 row; crops in `review\gate_step_a_77a45c60\`): six hardware items go to the board first, in one round, with a Lead - Design R0 re-check on those lines only: speed hand length (0.80 in the recipe, 0.84 R in HANDOVER), power hand about 21 px short, racks and levers missing in the open ring, lower openings 13 to 20 px short, hull over the pods, square-emblem demo for the badge slot. Items 7 to 10 are code or doc only. Nothing merges before these are closed.
2. Hand against cross arm on the code render, a rough reading: cruise 4.65:1, shift 4.49:1, idle 4.23:1 (term: 4.5:1). Measure it properly and lower the arms or lift the hands.
3. Lead - Design stage 4 (asked 17:15) and the blind read on the code render, then ring (c).
4. Flash audit, live bench, parked and dimmed GPU, goldens twice on WSL lavapipe, MEASURED, HISTORY, matrix row, HANDOVER, workspace gate, then ring (d); the panel; rule 16.
5. After the merge: the Skin row in the OSD. Every other skin needs its own Asset check PASS first.

The film: `D:\FH6\dashes\bugatti_tourbillon\video\making_of.mp4`, its edit in `film\edit\cut.py`. The menu chapter shows the Skin row as planned; the OSD does not have it yet.

### After the save (17:25 UTC)

- Lead - Design stage 4 on b7c9eb07: PASS, one must-fix (tyre icons instead of oil and coolant): done in code.
- Gate items 1 and 2: the speed hand is 0.84 R and the power hand 0.92 of its dial, in the recipe and the code. The render is `D:\FH6\dashes\bugatti_tourbillon\renders\code_hands`; Lead - Design still has to re-check it.
- Item 4: the outer lip of the lower openings already meets the photo; the inner hole (`LOWER_IN`) stops short at the window-side corner. Retrace it at 5x, board first.
- Open: items 3 (racks and levers), 4, 5 (hull over the pods), 6 (square emblem demo), the RESEARCH rows (8, 9), the clamp-tab fold line and the hand contrast at idle.
