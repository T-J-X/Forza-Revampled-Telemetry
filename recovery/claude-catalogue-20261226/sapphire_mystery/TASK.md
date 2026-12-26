# SapphireMystery: task

## Now

- Stage: board
- Board v1r6 was reviewed by Lead · Design on 2026-12-09. Passed: the painted crescents and the black core are gone, gear "10" fits at about 136 px, gear at 17.2:1 and speed at 7.5:1 or better. Not passed: the glass does not bend anything, each lens is a hairline circle over black, the scale is nearly invisible below the redline.
- Measured and computed on 2026-12-22: at the allowed 0.20 v1r6's 10 px dots and cap 28 numerals reach only 2.0 to 2.4:1 at 960x540, under the 2.5:1 asked for, so more light alone does not mend the scale. No dot stands at 12 o'clock. The hand is 5 px wide beside the stone and 1 px near its tip, where the real shape gives 19 and 22.
- Lead · Design ruled on 2026-12-22: the hand is a Blender sprite in three light keys, the ComfyUI asset is the panorama that the sapphire mirrors, and the rim's tint is `#9E51FF`. The dots, the numerals, the form of the hand, the rim on the limiter and the disc are ruled too (item 1).
- On `claude/orch-liquid-glass-d0376d` (`8e469a0c`, 2026-12-15), not on `main`: research section 0 and the lume dot recipe. `mod.rs` is the shared scaffold there and on `main`; the goldens show the scaffold. No asset is rendered.
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC and still was on 2026-12-22 09:29 UTC: new chats wait for PC memory (`D:\FH6\orchestrators\efficiency\LOG.md`). Its mailbox holds orch-liquid-glass's GO of 2026-12-16, open. There is no `POSTS.md` yet.
- Needs: Penpot, then a build slot, then the 3070, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\sapphire_mystery\archive\pages_2026-12-21\`.

## Next action

Draft the four rev states of board v1r7 as SVG, draw them with `visual-review render-svg` and read them with `visual-review glance`: both run on the CPU and need no lane. In it, as item 1 says: 37 dots of 16 px at r 280, numerals at cap 40, the hand in its true outline to r 240 and unbroken under the stone, the shift in the ten dots from 12 o'clock and the stone's edge, the limiter in the disc's toothed rim. Out of it: the arc of 13 dots, the pill, the G ring, the painted glint and the colour bands. The proof is one sheet of the four at 960x540 in grey: four different pictures, the shift the brightest, dots and numerals at 2.5:1 or more. Then take a Penpot seat once.

## Left, in order

### 1. Board v1r7, everything in one round
Lane: Penpot
Frames: rest, build-up, shift, limiter, gear "10", the compact layout in its 1200 x 540 box (the dial is 548 px tall, so it shrinks there and must pass the gate at that size), and the black housing in the wheel delete over a bright road. The speed has no pill, and the current car's logo is readable at 1:1.
- The scale is 37 dots of 16 px, 5° apart, on one circle at r 280, instead of section 0's 48 of 10 px at r 240, 228 and 216. The three layers part only under G. By the test for a row (shared rules, section 4, line 1) the arc of lights above the dial goes (Lead · Design, 2026-12-22, no. 204).
- The numerals are cap 40 instead of 28, so that they can reach 2.5:1 at 0.20 (Lead · Design, 2026-12-22, no. 205).
- The hand is flat and satin with bright bevels, its tip at r 240, with no ridge, lume core or tail, as on photos 14 and 15 (Lead · Design, 2026-12-22, no. 206).
- On the limiter the disc's rim shows its 360 teeth, still, lit as long as `limiter_held`. Only the one piece of at most 42 px flashes (shared rules, section 4, line 3), here the last dot. In the compact the rim is a smooth line, because there the teeth are too fine (Lead · Design, 2026-12-22, no. 207).
- The disc is drawn as its edge only, so that its face never dims the road (Lead · Design, 2026-12-22, no. 208).

Done when: the four rev frames differ at 960x540 in luminance only, `visual-review glance` gives the gear 7:1, the speed 4.5:1 and the scale 2.5:1, no second arc of dots is left, and a sheet beside ApertureNine shows no shared layout.
- Done: no

### 2. Kit study: stone and rim in one GPU run
Lane: a build slot, the 3070
One test draws with `OpticalGlass`: the gear and a flat stand-in for the hand's root under the stone; the rim as 360 teeth and, at the compact's size, as a smooth line (a ring light).
Done when: its pictures stand at 1:1 beside board v1r7, `14_worldtempus_2013_1.jpg` and a film still, the hand runs unbroken under the stone, the gear reads 1.15 times larger, no fringe is over 1 px and the glint is 70 to 80 px from the centre.
- Done: no

### 3. R0, asked once
Lane: a review
Merge `origin/main` into the new branch, open its draft PR, create `POSTS.md` in the dash's folder and post P1 first. One request holds the board, the study and RL1 to RL22.
Done when: Lead · Design answers R0 with a pass, and each answer stands in `AGENTS.md`.
- Done: no

### 4. Plates in one scene, through Asset check
Lane: the 3070, a review
The panorama in ComfyUI first. Then one Blender job in that studio at 2x or more: the whole hand in three light keys, and the dots, off and on. Turn the hand to 7:30, 10:30, 12 and 1:30 before it is sent: if a bevel goes dark that `15_cle_mysterious_hour_4.jpg` shows lit, send Lead · Design the photo.
Done when: `VERDICTS.md` says PASS for each, and Lead · Design passes the look at 1:1.
- Done: no

### 5. First build
Lane: a build slot, the 3070
The scale and the wake come first with their tests, then hand, dots, stone, rim, speed, logo, the compact layout and the housing.
Done when: `mod.rs` has no scaffold, the dash tests and `dash_gates` pass, orch-scrim agrees with the housing and the compact box, and the direction check is answered.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the hand is read in the blind read over a bright scene, the wake matches at 60, 120 and 144 Hz, the flash audit passes on a held limiter, the live bench is in budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line is answered, orch-liquid-glass has run the panel, each confirmed finding is fixed, and `MERGED SapphireMystery` is posted.
- Done: no

## While you wait

- Write the scale and its tests: the 1st, 28th and 37th dot stand on idle, shift and limiter at limiters of 4,500, 7,050, 9,500 and 18,000; a limiter of 0 hides the hand.
- Write the wake and its tests: 1 ÷ e after 400 ms to a relative 1e-6, the same trail at 60, 120 and 144 Hz, every crossed dot charged even when the hand crosses all ten above 12 in one frame, 0 below 1e-4.
- Write the hand's outline as one function from the shares in `SKILLS.md`, so that the SVG, the kit study and the recipe draw the same hand.
- Write the recipe `tools/asset-forge/src/recipes/sapphire_mystery.rs`: the whole hand as a mesh with its bevels, the dots, one rig with three light keys and one camera.
- Make the evidence sheet: the hands of the four photos at one scale beside v1r6 and v1r7, with their widths.
- Add to `RESEARCH.md` the widths, the tooth count and the section "Housing in the wheel delete", and correct section 0: `porsche_analog/scale.rs` has one rate. Answer RL1 to RL22 in draft.

## Open questions

None.
