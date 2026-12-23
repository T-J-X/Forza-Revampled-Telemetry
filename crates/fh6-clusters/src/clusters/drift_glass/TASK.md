# DriftGlass: task

## Now

- Stage: plates
- Board v8.5 passed R0 at Lead · Design on 2026-12-22 at 21:18 UTC, ten times yes, in all five layouts, and at Orchestrator · Motorsport at 21:30 UTC, except the hood's shade, which was drawn again at 22:01 as Lead · Design asked (`BOARD.md`; no new R0). Their points for the code are in item 4. The board draws in one round what the R0 of v8.3 (10:13 and 10:40 UTC) and of v8.4 (11:19) still asked: 70 boards in four layouts and two cars' own panels, still with stand-in art. Sizes, lights and measurements: `BOARD.md`.
- TJX's yes to the look: "All yes" (TJX, 2026-12-22, about 21:26 UTC, in the chat of Lead · TJX desk, which had asked for the yes to this look there at 21:19 with the picture `boards\v8\v8.5\P2_the_look.png`; the desk passed it on as the yes). It clears the look test of the 3D car first. Its first render goes beside TJX's film at its own size and to Lead · Design before anything is built on it; the code comes after that.
- `kerb.rs` measures from the tyre nearest to the kerb since `4befe8dd`, with 14 tests; GitHub's check is green on that head (20:19 UTC), the recipe included. `motion.rs`, `rev.rs` and `smoke.rs` hold the logic (`015bedf4`) and are not declared yet. Nothing draws from the four, and `rev.rs` still has v8.3's green and amber steps.
- The recipe for car, wheel, kerb, road, smoke and light is on the branch (PR 24). Look test 1 drew the car at 0 and at -38 degrees lamp by lamp; since then the recipe has a painted studio instead of lamps, which a trial can also render part by part. The recipe also makes the contact shadow (`car_contact.png`) and the kerb at speed (`kerb_fast.png`, tested: no red-white step is left along it), and its sprites have 1.25 px per car px, so no view enlarges one.
- What the branch draws is still v3, which TJX rejected on 2026-12-09. On `main`: the scaffold, its four goldens and an empty recipe.
- The Project Lead's hold of 2026-12-09 (board work only until TJX has seen the board) ended with that yes.
- Needs: the 3070, a review of the first render, then WSL goldens, then a panel seat. Everyday builds: `work-build.sh "Build DriftGlass dash" build -p asset-forge`; tests come from GitHub; only the live bench needs a release build here.

## Next action

