# LiquidMorph: task

## Now

- Stage: board
- `main` holds the scaffold and its goldens only. There is no dash branch, no pull request and no chat; the start brief has been in the queue since 2026-12-16 07:50 UTC.
- Research is done. Board round 6 was reviewed on 2026-12-09: no. The type passed at the glance (gear 14.0:1, speed 8.6:1 or better, power 6.6:1 or better); the glass did not.
- On `origin/claude/orch-abstract-685073` (`c356a507`), not on `main`: the asset recipe (`bf3ce16a`, `7dcb335e`; never run), the longer `RESEARCH.md` and the board ids.
- Needs: the 3070 for one look test, then Penpot, then the 3070 for the masters, then a build slot, WSL goldens and a panel seat.
- Mail: Lead · Design has ruled on the ten drops (2026-12-22, 07:40 UTC; mailbox row of 09:33; AGENTS.md, The rev limiter). The row of 09:02 the same day (Orchestrator · Abstract) is for the code: only the strobing piece reads `on_limiter`, the rest reads `limiter_held`; build `preview-export` on its own and put its hash and build time in every render log.
- These pages were rewritten on 2026-12-21 from `origin/main` and sharpened on 2026-12-22. The old ones are in `D:\FH6\dashes\liquid_morph\archive\pages_2026-12-21\`.

## Next action

Write the look test of the glass; writing it needs no lane. Copy `lens5.py` from `D:\FH6\dashes\vision_petals\archive\scratch-from-c\v31\lens\` to `D:\FH6\dashes\liquid_morph\renders\<date>_look-lens\` and give it this dash's shapes, by the three rules of the Blender plan in SKILLS.md: three beads on the lit rail, the neck, the gear dome over its numeral, the speed drop once apart and once joined. Then queue all variants of item 1 as one job on the 3070. The proof is a 1:1 crop with the ribbon at least 1.5 times as high in a bead as beside it, the numeral enlarged by the amount set, and one skin round the joined pair.

## Left, in order

### 1. The look of the glass, in one job
Lane: the 3070
Round 6 showed that a flat canvas cannot show glass, so the board needs a true picture of it. One job renders all that round 7 has to decide: the gear dome at 1.10 with the numeral at 180 px, and at 1.15 with 160 px; the drops apart, and joined at a blend length of 57 px; the thread over a light of 8 px; the cut with its two round ends, in the thread and in the bare rail. A look test needs no build.
What reads flat on round 6 and must be gone: the drops are thin cyan rings round black; the bars cross the rim straight; the bridge is a grey blur with a kink at its top; the violet bar at the redline is one flat colour.
Hold each crop beside `06-white-ceramic-G05692.png` in `D:\FH6\shared\references\film-bar_2026-12-21\`: a thin rim you can trace to a strip, and one soft window reflection that ends on the glass.
Done when: the crops are posted with the values measured on them, and at the same size no drop reads as a drawn circle.
- Done: no

### 2. Board round 7, with every question on it
Lane: Penpot, a review
Redraw it on Penpot with the pictures of item 1 on it, so that R0 is asked once. On it stand:
- rest, build-up, shift and limiter as four different pictures, with no light in the ten drops. The limiter has none yet: a cut above the gear drop, between the two middle drops, with round ends, a white-hot spark and 42 px at most. Draw it twice: in the thread, and in the beaded rail for the top gear, where `no_shift_cue` leaves no thread to cut;
- each open question below, drawn as proposed: the ribbon behind the drops, the dome over the gear, the stop under hard braking;
- the lines RL1 to RL22 of the rev-limiter spec, answered: the review of round 6 has none of them. The steady cue on the gear is new too: the violet light at the drop's foot replaces the painted ring;
- every point of round 6: the "0" never lit at rest; HP and PEAK inside 720 px of the centre (they are cut off at the left edge); labels at 48 px, at most 0.20 and at least 2.5:1; a real enlargement over the gear;
- the PORSCHE wordmark, which stays, readable at 1:1, and gear 10 at the size that fits the dome;
- the compact 1200 x 540 layout on its own frame.
Done when: R0 is yes from Orchestrator · Abstract and Lead · Design, the open questions have their answers, and the four states are told apart at 960 x 540 and without colour.
- Done: no

### 3. Masters, in one Asset check
Lane: the 3070, a review
Make the dash's worktree from `origin/main` (slug `dash-liquid-morph`). Its first commit corrects `spec.md`, whose signature moment still lights the drops stage by stage. Bring over the recipe `tools/asset-forge/src/recipes/liquid_morph.rs` and the caustic function (SKILLS.md, Blender plan), rewrite the recipe's notes and add the lens render with the values that item 2 settled. GitHub runs clippy and builds `asset-forge` for the branch. One run then makes the studio from plate version 1, with its white panels taken down, the lens render with its beads, and the caustic maps. One request holds them all, each with its recipe and seed in `ASSETS.md`.
Done when: Asset check passes each, and Lead · Design says yes to the look.
- Done: no

### 4. Maths and its tests
Lane: a build slot
The touch at 46.89 px for two drops with a 65 px gap, and at 46.77 px for the three of this layout; the waist within 5% of 30 x √(k - 46.77) up to a blend length of 75 px; joining and parting decided on the blend length, for power and for braking; the thread's radius 9.32 and the pitch of its drops; the strip under 42 px in every state; the ten drops whole and without a light of their own up to the shift, and one thread on the crossing frame; a limiter bounce of 3, 5 and 8% at 8 Hz; no value above from an unverified packet field.
Done when: the tests pass, and the code has one blend length for each group.
- Done: no

### 5. First build and direction check
Lane: the 3070, a review
The scaffold gives way to the board. The kit's glass is compared with the lens render at 1:1.
Done when: the four states, the joining and the lean are rendered, reviewed and posted.
- Done: no

### 6. Verify
Lane: the 3070, WSL goldens
Done when: `dash_gates` passes with the matrix row current, the flash audit passes on a held limiter and on G that hovers at the touch point, the live bench is inside the budget active and parked, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat
The handover lists the departures from the brief: the ribbon as tach, the round lopsided cascade, no channel.
Done when: every closing line is answered, the panel's confirmed findings are fixed or reported, and `MERGED LiquidMorph` is posted.
- Done: no

## While you wait

- Write the movers and tests of item 4, in a file with no `Painter`: they need `RESEARCH.md` section 4 and the motion plan, not the board.
- Take six stills of the benchmark, from apart to joined, at 19:51 to 21:31 of [WWDC25 session 323](https://developer.apple.com/videos/play/wwdc2025/323/). The references folder holds four press pictures and none of the morph.
- Lay out the evidence sheet for R0: figures 7 to 9 of `ref_08_09` (threads that break into beads), `ref_10a` and the board's rail, all cut to one thread width.
- Measure the ink of "N", "8" and "10" in Saira Condensed 700, and find the size at which each stays inside 82 px of the drop's centre at 1.10 and inside 74 px at 1.15.
- Write the request for a blob with two blend lengths, with the numbers in SKILLS.md (Gaps) and round 6's kinked neck as evidence.
- Work out the compact 1200 x 540 layout in numbers, before you take a Penpot seat.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The ribbon runs behind the ten drops, so each shows it enlarged as the revs climb past. Does that count as lighting one by one, which the ruling of 2026-12-22 forbids? Proposed: no, the drop has no light of its own and nothing steps. | Lead · Design, on round 7 | 2026-12-22 |
| A flat-topped gear drop cannot enlarge its numeral. A dome of 1.10 times with the numeral at 180 px, or 1.15 with it at 160 px? | Lead · Design, on round 7 | 2026-12-22 |
| May braking stop at a blend length of 75 px (1 g)? The settled rule has no stop, and at 1.5 g the waist is as wide as the speed drop. | Lead · Design, on round 7 | 2026-12-22 |
| Can the kit's blob take a second blend length, so that the neck joins the rail and the gear drop in one skin? | Coordinator | 2026-12-22 |
| May the four duplicate photos in `D:\FH6\dashes\liquid_morph\references\` be deleted? They are also in `research\references\`. | TJX, through Lead · TJX desk | 2026-12-16 |
