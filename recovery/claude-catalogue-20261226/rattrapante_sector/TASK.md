# RattrapanteSector: task

## Now

- Stage: plates
- The chat "Build RattrapanteSector dash" (Orchestrator · Hypercar) has been at work again since 2026-12-22 06:02 UTC: plate v2 to the film's bar, and code v2 beside it.
- On the branch, not on `main` (which holds the scaffold): plate v1.4 as the runtime files, and since `baa8dff2` (2026-12-22 08:45 UTC) code v2 and the v2 recipe. The head `00f3bc7e` (10:23 UTC) works on the recipe: highlights, a satin rail with a polished lip, a satin lens frame between two polished lips, a picture of each wheel's teeth at speed. `baa8dff2` also changed the chat's own `SKILLS.md`, `RESEARCH.md` and `TASK.md`: when they meet these pages, keep this form and carry over what is newer there.
- Code v2 (`mod.rs`, `geom.rs`, `art.rs`, `motion.rs`) already has the rest on the limiter, the start-up sweep, a scale that turns to a new shift point, both wheels at 1 to 1 with a tooth blur, arms that turn on their screws, and a light for each part that turns. Of plate v2 the first parts are rendered (posts of 08:43 and 09:38 UTC): hands, batons, the thin-ply carbon plate and the counter. Every still face holds 0.20 or less; the hand's rose gold still turns yellow in one of five light positions, and its masters are rendered again two stops lower. Levers, wheels and lamps wait in the local lane.
- `catchup.rs` is still code v1's. The coach judges a shift by the point of the gear just taken, the held hand is an rpm that moves when the scale turns, and the upshift into a known top gear is never scored.
- Lead · Design passed board v3 (R0) with a satin black enamel flange, one steel wheel and one ruby. Plate v1.4 came back twice on 2026-12-16: Asset check on the rail's crest, Lead · Design on the rail and on the hand's gold edge. Plate v2 replaces it; v1.5 will not be filed.
- Plate v2 has carbon in place of the enamel, a gilt wheel, a movement bar, and a ruby on every other boss of the wheel. No request about them is open with Lead · Design.
- Code v1 runs: 18 dash tests pass; `dash_gates` passed 14 of 15, and the missing telemetry row was filled after, with no second run recorded. Its GPU cost is 0.67 to 0.71 ms in the cockpit view, over the 0.5 ms budget, and 0.41 to 0.53 ms in the hood. The goldens have not run.
- The worktree has 45 changed files under `assets/`. The shared ledgers among them must stay out of any commit.
- Needs: the 3070, then Penpot, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 and checked against `00f3bc7e` on 2026-12-22. The old ones are in `D:\FH6\dashes\rattrapante_sector\archive\pages_2026-12-21\`.

## Next action

Send Lead · Design one request with one picture sheet now, while plate v2's levers, wheels and lamps still wait for the card and before board v4 is drawn. It is the board check for what board v3 does not have, and it asks the five open questions below in one go: the carbon, the hands and the batons are rendered already, with no answer on any of them. The sheet shows those first parts and the v2 drawing (`D:\FH6\dashes\rattrapante_sector\boards\v4\proto\`) beside photos 03, 06 and 12, the wheel drawn both ways, and one early and one late shift. Proof: the file in `D:\FH6\orchestrators\reviewers\requests\` and an answer to each question. While it is open, do item 1.

## Left, in order

### 1. The shift, judged and held as a clamp does it
Lane: a build slot

No picture needed; it runs beside items 2 to 4. In `catchup.rs`: take the shift point and the cue of the gear that was left from the frame before the edge, as the rpm already is, and hold the split hand's angle, not its rpm. In `mod.rs`: the jaws are shut on the capture's own frame and open one frame before the hand leaves; the teeth are sharp from the frame they are held; 2.4 degrees stay free at 12 o'clock; `animating()` counts the light.
Done when: each has a test at 60, 120 and 144 Hz; a shift at 7,750 rpm out of a gear with a point of 7,800 into one with 7,600 reads 50 early and the held angle does not move; the shift into top gear is scored; and the dash's tests, `dash_gates` and clippy pass on the head.
- Done: no

### 2. The compact box and the housing, drawn
Lane: research, a review

Before the plate, so that one render run covers every view. The box keeps the split wheel and its clamp; the levers and the column wheel go (Lead · Design, 2026-12-22 07:40 UTC). `RESEARCH.md` on the branch has a draft of the housing since `2e540981` (09:42 UTC, section 11): a black opening 12 px outside the rail, with one 3 px chamfer. The draft plans no compact layout, because the full fan, scaled into the tightest car, keeps the gear at 77 px and the speed at 37. That is not what Lead · Design answered: settle it with them and with Orchestrator · Scrim & dash fit first.
Done when: both exist, the gear is at least 168 and the speed at least 84 units high in the box, and Orchestrator · Scrim & dash fit says yes.
- Done: no

### 3. The texture
Lane: the 3070, a review

One ComfyUI texture at 4096 px in the material that Lead · Design names: the ply map of the recipe's `ply.rs`, or the black enamel (prompt and seeds 4101 to 4103 in `boards\v3\PLATE-RECIPE-DRAFT.md`).
Done when: at 1:1 it reads as its material with no repeat and no stripes, Asset check says PASS, and the recipe and seed are in the dash's `ASSETS.md`.
- Done: no

### 4. Plate v2, to the film
Lane: the 3070, a review

Every view and the housing in one run, with the parts and checks of SKILLS.md. Correct the recipe first: the baton is a roof with no flat; the steel wheel, its ring and teeth, and the ruby follow the answers to the request; the arms are at least 26 px wide at the jaw, the right one has a tail to the column wheel, and each has its blade spring. Look at one draft at 1:1 beside the stills before the full run.
Done when: a sheet of the plate beside film stills 02, 04 and 07 and photo 03 at the same size shows no flatter part, no key passes a p95 of 0.20 or a peak of 0.35, and Asset check says PASS. The recipe now goes to 0.30 and 0.75, Lead · Design's terms of 2026-12-22 for a part that copies a photo: they hold only for parts whose photo is named in board v4's R0.
- Done: no

### 5. Board v4: one round for everything the driver sees
Lane: Penpot, a review

Board v3 shows "DRIVER", a test mark and km/h, and has no housing or compact box. Put plate v2 on the board at 1:1 and add a strip of the catch-up: capture, held, release, and one late shift.
Done when: board v4 shows the plate at 1:1 beside the references, the Porsche logo and the name TJX readable at 1:1 in every view, mph, the lens as glass, the housing and the compact box; and Lead · Design gives R0 and passes stage 4.
- Done: no

### 6. Code to the board
Lane: a build slot, the 3070

Code v2 with the v2 sprites, the compact view and the motion plan of SKILLS.md. The split hand needs two shadow throws, one on the gold hand and one on the dial.
Done when: every row of the motion plan is in the code with a test, the GPU cost is under 0.5 ms in both views, and the dash's tests, `dash_gates` and clippy pass on the head.
- Done: no

### 7. Verify
Lane: the 3070, WSL goldens

Done when: the render passes the visual review in both views, the flash audit passes on the held sequence (27 limiter frames) with nothing but the double baton flashing, the catch-up sequence is whole, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot

The shared `tools/asset-forge/src/img.rs` is as on `main` again (`8ba58e33`); keep it so.
Done when: every closing line is answered, orch-hypercar has run the six-lead panel, each confirmed finding is fixed or reported, and `MERGED RattrapanteSector` is posted.
- Done: no

## While you wait

- Correct the recipe's `parts.rs` for the points of item 4 that need no answer: the baton's ridge, the width of the arms, the right arm's tail, the blade springs. Test each for count, pitch and closed edges.
- Write the tests of item 1 in `catchup.rs` before the change; the numbers they need stand in its "Done when".
- Bring "Step 1 completed ahead" of the longer `RESEARCH.md` on `D:` into the repo's copy. Correct its lines on photos 11 and 12: the fine-toothed wheel is steel, the gilt one has slanted teeth, and the ruby sits in the bridge. Add the tooth counts of photos 03 and 12 from AGENTS.md.
- Measure on photo 06 how wide the gold border is against the lume of the hour hand, and put the number in `RESEARCH.md`: it settles the main hand's edge.
- Prepare the evidence sheets: stills 02, 04 and 07 and photos 03, 06 and 12, cropped to the size of our parts, so that only our crop has to be dropped in.
- Write the review states for a low-rev car, a high-rev car and an EV, and answer the rev-limiter lines that need no render (RL8 to RL10, RL15 to RL17).

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Are the flange and the main plate thin-ply carbon, as on [a real split-seconds watch](https://lacotedesmontres.com/en/The-Richard-Mille-RM-50-03-McLaren-F1-watch-The-world-s-lightest-split-seconds-tourbillon-chronograph-No_11489.htm), or the satin black enamel approved on 2026-12-16? | Lead · Design | not asked yet |
| May the one ruby sit still in the movement bar, as on photos 03 and 12, with steel pins on the wheel? Board v3 has it on the turning wheel | Lead · Design | not asked yet |
| About 64 px of wheel show above the v2 bar. Is that all steel ring in its true width (67 px or more), or a 26 px steel hoop with the gilt wheel inside it, as drawn for v2? Photos 03 and 12 have the broad ring, and AGENTS.md leaves gear trains to other dashes | Lead · Design | not asked yet |
| May the steel wheel have 180 teeth of 2 degrees, as on photo 03, in place of 400? On a pull of 4,000 rpm a second the finer teeth are only a blur | Lead · Design | not asked yet |
| The scale opens up tenfold at 12 o'clock: on the board's car 100 rpm is 11.7 px before it and 122 px after it, so a good late shift draws a green arc ten times as long as a good early one. Keep it, or mark the opened part with finer ticks and read the miss from the marks? | Lead · Design | not asked yet |