Look test 2 is rendered (2026-12-23, 01:34 to 01:45 UTC): `D:\FH6\dashes\drift_glass\looks\test2\`, beside TJX's film in `beside_film_cockpit.png` and `beside_film_chase.png`. The painted studio came out of Blender as the preview had shown it: median .037, top 5 % .211, 6 % over .20. This chat's own answer to the film bar's first question is still no, for six reasons, all changed in the recipe since (`d5bda059`):
1. a thin light rim ran round every panel, because the rounded lips mirrored the whole studio, and stood in steps along glass and bonnet: panels, glass and lenses now end sharp;
2. cage, dash top and wiper lay behind the glass like tape: the cage has no shine of its own, the dash top no bump;
3. a flat patch stood on the windscreen at -38 degrees: both panels are longer and fade out along their length;
4. carbon looked olive and pale: darker flakes, a hair cooler light;
5. splitter and skirts had a light outline: they turn up less;
6. the brightness in `develop` was summed from the wrong values, so the soft knee did almost nothing: `luminance` takes linear light, with a test.

**Resting since 2026-12-23, 02:14 UTC: the week's allowance is used up (Lead · Efficiency). First step after the ring: put look test 3 in the card's line.** It was in line from 01:54 and was taken out for the rest. Program, trial file and `READY3` are ready (`asset-forge-test3.exe` is built from `d5bda059`), so this one command from Git Bash is enough:

```
L=C:/fh6-work/slot-8-drift/look; "$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane local --priority merge --thread "Build DriftGlass dash" --job "look test 3 beside the film: the 3D car, 3 yaws and the ring (one Blender, ~2 min)" --early $L/asset-forge-test3.exe --minutes 8 --wait-minutes 240 -- "C:/Program Files/Git/bin/bash.exe" $L/run_look3.sh
```

GitHub's check of `d5bda059` (run 51223659532) was still running at 02:13; the recipe's 30 tests and clippy were clean here. Then look for two answers of Lead · Design in the mailbox (new letters; anything else on the car). When test 3 is back (`look\out3`; it renders 0, 322 and 285 degrees and the ring): `judge2.sh` in the scratch folder mixes it, lays it on the road and makes both film sheets; answer the first question; sheet to Lead · Design. After their yes: ComfyUI's asphalt, kerb paint and smoke with the kerb (`--only pictures,kerb`), then the whole set on the night shelf.

**New letters, board v8.9** (2026-12-23, 02:12 UTC): `D:\FH6\dashes\drift_glass\boards\v8\v8.9\P2_letters_old_above_new.png`, at Lead · Design for the one yes that the Project Lead asked for. Sizes are in item 4.

## Left, in order

### 1. Board v8, one round with everything left in it
Lane: Penpot, a review
Drawn as v8.5 and measured on 2026-12-22:
- the gap from the tyre nearest to the kerb, 0.0 on the frame of the touch (Lead · Design, nos. 96 and 279); no tyre marks (no. 97);
- the kerb at 63 to 78 mph as one streak, with v8.3's sharp blocks on one frame beside it, for R0 to choose;
- a dark ring that parts the car from the road; the touch, an inside kerb, a change of side and a spin;
- the ring's last step over the smoke at the tail; limiter lit against dark: only the two pops change, 42 px at most;
- the logo at a luminance of 0.20 at most; the chase and hood views on one soft shade;
- the angle's colour never near the kerb's or the shift's: worked out for the 37 brands.
Done when: `D:\FH6\dashes\drift_glass\POSTS.md` has the P2 row, each contrast is measured on the board, and Orchestrator · Motorsport and Lead · Design have passed v8 (R0).
- Done: yes, 2026-12-22 (Lead · Design 21:18 UTC, Orchestrator · Motorsport 21:30 UTC; the hood's shade was drawn again after it, `BOARD.md`)

### 2. TJX looks at the board
Lane: TJX
One question, asked in this chat and on the desk's list (`D:\FH6\orchestrators\desk\FOR-TJX.md`): is this the look, so that the real 3D car and the code can start?
Done when: their words are in `HISTORY.md` and in AGENTS.md.
- Done: yes, 2026-12-22

### 3. A car that looks real
Lane: the 3070, a review
First a trial of the car at 0 and at -38 degrees beside reference 26 and `D:\FH6\shared\references\film-bar_2026-12-21\01-forged-carbon-G04083.png`. Then the whole set in one launch: 24 yaws, front wheel, brake lamps, the sharp and the blurred kerb. The recipe's jobs, in order: `lights`, `pictures`, then `car`, `brake`, `cabin`, `wheel`, `kerb`. One sheet with the answers to FG1 to FG12 serves both checks. The first question of each look is the film bar: the trial at the dash's own size beside TJX's film (`python -I D:/FH6/orchestrators/reviewers/film-bar/beside_film.py <4K still> <sheet.png>`), and one no means that the plate is rendered again. Lead · Design looks there for five things (`D:\FH6\dashes\drift_glass\boards\v8\v8.5\review_lead-design\FINDINGS.md`): light that travels along the lacquered body, a gleam on shoulders, roof and wing with dark between; real heights, with the wing's shadow on the tail and the front wheels steered against the slide; a tight dark shadow under the sills and the ring's light on them; smoke with volume, lit by ring and brake lamps, over asphalt with grain; figures, arc and gap line drawn and sharp.
Done when: Lead · Design or the Project Lead has said yes on that sheet, and Asset check (A1 to A12) and Lead · Design (stage 4) pass every sprite.
- Done: no

### 4. Code the new dash
Lane: the 3070
Keep `drift.rs` and `kerb.rs`, wire in `motion.rs`, `rev.rs` (one colour) and `smoke.rs`, and replace the v3 drawing in `mod.rs`. The compact layout's code waits until after the merge (item 6); its board stays as it passed. The shift's violet is the family's (`Palette::with_family_shift` with `modernDigital`), never the brand's. The angle's colour rule gets a test over the 37 brands of `assets/car_brands/car_brands.json`. One size and one pivot for car and gap. Take the v3 assets out of the module and the ledger.
From the R0 of v8.5 (Lead · Design and Orchestrator · Motorsport, 2026-12-22):
- lift the brand's colour along its own hue to the cyan's luminance, 0.64, and keep 30 degrees from the violet: 14 brands keep their own colour ([RESEARCH.md](RESEARCH.md) 17.6);
- chase: a soft shade round the figures, 3 px wider than the letter and blurred by 7, in place of the hard black outline; MPH stays at weight 900. The kit draws outlines as ring copies (`common/label.rs`) and has no soft one; `Painter`'s layers can blur, so black copies in one blurred layer are the first thing to try, at its measured GPU price;
- hood: no lens of shade across the whole dash. One round patch of road under the car (half-axes 375 × 207 px round (0, -20), exponent 2.2, soft over 140 px, 0.92), and each figure, the logo and the arc in their own soft shade: 12 px wider, blur 14, 0.93, only as much as the patch does not already give, fading out over the last 18 px before the envelope's edge. All shades lie under all figures. Boards `88_02` and `88_04`;
- the gap figure stops at least 40 px before the angle in every view, with a test at 2.0 m: unstopped it stands 11 px from the angle in the hood and under PEAK in the cockpit;
- `primary_text` (7:1 on black) is darker than the cyan, so the lift to luminance 0.64 is a step of its own;
- **letters** (the Project Lead, 2026-12-23 01:32, from `D:\FH6\orchestrators\reviewers\modern\dashes\drift_glass.md`; TJX: "Way better font", "Just fucking modern"), as drawn on board v8.9. Inter Tight: gear and angle 700, speed and gap 600 with `set_figures()` (comes with PR 277), units in lower case. Caps in cockpit, chase and hood: gear 150, 129, 97; angle 172, 140, 146; speed 76, 72, 64; gap 50, 47, 46; mph 28 at 600, then 34 and 34 at 700; m 36 at 700; "peak 41°" 30. The degree sign is a drawn ring, 0.22 of the figure's height wide, stroke 9 of 172. In the hood the angle's right edge moves 40 px outward, to 2600. This replaces weight 900 for MPH;
- **shade**: chase gets the hood's soft shade under speed, unit, logo, angle and gap, no hard outline except the gear's; its darkness is 0.97, and the gap figure gets the whole of it, whatever the road patch gives;
- **logo**: TJX's own in every picture, 0.60 at its brightest; in the game the logo follows the car. The style literal already ends with `..LogoStyle::new(..)`, for PR 281's new field;
- **the step to the shift** (RL12, Lead · Design, 2026-12-23): build-up at about 0.55, full light from the shift's first frame on, and at least 4,000 px change by 1.5:1 at the glance against the frame before. `check.py board --before` measures it;
- **motion**: no spring on the angle; car, arc, figure and gap read one value and turn round one point; front wheels steer in 0.10 s; the figure holds 2 degrees; the arc goes after 0.3 s under 4 degrees; body leans up to 3 px outward and 2 px forward on the brakes, wheels fixed; smoke stays where it was made and fades over 0.9 s;
- **the ground over a dimmed car display**: a row in `crates/fh6-clusters/src/binnacle.rs`; look first with `reviewers\dimmed\on_dimmed.py`;
- the limiter's ring 10 to 15 % brighter on the hood and in the compact layout, so that its weakest place reaches 3:1; the shift stays the brightest;
- the kerb's blocks stay sharp up to 3.9 m/s (9 mph), then change softly to one streak from 8.9 m/s (20 mph) on;
- hood: the gap figure gets the same soft shade as the angle and the speed; without it "0.4 m" falls to 4.3:1 over the light bonnet, 4.5 is needed (Lead · Design, 22:55 UTC, with the yes to the softer shade);
- the car's sides take the ring's light: `car_ring.png` as an Add layer over the car in the ring's colour, wiped from the nose to the tail as far as the ring is lit.
Done when: the dash's tests and `dash_gates` pass, one test finds the start of the gap's line at the tyre nearest to the kerb within 2 px at 0, 38 and 60 degrees, on an outside and on an inside kerb, another finds a gap of zero on the frame of a wheel's flag, and the first render lies beside v8 at 1:1.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Flash audit on a held limiter, in chase, and with a kerb passing at 74 mph; live bench; a low-rev car, a high-rev car and an EV.
Done when: only the flame strobes, the bench is inside the budget in every view, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Ask the coordinator to correct the catalog's view column. After the merge, as the last item: the code of the compact layout, with its own gate (Orchestrator · Scrim & dash fit, 2026-12-22).
Done when: every closing line is answered, each confirmed panel finding is fixed, and `MERGED DriftGlass` is posted.
- Done: no

## Carried into code

Orchestrator · Motorsport passed v7 (R0, 2026-12-15) with these five points and re-checks each by name:

1. The rev light in the chase view reaches at least 4.5:1 at the glance (R5).
2. Hood in daylight: a backing, and black keylines on figures of 40 px and up; render hood 04 over a light bonnet `#B9BDC2` (R2).
3. Prove the build-up and the steady shift in the hood sequence (RL4, RL11; R5).
4. The default chase anchor (1920, 1900) covers the game car's rear: the board stands at (3080, 1800) (R3). On v8.3: clamp the moved box with `layout.safe`, `layout.envelope` and `layout.scale`, because at x 3080 it leaves the safe zone from size 0.84 up. Where the game draws its own speedometer in chase is not checked yet; its HUD settings can switch it off (Settings, Gameplay & HUD).
5. The flash audit on the limiter strobe decides RL13 (R5).
6. With `no_shift_cue` the seven build-up steps stay dark too (RL17; R0 of v8.3).

## While you wait

- Put the two judged angle traces (references 28 and 29) into the tests of `drift.rs` as fixed points, and write what the figure, the over-rotation rule and the swing mark must do on them.
- Lay out the sheet for item 3: references 26 and 13, the film still, and places for our crops with FG1 to FG12 under them.
- `rev.rs` in one colour, the gap's new steps, and the layout as a pure type, each tested at 60, 120 and 144 Hz against [SKILLS.md](SKILLS.md), "Motion plan". Code, so it waits for item 2.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do the four rumble flags and the world position read right in the game, and which point of the car do velocity and position belong to? | a check against the real game | 2026-12-09 |
