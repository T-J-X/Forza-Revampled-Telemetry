# DriftGlass: task

## Now

**2026-12-28 · Plates awaiting film review.** Motorsport owns the DriftGlass source review on `codex/qualify-drift-glass-383fa6c9`, based on signed `origin/main` at `383fa6c9fb4a5f0dbc61f86f698a9436c2090438`. [#290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290) carries all 38 findings from [#104](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/104). No final visual sign-off.

Keep the scaffold and empty registered recipe. [PR #24's source map](DEVELOPMENT.md) identifies the dormant files. The v3 drawing was rejected. The [later archive decisions](HISTORY.md) supersede the morning status in AGENTS.md and below. **v8.5 passed R0 and TJX approved the look.** The December 9 board hold ended. Follow [cloud qualification](../../../../../program/orchestrators/README.md#cloud-dashboard-qualification).

## Next action

1. Reuse the three existing car studies. Compare 0° and −38° at instrument size against reference 26 and `01-forged-carbon-G04083.png`. Check direction at −75° with figures masked. Require Lead · Design or Project Lead acceptance of the assembled film comparison before committing to 24 yaws. Inspect travelling highlights, steered wheels and wing shadow, sill contact and reflected light, lit smoke over asphalt, and sharp figures and gap.
2. Check `boards/v8/v8.9/P2_letters_old_above_new.png` and Lead · Design's lettering verdict. Recheck daylight units (reported 2.0–2.5:1) and use the [white TJX pearl](../../../../../assets/logos/own/tjx_dial.png). Obtain `boards/v8/v8.5/v8_86_shift_and_limiter_1to1.png`, native 03b/c/d pairs and `v8_86_ck_03a7.png` for the tail under smoke. Apply the [registration and timing checks](SKILLS.md#qualification-checks).
3. Require FG1–12, A1–12 and Lead · Design stage 4 on every sprite before promotion. The two `hero_drift_glass_{brake,cabin}/emission.png` masters and complete road set remain unverified.
4. After those gates, reconcile shared APIs and test cockpit, chase and hood. Keep first-contact timing, real packet validation, flash and performance checks, two matching WSL goldens and the six-lead panel open. Retain the compact board for its own implementation gate after the full merge.

## December 22 board record

The following work orders predate the [later posts](../../../../../recovery/claude-catalogue-20261226/drift_glass/POSTS.md). Keep the [v8.3 and v8.4 rulings](../../../../../recovery/claude-catalogue-20261226/drift_glass/boards/v8_3_review_orch-reviewers/FINDINGS.md) as refined by v8.5. Use the gates above for current work.

- Stage: board
- Board v8.3 was posted on 2026-12-22 at 09:31 UTC, with stand-in art: eight cockpit frames, six chase frames beside the game car, and eight on the hood, one of them over a light bonnet. The gap in metres now stands in every view, and the ring fills from the nose to the exhaust.
- `10fc2ef4` (10:02 UTC) brings v8.3's board text with its measurements, a motion plan and the chat's own task list to the branch: whoever merges second joins them with these pages by hand.
- Pushed (PR 24, `e9f93235`, 09:19 UTC): the recipe for car, wheel, kerb, road, smoke and light, and `kerb.rs`, the learned kerb, with ten tests. GitHub's check is green on that head (09:35 UTC). No render of the recipe is posted. The old ticket in the PC's build lane can go (Lead · Efficiency, 09:55 UTC).
- What the branch draws is still v3, which TJX rejected on 2026-12-09. On `main`: the scaffold, its four goldens and an empty recipe.
- Orchestrator · Motorsport passed v7 (R0) on 2026-12-15 with five points for the code. The R0 of v8.3 was asked of Lead · Design at 09:56 UTC on 2026-12-22, with nine questions (`D:\FH6\orchestrators\reviewers\requests\20261222-0956_DriftGlass_board_v8.3_R0.md`). It passed at 10:13, and the ring of v8.4 at 11:19; both rows stand in `D:\FH6\orchestrators\mail\DriftGlass.md`.
- The Project Lead held this chat to board work on 2026-12-09 until TJX has seen the board: no dash code, no cargo, no 3070. TJX's answer is not recorded, and no lifting of the hold is on file.
- Needs: a review and Penpot, then TJX, then the 3070, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 and brought to v8 on 2026-12-22. The old ones are in `D:\FH6\dashes\drift_glass\archive\pages_2026-12-21\`.

### Next action recorded December 22

Draw the next pass of board v8 in Penpot, with everything of item 1 in one round. Start with the frame at 38 degrees beside a kerb: the gap's line now starts at the outer rear tyre, and the car leaves no tyre marks. It is board work, so the hold of 2026-12-09 allows it. Proof: that frame at 1:1, with the line at the tyre and the figure measured from there.

## December 22 work list

### 1. Board v8, next pass: one round with everything left in it
Lane: Penpot, a review
v8.3 has the sculpted car, the rev ring in its four pictures, the gap in metres in every view, the chase place, the hood over a light bonnet, a compact layout and a logo that reads. What Lead · Design's answer and this list still ask goes into one more pass:
- the gap to a kerb, measured from the tyre nearest to it and not from the end of the wing: the outer rear tyre on an outside kerb, the front one on an inside kerb. The line starts at that tyre, and the figure reads 0.0 on the very frame on which it touches (Lead · Design, 2026-12-22, nos. 96 and 279);
- no tyre marks: they do not come back. The ring under the car carries the revs, and the smoke and the drift path tell the slide (Lead · Design, 2026-12-22, no. 97);
- the kerb at 63 to 78 mph as one smooth streak ([AGENTS.md](AGENTS.md)), beside the sharp blocks of v8.3, so that R0 can choose;
- a contact shadow that parts the car from the road: bonnet against road is 1.11:1 on v8.3's cruise frame;
- the frames still missing: a touched kerb with its red on the road and not on the paint, an inside kerb, a change of side, a spin;
- the ring's last stage: it lights at the tail, where the smoke lies over it, so show that it reads there;
- the difference of the limiter's lit and dark frame: only the two pops change, each at most 42 px along its own axis with its glow (46 local px in the compact layout; v8.4 has 46 and 50), and it shows against the smoke at 960x540;
- the logo at a luminance of 0.20 at most: its bright pixels measure 0.36 in the cockpit and 0.82 on the hood.
Done when: `D:\FH6\dashes\drift_glass\POSTS.md` has the P2 row, each contrast is measured on the board, and Orchestrator · Motorsport and Lead · Design have passed v8 (R0).
- Done: no

### 2. TJX looks at the board
Lane: TJX
Send the v8 views through Lead · TJX desk with one question: does this drifting car go into code?
Done when: their words are in `HISTORY.md` and in AGENTS.md.
- Done: no

### 3. A car that looks real
Lane: the 3070, a review
First a trial of the car at 0 and at -38 degrees beside reference 26 and `D:\FH6\shared\references\film-bar_2026-12-21\01-forged-carbon-G04083.png`. Then the whole set in one launch: 24 yaws, front wheel, brake lamps, the sharp and the blurred kerb. One sheet with the answers to FG1 to FG12 serves both checks.
Done when: Asset check (A1 to A12) and Lead · Design (stage 4) pass every sprite.
- Done: no

### 4. Code the new dash
Lane: the 3070
Keep `drift.rs` and `kerb.rs`, replace the v3 drawing in `mod.rs`, and draw the compact layout too. One size and one pivot for car and gap. Take the v3 assets out of the module and the ledger.
Done when: the dash's tests and `dash_gates` pass, one test finds the start of the gap's line at the tyre nearest to the kerb within 2 px at 0, 38 and 60 degrees, on an outside and on an inside kerb, another finds a gap of zero on the frame of a wheel's flag, and the first render lies beside v8 at 1:1.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Flash audit on a held limiter, in chase, and with a kerb passing at 74 mph; live bench; a low-rev car, a high-rev car and an EV.
Done when: only the flame strobes, the bench is inside the budget in every view, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Ask the coordinator to correct the catalog's view column.
Done when: every closing line is answered, each confirmed panel finding is fixed, and `MERGED DriftGlass` is posted.
- Done: no

## December 22 parallel tasks

- Bring the branch's motion plan (`10fc2ef4`) in line with [AGENTS.md](AGENTS.md): it holds the angle figure by 1 degree, where the judged runs need 2, and it starts the gap at the rear corner.
- Give car and gap one pivot, the roof, and write the test for 0, 38 and 60 degrees.
- Let `kerb.rs` measure from the tyre nearest to the kerb (item 1), and correct its comment: 1.02 x 2.3 m are the ends of the wing, not the body's corners. Correct section 16.1 of RESEARCH.md too: it names the rear bumper for every zone, and rule 3.1 takes the body only where something solid borders one.
- Put the two judged angle traces (references 28 and 29) into the tests of `drift.rs` as fixed points, and write what the figure, the over-rotation rule and the swing mark must do on them.
- Write the blurred kerb into the recipe beside the blurred road, with a test that no red-white step is left along it.
- Lay out the sheet for item 3: references 26 and 13, the film still, and places for our crops with FG1 to FG12 under them.

## Questions recorded December 22

| Question | Who answers | Since |
|---|---|---|
| Does the drifting car of the newest board go into code? | TJX | 2026-12-15 |
| Is the hold of 2026-12-09 (no dash code, no cargo, no 3070) still on? A build of this chat waits in the queue | Project Lead | 2026-12-22 |
| Do the four rumble flags and the world position read right in the game, and which point of the car do velocity and position belong to? | a check against the real game | 2026-12-09 |
