# LiquidGlass: task

## Now

- Stage: merged, rework
- On `main` since 2026-11-27 (`a40b0192`, merged with `af87bf4`). The car-aware revs (`cc80264a`) landed with `08a41d8d` on 2026-12-16: the shift is steady and only the limiter strobes.
- That change stays on `main` while it is reviewed (Project Lead, 2026-12-22 06:00). The coordinator draws its before and after board for Lead · Design's R0, and a change panel of its own follows. This chat has nothing to build for it.
- Two shared changes to this dash's limiter are on their way and not on `main` (2026-12-22 10:19 UTC): the driver's limiter style, Strobe, Breath or Steady (PR 177, `claude/limiter-style`), and shift lamps that go out after a lift, with a 0.5 s limiter hold (PR 183).
- Approved by Lead · Design on 2026-12-22: the 16 cabochons go and the ribbon carries the revs. The brief in `CATALOG.md` still asks for them; the coordinator edits it and the family page.
- The design sign-off board said no on 2026-12-01 with 45 confirmed findings (issue 97, open). The rev-limiter spec of 2026-12-09 says no on R1, R2, R3, R6 and R10.
- Three findings have a measured cause since 2026-12-22 ([AGENTS.md](AGENTS.md), "Who you are"): the grey in the empty rod is our own hairline (F30), the even line on the capsules comes from their straight sides (F35), and the lemon is a blend of 56 px (F27).
- Fixed since: the 120 rpm release at the shift point (F37). The ghost figures in the rod were the factory dials behind it, not this dash (orch-liquid-glass, 2026-12-16 13:55).
- GPU 0.394 ms p50 and 0.461 ms p99 over the sequence, and 0.505 ms in cockpit drift braking (2026-12-01).
- No rework branch, pull request or new board exists. The dash's chat was last active on 2026-11-28.
- Needs: no lane for the next action. Then Penpot, the 3070, a build slot, WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 from `cc80264a` on `main`, and by the specialist on 2026-12-22. The old ones are in `D:\FH6\dashes\liquid_glass\archive\pages_2026-12-21\`.

## Next action

Draw the one-rod rev limiter offline, as one SVG over `D:\FH6\dashes\liquid_glass\renders\LiquidGlass\03_redline_strobe.png`, with `visual-review.exe render-svg` (CPU, no seat; `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md`, "Drawing route"): rest, build-up, shift and limiter, with no cabochons and no hairline. The rod is 34 px thick and its light is seen 23 px wide, with clear glass on both sides; the front edge of each bead is the reading; the neck stays dark until the limiter. The proof is a squint sheet at 960 x 540, in grey, where the shift is the brightest state and differs from the limiter. The reviewed draft then goes to Penpot page `07 · LiquidGlass` in one sitting.

## Left, in order

### 1. One board round for everything the driver sees
Lane: Penpot, a review
One R0 request with both views, in four states each and in top gear.
- The rod: its lower edge stays where it is, so the gaps to the gear lens stay 29 px in the cockpit and 14 px on the hood; it grows into the room of the cabochon row. Two beads run in from both ends, and their front edges meet at the crown at `shift_rpm`. On the limiter only the neck is white-hot, at most 42 px.
- The drops: bowed sides, every numeral at the size it is seen, and at 0.75 g necks that leave the gear lens round.
- The readings: rpm without the grey 0 (F2). The labels measure 2.1 to 2.3:1 and need 2.5:1. The rpm figure and the logo hang loose under the drops: give each a drop or a clear anchor. A name for the G lens. Gear 10 at cap 122 and 107. The Porsche logo or the name TJX at 1:1.
- The compact box, 1200 x 540, over the GT-R at 1:1: gear cap at least 168, speed at least 84, anything read at least 42, the gear at 7:1 and the speed at 4.5:1, all light inside. Of the five cars measured only the GT-R and the 992 need it (orch-scrim, 2026-12-22 07:41), so a no on this part does not hold the rest.
Done when: the board passes Lead · Design's R0 on RL1 to RL22 with each contrast written beside it, and the coordinator has the brief change for `CATALOG.md`.
- Done: no

### 2. One studio render
Lane: the 3070, a review
Every change to the light in one job, as the Blender plan says, with the `asset-forge.exe` that GitHub builds from the pushed recipe: strips that fade out, the key's core at most 6 and the ring at most 5, the far strip as the key's second image, the plate faded out to 56 degrees, a soft shoulder on the liquid light (F31), and the true drops. Warn the orchestrators of OSD and VisionSpatialGlass first, because both use `studio_env.png`.
Done when: `studio_env.png` and `liquid_light.png` pass Asset check in one request, and our gear dome in the new light stands beside the true dome and film still `06-white-ceramic-G05692.png` at the same size with Lead · Design's yes.
- Done: no

### 3. Code in one pass
Lane: a build slot
Start from a `main` that holds PR 177, because it changes the same functions of `mod.rs`. The build slot is for short checks while you write; GitHub runs the tests at each push. The board in both views: no hairline, the new rod and its light, the front edges as the reading and never past the data, the beads apart until the shift point, one neck piece for each joint, bowed drops, gear 10 at its own cap, the numeral still on an upshift (F36), dim marks by light and not alpha (F28), black behind the open parts on the hood (F10), the limiter style on the neck alone. The compact layout may land after the merge.
Done when: each is in `mod.rs` with a test, and one test runs over limiters of 6,000 to 20,000 rpm (F41).
- Done: no

### 4. One run to measure and prove
Lane: the 3070, WSL goldens
Budget, renders and goldens from one build, so that no picture is older than the code.
Done when: every state of both views and the sequence p99 are under 0.5 ms with the housing panel drawn, active, parked and dimmed; the render at 0.75 g shows a round gear lens, thin necks and one rim; the blind read passes; the flash audit passes on the held shift and the held limiter; no cue shows in top gear (RL17); the hood reads over a white bonnet; and the new goldens match twice on WSL lavapipe.
- Done: no

### 5. Records and shared leftovers
Lane: none
RESEARCH.md takes the housing section, notes against the seven siblings, the reference photos, and a source for the rev form. Ask the coordinator to retire the `3_LiquidGlass` token block and `assets/liquid_glass_caustic_lens.png` (F44).
Done when: the sections are in and the coordinator has answered.
- Done: no

### 6. Closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every finding of issue 97 is answered there, the six-lead panel has run, `liquid_glass` is off `BEFORE_THE_PANEL` in `crates/fh6-clusters/tests/review_panel_gate.rs`, and `MERGED LiquidGlass` is posted.
- Done: no

## While you wait

- Write the lens maths of the board as tests, from `contact_image_radius` and `blob_distance`: the light seen 23 px wide in a 34 px rod, the beads apart below the shift point, the gear lens round within 2 px beyond 20 degrees from a neck. GitHub runs them at the next push.
- Write the recipe change of item 2 in `tools/asset-forge/src/recipes/liquid_glass.rs`: the fade in `panel_image`, the plate's own fade in the `STUDIO` script, the caps in `PANELS` and `RING_KEY`, the shoulder in `encode_light`.
- Find and measure three real photos, with links: a dome magnifier over print, a lens-front thermometer tube close up, clear drops on black glass under a strip light. Note what each enlarges, how wide its edge line is, and where its second glint lies.
- Make the evidence sheet of item 2: the glass ball of film still 06, stretched 50 times, beside 1:1 crops of today's gear dome and speed drop, with room for the new render.
- Sort F1 to F45 for issue 97 into fixed, settled by the board, by the studio or by the code, and kept with its reason.
- Write the RESEARCH.md sections of item 5.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Is the housing section (draft of 2026-12-22 05:51 UTC) right as written? | orch-liquid-glass | 2026-12-22 |
| May the rod grow from 22 to 34 px? On today's rod a light with 4 px of clear glass on each side is seen 14 px wide, 3.5 px at glance size, and RL12 wants more than about 5. On a 34 px rod it is 23 px, 5.8 at glance size. | Lead · Design, at the R0 of item 1 | 2026-12-22 |
| Do the drops stand on air, with a second glint at 76% of the first on the far side, or lie bonded to the panel, with one? The kit draws one. The far strip can stand in for the second without a kit change. | Lead · Design, at the look of item 2 | 2026-12-22 |
