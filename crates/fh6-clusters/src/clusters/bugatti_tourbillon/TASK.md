# BugattiTourbillon: task

## Now

- 23 December, 06:22 UTC. GitHub 51261905590 compared 392 stills against c76330f9 and returned only the four Tourbillon references. I inspected idle, cruise, redline and braking. Each 768 x 329 result is identical to the 97b89c32 film sample in every channel, including all visible lettering. The instrument occupies 504 x 265 px at this size. These four replace the stale placeholders that failed the fit check in 51261886441. The isolated board exports separately verify the selected TJX mark, both frame choices and eight states. All sixteen match their sources exactly.

- 23 December, 06:02 UTC. The shared lettering and TJX mark landed together on main at c76330f9. The same 29 film PNGs now run on that base. The frame switch retains the three dial seats when the housing is off. A local combined preview confirmed that the four 97b89c32 reference candidates fixed the old placeholder extent in the fit test, with 17 cases passing. Redraw against this head for the TJX mark.
- The original eight PNGs and seven packed scenes were checked on Drive. See review/codex/film-native129 for the matched photo and film sheets, rims at 3×, plain readout comparison and blur results. The old and new speed and gear samples agree. In the v3.0a proof the shift changes 8,112 pixels and the limiter changes a single 15 by 25 patch in both layouts. Speed passes at 5.5 to 7.1. The small gear reads 3.5 to 4.2 against the general target of 7. Some unit readings fall below 2.5. Keep the master art and evaluate the live type separately. Flag the initial left rim measurement and bridge highlight for Asset check.
- TJX, 23 December. Keep the original 5K Blender renders, every finish and Digital Obsidian. The eight 5760 × 2240 masters and the packed scenes are in the dash archive (see SKILLS.md). The lighting trials in study2 are excluded. The aluminium casting stays on by default.
- The active work is on `claude/dash-bugatti-tourbillon-film` from `b8fcd1c7`. Its recipe, live code and 29 PNGs match `71d5306c`. The five shared files carry the Tourbillon entries only. PR 135 is the historical branch and includes work on other dashes. Do not merge it or reuse the old goldens.

- **TJX does not accept the rendered hardware of `388a01f1`.** TJX, 2026-12-22, 19:52 UTC, after the live bench on the screen, word for word: "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners". TJX, 2026-12-21, on the film's renders: "it looks insane realistic compared to what you did". The passes of Asset check, Lead · Design and orch-hypercar on plate round 24 no longer count.
- **The target is TJX's film, not the photo of the real car:** `D:\SimDash-Tourbillon-v004-Q01\PM\material-pairs\cc15r\arch-r98\al-0900.png`, at the dash's own size on the screen.
- What stays: data, layout, figures, marks, motion, limiter, shift cue, timing, options.
- Stage: new hardware out of the film's own scene, from `71d5306c`. No panel runs on `388a01f1`.
- First claim on every line, right behind the merge that is next (BRIEFING section 3): TJX made this dash the priority on 2026-12-16.

## Next action

Verify the new fit test and the 392 reference stills on the same head. Ask for Asset check on the original materials and take the gear and unit readings through a separate readability study before any change to the live type. Keep the 5K sources and existing print intact.

The four previous stills are under `renders/2026-12-23_frame_on_off`. See `review/codex/code-71d5306c` for the same-size comparisons. Continue item 11 with Asset check and board v3.0a. Then regenerate and inspect the four goldens, finish item 8 and run the panel once. Follow `look/tjx_2026-12-22/ORDER.md` before the generic film guidance.

## Left, in order

