# TeslaAdas: task

## Now

- Stage: merged, rework
- On `main` since 2026-11-28 (PR 7 and PR 33) and running. The car-aware revs change came with `886350da` (2026-12-16, merged at `08a41d8d`). All eight goldens are lavapipe's.
- Not accepted: the design sign-off board answered no on 2026-12-01 with 48 confirmed findings (issue 103, open). The audit of the same day called the car an untextured white box.
- The car-aware revs passed Lead · Design's R0 on 2026-12-22. orch-sci-fi's change panel is still owed: one panel for the revs and for the limiter's look below.
- Shared changes of 2026-12-22: PR 177 gives the strip the driver's limiter setting, PR 183 mends the shared strip, whose outer two pills could stay lit after a lift, and `claude/limiter-look-strip` (PR 231) gives the limiter its own look: 14 pills red and steady, a white light in the two nearest the gear. Cut the rework branch from a `main` that holds all three.
- No rework branch and no chat of its own yet. It gets one when the rework starts.
- Needs: research, then Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- The tile step of asset-forge is mended on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first, then ComfyUI tiles and panoramas may run again. Here that is the new night surround; a damaged tile from before is made again, also if it has passed.
- These pages were rewritten on 2026-12-21 from `main` at `886350da` and revised on 2026-12-22. The old ones are in `D:\FH6\dashes\tesla_adas\archive\pages_2026-12-21\`.

## Next action

Save three pictures in a new `references` folder of the dash on D:, with `SOURCES.md`: [R1, driving](https://www.tesla.com/ownersmanual/images/GUID-8D04A490-CBDC-4A7C-9B4B-79013225F885-online-en-US.png), [R2, parked](https://www.tesla.com/ownersmanual/images/GUID-89F79559-7E83-45C3-B1C6-789F2E170EE1-online-en-US.png) and, for the dead R3, [the v14 photo](https://www.teslaoracle.com/wp-content/uploads/2025/10/Tesla-FSD-v14-Visualization-Blue-Indicator-1024x576.jpg) from [Tesla Oracle, 2025-10-11](https://www.teslaoracle.com/2025/10/11/tesla-improves-fsd-v14-driving-visualization-to-indicate-autopilot-in-use-video/), a Model Y's centre screen. All three open in the built-in browser. Then put R1 beside `02_mid_cruise_crop.png` at one panel width with `visual-review sheet`. The sheet proves it: our car is twice too large and our lane paint six times too bright.

## Left, in order

Each of the 48 findings stands in one item, so each gate is asked once.

### 1. The real display's numbers in RESEARCH.md
Lane: research
Measured on R1 on 2026-12-22: the lane lines would meet at 4% of the panel's height, not at 20, and are gone at 33%; the speed is 15% high with a stem of 0.16 of that, as Noto Sans at 550; the green piece lies at 49 to 59% of the power line, not left of its middle; the lit D is #1B6FFF. Tesla's manual lets that line fill white to the right, green to the left for regeneration and grey for the brakes ([page](https://www.tesla.com/ownersmanual/models/en_us/GUID-3DFFB071-C0F6-474D-8A45-17BE1A006365.html)). The two road standards (links in AGENTS.md) and the [kei limits](https://wwwtb.mlit.go.jp/tohoku/at/number2.htm) settle part of F43; the 330 x 165 mm plate still has no source. Covers F17, F19, F40, F43 to F47.
Done when: the three pictures are on disk with their sources, and every number in `RESEARCH.md` names the picture or page it came from.
- Done: no

### 2. One board round for everything
Lane: Penpot, a review
The camera, with your car at 102, 130 and 160 px, tinted in a pale and in a dark brand colour. Brightness: your car, the traffic, the path and the paint in R1's order. The rev line with its gate and dots in four states and three limiter settings, a build-up at a low limiter among them. A hood layout of its own, wider and lower. The compact box over the GT-R, 1200 x 540 with gear 168, speed 84 and other text 42. Live labels at 4.5:1, the power line named, the stop bar in state 04. The Porsche logo or TJX, readable at 1:1 in every state. Covers F1, F2, F4, F6 to F12, F14 to F16, F28, F48.
- The posts carry white reflectors on the left at 120 cm and orange ones on the right at 90 cm, as the Japanese standard has them: the game is in Japan (Lead · Design, 2026-12-22, no. 227).
- The road is a flat lit ground with no grain (Lead · Design, 2026-12-22, no. 228).
- The gear carries a steady sign on the limiter, at 3:1 at the glance (RL20 as changed on 2026-12-22), and the end of the rev line may rest in a bounce as a needle may (RL13, the notes on needles) (Lead · Design, 2026-12-22 21:34, on the frames of PR 231).
- **The last build-up, the shift and the limiter stand on this board once more in the palette of a red brand,** the Porsche one, because the game gives `primary` the car's own colour (Lead · Design, 2026-12-22 22:55). The light under the car keeps the family's blue in the build-up on every car: today a red brand's car stands in red light before the limiter too (the blind reader and the change panel of PR 231, 2026-12-22).
- The new rev line reads as full on the limiter: today's row closes in the middle while its white lights sit at the right end, so with the flash dark it looks like a bar that is not full yet. The light under the car is not a flat pad, no van floats, and the captions grow (the blind reader and the change panel of PR 231, 2026-12-22).
- The lit D is blue as in R1, #1B6FFF, because this dash copies that display. The path keeps its own blue (Lead · Design, 2026-12-22, no. 229).

Done when: Lead · Design says yes in one R0 to cockpit, hood and compact, with rest, build-up, shift and limiter side by side.
- Done: no

### 3. One render run with the board's camera
Lane: the 3070, a review
Your car at its angles with glow and brake passes, the parked car and the traffic: 16-bit masters at twice the drawn size. No extra picture set, neither for the brief's brake dive (F37) nor for a light that swings with G (F22): the real display has neither, and each one multiplies the renders (Lead · Design, 2026-12-22, no. 226). The recipe can be ready before R0, but render after it, because the camera is in every picture. Covers F13, F20, F21, F27, F38, F39, F41.
Done when: one row in Asset check's inbox covers them all and each passes, and Lead · Design passes stage 4 beside R2, the v14 photo and a film still.
- Done: no

### 4. The board and the renders in code
Lane: a build slot, the 3070
The pills leave `mod.rs`, and F3, F5 and F30 to F32 go with them. The rev line reads the live car's shift point, limiter, top gear and limiter setting. The yaw no longer steps (F35), no light leaves the envelope plus 40 px (F23), and the see-through car on pull-away is gone (F33). The family spec says what the dash draws (F18), so it no longer asks for a light that follows G (F22). In F37 the brake dive stands as a no, with no. 226 as its reason. Covers also F24 to F26, F29, F34, F36, F37, F42. In a bounce: the power figure changes at 8.6 Hz in a deep bounce: hold it at its highest while `sig.limiter_held` (the blind reader and the change panel of PR 231, 2026-12-22).
Done when: each of the 48 is ticked in issue 103, or stands there as an open no with its reason.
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

## While you wait

Nothing here needs a lane. Tests written now run in item 4's build slot.

- The camera test, the first part of the board: an SVG of the lanes, the posts and your car's box, seen from 3.2, 6, 8 and 10 m at the three car sizes, drawn with `visual-review render-svg`.
- `revline.rs`, numbers only: rpm, shift point, limiter, top gear and limiter setting in; fill, gate and dots out. Tests for limiters of 4,500, 7,000, 9,000, 12,100 and 16,000 rpm, a one-gear car and top gear (F42).
- The recipe by the Blender plan: paint, glass, lamps, spokes, strips, a 16-bit beauty pass, and `CAM_H`, `CAM_D` and the lens shift as three numbers to fill in after R0.
- Movers with tests at 60, 120 and 144 Hz: the two weights of the yaw (F35), the brake lamp's decay, the blur of the slow-down dashes.
- The FG1 sheet for the car: R2, the v14 photo, today's parked render and film still 06 at one scale.
- One row to the coordinator for `preview-export` states with the stop bar, a race, a kerb and a wet road (F16).

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the car-aware revs change now on `main` pass its R0? | Lead · Design, with the coordinator's before and after board, when it is drawn (no. 225) | 2026-12-16 |
| May the rework's closing panel also cover the revs change and the limiter's new look, as RetroCyber's does? | Project Lead | 2026-12-22 |
