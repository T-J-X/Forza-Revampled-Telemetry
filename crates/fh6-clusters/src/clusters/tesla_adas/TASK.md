# TeslaAdas: task

## Now

- Rework is at research and source testing, before the new board.
- On `main` since 2026-11-28 (PR 7 and PR 33) and running. The car-aware revs change came with `886350da` (2026-12-16, merged at `08a41d8d`). All eight goldens are lavapipe's.
- Design declined sign-off on 2026-12-01. The 48 findings from closed #103 remain under #290, including the car's clay-like paint.
- The car-aware revs passed Lead · Design's R0 on 2026-12-22. orch-sci-fi's change panel is still owed: one panel for the revs and for the limiter's look below.
- On 2026-12-22 PR 177 added the driver's limiter setting. PR 183 fixed two outer pills staying lit after a lift. PR 231 keeps 14 pills red and steady, with a white light in each of the two nearest the gear.
- `a4c78c4b` brought the test-only rev line to `main`. Its six tests passed alongside 20 existing TeslaAdas library tests. The live strip, assets and goldens are unchanged.
- Research, Penpot and camera approval precede the new plates. Asset check, build, motion, performance, goldens and the review panel still follow.
- The tile step of asset-forge is mended on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first, then ComfyUI tiles and panoramas may run again. Here that is the new night surround; a damaged tile from before is made again, also if it has passed.
- These pages were rewritten on 2026-12-21 from `main` at `886350da` and revised on 2026-12-22. The old ones are in `D:\FH6\dashes\tesla_adas\archive\pages_2026-12-21\`.

## Next action

Check **one 1440 × 560 cockpit frame** at cruise with a 102 px tail and the road in the same projection. Use the [R1 registration](RESEARCH.md#driving-camera-at-one-panel-width) as a guide. Mark the implied horizon at y 27, roof at y 363 and tail at y 427, measured from the panel top. Compare the projected roof with 77 px and measure both gaps to the lane paint. Record any scale compromise for Lead · Design. Keep the three-width, two-colour board and separate hood review below. Wait for R0 before rebaking plates.

The two verified 760 × 392 manual illustrations are [R1, driving](https://www.tesla.com/ownersmanual/images/GUID-8D04A490-CBDC-4A7C-9B4B-79013225F885-online-en-US.png) and [R2, parked](https://www.tesla.com/ownersmanual/images/GUID-89F79559-7E83-45C3-B1C6-789F2E170EE1-online-en-US.png). Their SHA-256 prefixes are `712e074b0411` and `bd65ad77f13b`. R3 remains missing. The proposed Model Y centre screen comparison, [the v14 photo](https://www.teslaoracle.com/wp-content/uploads/2025/10/Tesla-FSD-v14-Visualization-Blue-Indicator-1024x576.jpg) from [Tesla Oracle, 2025-10-11](https://www.teslaoracle.com/2025/10/11/tesla-improves-fsd-v14-driving-visualization-to-indicate-autopilot-in-use-video/), returned HTTP 403. A photo of the Model S/X driver display is also missing. Keep sources in `SOURCES.md` and separate the manual measurements from photographed brightness.

## Left, in order

Each of the 48 findings stands in one item, so each gate is asked once.

### 1. The real display's numbers in RESEARCH.md
Lane: research
Measured on R1 on 2026-12-22: the lane lines would meet at 4% of the panel's height, not at 20, and are gone at 33%; the speed is 15% high with a stem of 0.16 of that, as Noto Sans at 550; the green piece lies at 49 to 59% of the power line, not left of its middle; the lit D is #1B6FFF. Tesla's manual lets that line fill white to the right, green to the left for regeneration and grey for the brakes ([page](https://www.tesla.com/ownersmanual/models/en_us/GUID-3DFFB071-C0F6-474D-8A45-17BE1A006365.html)). The two road standards (links in AGENTS.md) and the [kei limits](https://wwwtb.mlit.go.jp/tohoku/at/number2.htm) settle part of F43; the 330 x 165 mm plate still has no source. Covers F17, F19, F40, F43 to F47.
The 2026-12-27 fit of 127 rows still gives 0.3434 px of opening per row. The original 54 × 52 reading included the leader to callout 8. The body alone measures 53 × 52, about 100 × 99 at one cockpit width. The current zero-yaw sprite projects to 235.5 × 214.6 px. The 102 px study leaves space beside the right paint. At 130 the gap is uncertain and at 160 the body overlaps it.
Done when: the three pictures are on disk with their sources, and every number in `RESEARCH.md` names the picture or page it came from.
- Done: no

### 2. Cockpit and hood board
Lane: Penpot, a review
Compare your car at 102, 130 and 160 px in pale and dark brand colours. Follow R1's brightness order for your car, traffic, path and paint. Give the hood its own wider, lower layout. Show the rev line, gate and dots in four states with all three limiter settings, including build-up at a low limiter. Keep live labels at 4.5:1, name the power line and use TJX's white pearl logo at 1:1 in every state, including the red-brand test. Keep the stop bar on the braking board. The 04 packet predicts 96.2 m, beyond the 80 m limit. For the separate F16 check, 30 mph at −0.58 g and 0.62 brake predicts 15.81 m. Covers F1, F2, F4, F6 to F12, F14 to F16, F28, F48.
- The posts carry white reflectors on the left at 120 cm and orange ones on the right at 90 cm, as the Japanese standard has them: the game is in Japan (Lead · Design, 2026-12-22, no. 227).
- The road is a flat lit ground with no grain (Lead · Design, 2026-12-22, no. 228).
- The gear carries a steady sign on the limiter, at 3:1 at the glance (RL20 as changed on 2026-12-22), and the end of the rev line may rest in a bounce as a needle may (RL13, the notes on needles) (Lead · Design, 2026-12-22 21:34, on the frames of PR 231).
- **The last build-up, the shift and the limiter stand on this board once more in the palette of a red brand,** the Porsche one, because the game gives `primary` the car's own colour (Lead · Design, 2026-12-22 22:55). The light under the car keeps the family's blue in the build-up on every car: today a red brand's car stands in red light before the limiter too (the blind reader and the change panel of PR 231, 2026-12-22).
- The new rev line reads as full on the limiter: today's row closes in the middle while its white lights sit at the right end, so with the flash dark it looks like a bar that is not full yet. The light under the car is not a flat pad, no van floats, and the captions grow (the blind reader and the change panel of PR 231, 2026-12-22).
- The lit D is blue as in R1, #1B6FFF, because this dash copies that display. The path keeps its own blue (Lead · Design, 2026-12-22, no. 229).

Done when Lead · Design passes cockpit and hood at R0 with rest, build-up, shift and limiter side by side.
- Done: no

### 3. One render run with the board's camera
Lane: the 3070, a review
Your car at its angles with glow and brake passes, the parked car and the traffic: 16-bit masters at twice the drawn size. No extra picture set, neither for the brief's brake dive (F37) nor for a light that swings with G (F22): the real display has neither, and each one multiplies the renders (Lead · Design, 2026-12-22, no. 226). The recipe can be ready before R0, but render after it, because the camera is in every picture. Covers F13, F20, F21, F27, F38, F39, F41.
Done when: one row in Asset check's inbox covers them all and each passes, and Lead · Design passes stage 4 beside R2, the v14 photo and a film still.
- Done: no

### 4. The board and the renders in code
Lane: a build slot, the 3070
The pills leave `mod.rs`, and F3, F5 and F30 to F32 go with them. The rev line reads the live car's shift point, limiter, top gear and limiter setting. The yaw no longer steps (F35), no light leaves the envelope plus 40 px (F23), and the see-through car on pull-away is gone (F33). The family spec says what the dash draws (F18), so it no longer asks for a light that follows G (F22). In F37 the brake dive stands as a no, with no. 226 as its reason. Covers also F24 to F26, F29, F34, F36, F37, F42. In a bounce: the power figure changes at 8.6 Hz in a deep bounce: hold it at its highest while `sig.limiter_held` (the blind reader and the change panel of PR 231, 2026-12-22).
Done when each of the 48 findings in #103 has evidence or a reason it remains open under #290.
- Done: no

### 5. Verify and closing review
Lane: a build slot, WSL goldens, the 3070, a review
The November panel measured 0.434 ms in the hood drift. A smaller car gives some of that back; a lit road takes some.
Done when: every layout is in budget active, parked and dimmed; the goldens match twice; a cold reviewer names Tesla with the logo covered; every line of the closing checklist is answered.
- Done: no

### 6. Panel and merge
Lane: a panel seat, a build slot, WSL goldens
Done when: the six seats and the checker have run on that head, no confirmed finding is left open, and `MERGED TeslaAdas` is posted.
- Done: no

### 7. The race and road fields in the real game
Lane: TJX
The signs of the driving line and the braking cue, the lap fields in free roam, the kerb and puddle flags. They have been on `main` since 2026-11-28, so they do not hold the merge.
Done when: each constant is confirmed or changed from a capture, and named in `HANDOVER.md`.
- Done: no

### 8. Compact layout after the rework merges

Give compact its own board and R0 over the GT-R per [the shared layout rule](../AGENTS.md). Use 1200 × 540 with gear at least 168, speed 84 and other figures 42. Done when R0 passes and the gear reads at 7:1 and live figures at 4.5:1 at the size in the car.
- Done: no

## While you wait

Nothing here needs a lane. Tests written now run in item 4's build slot.

- The camera test, the first part of the board: an SVG of the lanes, the posts and your car's box, seen from 3.2, 6, 8 and 10 m at the three car sizes, drawn with `visual-review render-svg`.
- The numbers-only `revline.rs` study covers F30–F32 and F42 at 60 Hz under `#[cfg(test)]`. See [HISTORY.md](HISTORY.md). After R0 check the drawn line through the upshift, first frame, race entry, resume and car or profile changes at 60, 120 and 144 Hz. Measure the last dots with their glow inside the 42 px limit.
- The recipe by the Blender plan: paint, glass, lamps, spokes, strips, a 16-bit beauty pass, and `CAM_H`, `CAM_D` and the lens shift as three numbers to fill in after R0.
- Movers with tests at 60, 120 and 144 Hz: the two weights of the yaw (F35), the brake lamp's decay, the blur of the slow-down dashes.
- The FG1 sheet for the car: R2, the v14 photo, today's parked render and film still 06 at one scale.
- One row to the coordinator for `preview-export` states with the stop bar, a race, a kerb and a wet road (F16).

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May the rework's closing panel also cover the revs change and the limiter's new look, as RetroCyber's does? | Project Lead | 2026-12-22 |