### 1. The movement, as the car has it
Lane: the 3070, Penpot.
Two side wheels in mesh with the hub's own, none at 3 o'clock; both crosses with flat-ended windows; cocks in the cross's steel, on the right dial too; the right dial's wheels with 52 teeth; five arms, each one outline; the hub's collet and bore; the open part of the speed hand; the two long arms as sprites that swing with their hands and stand still at a steady speed (Lead · Design, 2026-12-22, no. 109).
Done when: board v2.9d shows each of them beside references 02, 09 and 11 at one scale, every traced part sits within 4 px of reference 02, and the two long arms are sprites.
- Done: built and drawn; the sheet is `D:\FH6\dashes\bugatti_tourbillon\review\v2.9d\movement_02_11_09_ours.png`. The reviews of items 4 and 5 say whether it holds.

### 2. Openings, pods, badge slot and figures
Lane: Penpot.
The openings and the pod edges retraced; the badge slot; 1001 at the end of the power scale; the tyre icons, F, R and the lower 90 clear of the hands; the white line on the rev ring from 0 up to the hand, at 0.50 at idle and cruise, with the passed figures at 0.75 and the others at 0.45 (Lead · Design at R0, 2026-12-22).
Done when: an overlay shows `LOWER_IN` and the pod tops within 4 px of reference 02 or explains the rest by the photo's perspective (the pod tops on reference 01 too), the Toyota badge and the Bugatti oval read at 1:1 and 3x (AHP11), CHARGE measures 2.5:1 or is dropped, the ring's line and figures measure the levels above, and no print lies under a resting hand.
- Done: built and drawn; the sheets are `openings_photo_plate23.png` in the same folder and `boards\v2.9d\badges\P1_badges_four_marks.png`. The reviews of items 4 and 5 say whether it holds.

### 3. Metal and depth against the film
Lane: the 3070.
First the sub-dial faces: brushed in a sunray, as references 04, 07 and 11 show. The ruling of 2026-12-16 for plain ones was wrong. The body is 0.05 or darker, with one soft pair of rays from the key light and the print as passed. The frosted grain goes. This dash's ComfyUI asset is the brushing of the right dial's cross, from the hub outwards, as a picture without the seam repaint (Lead · Design, 2026-12-22, 14:57 UTC).
Then compare the plate with the film's aluminium still at the same size: gear depth, the arms' bevel, cover glass, deep walls in the openings, the ring's join between 0 and 4, the stones' second hue.
Done when: the faces read as a brushed sunray beside references 04, 07 and 11, a brushing from ComfyUI shows the lines of its 1024 px picture at 1:1 (A12), and each of the six is changed on the board, or kept with its reason in `HISTORY.md`.
- Done: built and drawn; the reviews of items 4 and 5 say whether it holds

### 4. One R0 for the whole round
Lane: a review.
One row to Lead · Design with the sheets of items 1 to 3 and the open question below. orch-hypercar walks AHP3, AHP5 and AHP11 again on the same sheets.
Done when: both say yes to board v2.9d.
- Done: Lead · Design yes (14:30 UTC); orch-hypercar on the code render of head 2b8db388 (17:42 UTC): beside photo 02 yes, the wheels' shadow on the arms (FG5) goes into the round of item 7

### 5. Final plate and sprites
Lane: the 3070, a review.
One full-size render with all that R0 changed, and one row to Asset check with the FG1 to FG12 answers and, if ComfyUI makes the brushing, its 1024 px picture.
Done when: the plate, the covers and every sprite have PASS on A1 to A12, and Lead · Design passes them at 1:1 (stage 4). No drawing code uses them before that.
- Done: all three passed (16:38 to 16:42 UTC)

### 6. Code
Lane: a build slot.
Two trains in `train.rs`, each side wheel with its own hand at -32/30, and the right dial's wheels at -39/52. Speed, the upper hand, has the deeper hub wheel and so the wheel at 6 o'clock and the left arm; the revs have the others. This is a reading, no photo proves it. What must hold is that each wheel turns in step with its hand and against the wheel it meshes with (Lead · Design, 2026-12-22, no. 108).
Then the two long arms on their hands (item 1); the ring's white line and figures (item 2); both centre hands held to the data; the covers over the wheels; 1001.
Done when: the code draws board v2.9d, and GitHub's check (dash tests, `dash_gates`, clippy) is green on the pushed head.
- Done: written, the dash's own 40 tests pass; GitHub's check runs on every push

### 7. The look check on the code render
Lane: a build slot, a review.
Done when: Lead · Design says yes, and the hands read at 4.5:1 against the cross at idle, cruise and shift (4.23, 4.65 and 4.49 on 2026-12-16).
- Done: looked at on head 2b8db388 (17:44 UTC): the look is approved but for the shift, with seven points for one round; the sheet of that round is open

### 11. The film's hardware (comes before items 8 and 9)
Lane: the 3070, a review, TJX.
The still plate rendered once from the film's own scene (its parts, metal, lights, exposure and view) at twice its size on the screen, without hands, lit stones or anything that changes. Hands, hub, stones and their red light as layers from the same scene in the same metal; the kit draws the hands' shadow by their height; no even outline round anything. Where the recipe has changed since the film (movement, rev ring, right dial, housing colour), the film's version comes back. Highlights at most .35 and p95 at most .20, held by a knee at the top, never by lifting the body. If the shift ring or the heat colour needs the metal ring lit, it is lit as a lamp over the dark ring.
State, 2026-12-22, 22:10 UTC: the Project Lead's yes for the metal came at 20:58 (hands three times as bright, rims held at 0.35, stones at rest as dark as the film's, the line inside the rev ring becomes the ring's own polished lip or goes). Both renders are done and stand on the film's picture (median 1.6 of 255 at the screen's size). The code is written; the pictures come from `post.py` on the drive.
Left of this item, in order:
1. Done (22:16 UTC): the stills beside the film at 1:1, every state; `renders\P5_code_beside_film.png`, `P5_code_shift_limiter.png`.
2. Done (2026-12-23, 01:09 UTC): the recipe writes the same files; its 103 still parts, wheels, cocks, hands and nine lamps are the film's own (`scripts\parity.py`). Its pictures against the ones before: mean difference 0.4 to 2.1 of 255 (noise), the same light. Wanted differences: a wheel at speed keeps its light where the lamps are; the small hands' pins are clean discs.
   The outside frame is the driver's choice (TJX, 2026-12-22, 22:05 UTC: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option"): the menu's housing row, `housing.rs`. Off takes the casting away and nothing else; each dial then stands in a rim of its metal, 9 or 10 px wide (`rims` in the recipe).
3. Rows to Asset check, board v3.0a in Penpot.
4. Done (01:52 UTC), but for the new goldens: this dash's row in `binnacle.rs`: its own case (`cased`) with the outside frame, three dials (`Stand::Dials`) without it. That is what it stands on when the car's display is only dimmed (TJX, 2026-12-22, 21:50 UTC); looked at over the two cars of `reviewers\dimmed`, nothing of the car's display reads through a dial. Letters stay print that the code draws, but for the three engravings in the metal (1/250, CRAFTED BY TJX, 99 to infinity).
5. Done (2026-12-23, 01:50 UTC): the pages tell the film's hardware; the values are in `RESEARCH.md` section 12.
6. Done (01:38 UTC): the step to the shift. 9,520 px change by 1.5:1 on its first frame (4,000 asked), the shift is the brightest picture, and on the limiter only the 28 px flash. The frames are of the code before the goldens; measure them once more on the final head.
7. Done in the code (01:51 UTC): the window's speed and gear in Barlow Condensed 600 (the lettering plan, `D:\FH6\orchestrators\reviewers\modern\dashes\bugatti_tourbillon.md`; TJX, 2026-12-22, 21:39: "Way better font"). One figure every 0.64 of its height, as on photo 02; at the plan's 0.58 two 4s would touch.

How (worked out on 2026-12-22; the proof's scripts and layers: `look/tjx_2026-12-22/`):
- **Scene:** the part builders of recipe `ec65a6fa` (its `build_exploded`, floors in gunmetal) hold all 45 kinds of parts of the film's scene. The film adds: stones as pressed spheres (radius 7.8 and 5.4 px, height 0.62, clear coat, glow 3.2), four soft lamps round the plate, every lamp 2.2 times as far away and as large. Seen straight on without a lens, 3 stops down, as rendered: no grade, no lift. **Light of the film's shot (found 2026-12-22, 21:18 UTC):** the whole rig turned 25 degrees to the left, the library's swing position 1 (key 290, rim 110, walls 335, 65, 155 and 245 degrees), every lamp at its normal strength. The dash's rest picture uses that rig; its light swings from there to 50 left and to 0.
- **Layers,** each rendered with everything else present but unseen, so shadows and reflections are right: the still parts below the wheels; the wheels; the bridge with the rev ring, cocks and dark stones; the light of each stone (lit minus dark, added); hands; needles; hub.
- **Turning parts under still lamps:** a strip of the same part at many angles, the camera turned with it. The code turns the picture and fades between two neighbours, so shape stays sharp and the light stays put. The light swing is an offset of that angle.
- **Heat colour and rev line:** light added on the metal of the ring and its polished lip; the four steel tabs stand over it.
- **Shadows of the hands:** two soft ones each, contact and cast, by the hand's height.
- **With it, from orch-hypercar (20:05), done:** the gear holds steady on the limiter in the code and on every page; the three speed digits stand on the dial's axis; at the OSD's 70 % size every figure reads, and the smallest names (BOOST BAR, CARBURANT, NM X100, HP) are 5 to 6 px high and hard to read, without a loss of data.
Done when: one sheet shows plate and hands in the cruise position beside `al-0900.png`, both 998 px wide and once at 1:1 of the master; orch-hypercar, Lead · Design and the Project Lead have it; TJX has seen it. Then the code, the goldens and one panel.
- Done: no

### 8. Verify
Lane: a build slot, the 3070, WSL goldens.
`main` is merged; the dash reads its Face light and `limiter_held` for the ring, the line, the rubies and the gear.
Done when: the blind read passes on the code render, the flash audit passes on at least 21 held-limiter frames, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 9. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens.
Done when: every closing line is answered, orch-hypercar has run the six-lead panel, each confirmed finding is fixed, or reported if it is no gap in hardware or recreation, and `MERGED BugattiTourbillon` is posted.
- Done: no

### 10. Skins in the OSD, after the merge
Use the original 5K set for aluminium with rubies, rose gold, black titanium, forged carbon, burnt titanium, white ceramic and Digital Obsidian. Cruise and shift are two live states of the same digital finish. The earlier recipe is available for reference in `4f8b03ad` and `ec65a6fa` of `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`.
Lane: the 3070, a review, a build slot.
Done when: each skin has its Asset check pass and the OSD's Skin row switches them live (with Orchestrator · OSD).
- Done: no

## While you wait

- Watch Bugatti's film on the cluster (episode 13; the channel is in `references\SOURCES.md`) frame by frame: does it bear out the reading of item 6, and what moves the sector, the lever and the short arm? These three stand still until the film shows it ([SKILLS.md](SKILLS.md), motion plan).
- Prepare the evidence for AHP1 to AHP12: references 02, 09 and 11 beside the board at one scale and one exposure, and the eight blind-read frames.
- Next round, not this one, each on the board first:
  - the gear figure larger than the car's, to reach 7:1 at the glance size;
  - the end of the rev scale (9, 10 or more) readable at a glance: both blind readers missed 7,000 on a scale to 10;
  - the passed part of the rev ring: a dark purple that reads as a tint, a brighter straw;
  - the soft red glow round the red prints, and the last figure's red a touch darker;
  - the tyre hands clear of the 50;
  - the logo as sharp as on the board, once the kit can sharpen it.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| None. Both of 2026-12-22 are answered: the monogram stays, and the gear stays white in the window's own proportion (Lead · Design at R0). | | |
