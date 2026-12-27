# AeroSmokeTunnel: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). Script names without a path are in `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\r3\`.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Smoke for r3 | `instrument-motion` | `flow.rs` carries the parcels, its `dump_threads` test prints them, `smoke.mjs` draws them. Put the result beside [the photo](https://borgoltz.aoe.vt.edu/aoe3054/manual/expt1/SampleSmokeFig.jpg) at one scale |
| Plates | `kit-and-prebuild-reuse-gate`, `film-grade-hardware`, `blender-hero-assets` | `scene.mjs` writes the jobs. Black titanium is the nearest still in the film |
| Board r3 | `penpot` MCP on one writer, `driver-glance-and-motion-audit`, `fh6-visual-review` | `compose.mjs` and `shot.sh`; `visual-review diff` of `s03c` and `s03d` shows the strobe's box |
| The tunnel's ceiling, before the plates | `comfyui-hero-textures` | One 4096 px picture that tube, lip, nozzles and the car's glass mirror: narrow strip lights in a dark ceiling, black between them. Ruling B of 2026-12-22 asks for one ComfyUI asset (branch's SKILLS.md); the smoke grain is out |
| Code | `rust-best-practices`, `instrument-motion` | Movers in files without a `Painter`, as `flow.rs` is |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Moving smoke in side vision; static caps on frame, nozzles and car |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-psychedelic |

## Blender plan

Look test 1 was posted on 2026-12-22 at 10:57 UTC: frame, glass tube, nozzles and clay car as one lit scene. By the chat's own verdict it is not good enough: the car is lit flat, the glass is grainy, the background is grey where it must be black. Look test 2 follows. The sizes and materials below are those of `scene.mjs`, in px on the 4K screen, the deepest part first, with its height over the tunnel's floor. The recipe on the branch (`6bc5e0ae`) holds the same parts for both layouts: `layout.rs` (positions), `car.rs`, `solid.rs` (cut plates, pipes, turned parts) and `scene.rs` (finishes, light). Make each change of this table there too. The scale's figures change with each car: print them live.

| Part, height | Material and finish | Edge and light | Change before the next render; check at 1:1 |
|---|---|---|---|
| Floor of the test section, 0 | `mat::matte` [.010, .010, .011], roughness .6 | none | under 0.003 between the threads, no band, no veil |
| Turntable ring, 280 across, 17 wide, 1.4 | `mat::spun` [.16, .165, .175], .36 | a scale every 10°, longer every 30° | the job lays 36 bright bars on the ring; a turntable's scale is cut in: 1 px deep, light in the far wall, 0.20 or less |
| Car, 228 x 91, on the disc; at 240 long the spec's saloon is 93 wide and its SUV 97 (`assets/adas/`) | clay: `mat::matte` [.52, .27, .15], .58; windows `mat::piano_black`; wing on two black titanium necks, mirrors on stalks | key from the upper left at 38°, shadow on the disc, shut lines scribed 1 px | no streaks along the body; bonnet, roof and glass read as volumes |
| Smoke, over the disc, under the car's cut-out | none: live | dense core, fine torn edge | threads, not grey bars; no line round the car |
| Nozzles, 19: eleven in the top lip, a row in every other lip | `mat::polished` steel [.672, .637, .585], .17: pipe 7.4, drawn down to a mouth of 3.4 with a bore of 2.4 | one highlight along each pipe; a hexagon nut in the window's flange | take the eleven taps off the glass: the feed runs inside the lip (TASK.md, item 2); the thread starts inside a black bore |
| Recess behind the readouts, 8 | `mat::machined_alu` [.030, .030, .033], .46, beaded | lit far wall, shaded near wall | black, no grey panels; quiet behind figures and logo |
| Frame, 30: rim, window flange, bottom rail in one piece | `mat::machined_alu` [.085, .086, .096], .36, beaded | window edge in 9 px: lip `mat::polished` .15, ledge `mat::brushed` .34, bright land, black wall | beside `03-black-titanium-G04621.png`: a thin line along the edge, one soft pool of light on the face |
| Rev tube, 19, the tunnel's manometer | `mat::glass`, index 1.47, 22 across, bore 15.6; three steel unions, inlet, ferrule | one thin highlight along the tube and round the corner | nothing hangs on it; its scale is cut; glass when empty, a column with a hollow head when filled |
| Lens at the limiter mark, 19 | `mat::glass`, index 1.77, 22 across, black behind it | dark until it strobes | its box is 42 px or less |

Lead · Design opened car, nozzles and frame on 2026-12-22. Tube and lens wait for r3's yes; render them again if r3 changes them.

## Motion plan

The dash draws nothing of this yet. `flow.rs` on the branch moves the smoke, with 13 tests. The constants are its own, those of RESEARCH.md and the design tokens, or computed on 2026-12-22; a guess is called one. Where this table differs from the branch's motion plan of the same day, it says so.

| What moves | Driven by | Model and constants | Drawn how |
|---|---|---|---|
| Threads | `slip_deg`, `yaw_rate`, `speed` | `Smoke::advance(air, drift)`: the air carries each parcel, and one leaves every tube each 7 px. Drift is 50 px to a metre up to 39 mph, then 880 px/s: a new slip angle reaches the nose in 0.06 s and the lower lip in 0.42 s. The branch's plan has 360 px/s, which needs 1.0 s to the lower lip, and a 0.150 s spring on slip and yaw. Leave the spring out: the smoke's own travel smooths the picture, and `Signals` already smooths slip by 80 ms; give the raw yaw rate the same 80 ms. `alpha` is minus the slip. `omega` is the yaw rate over the true speed in px, never over the held one, else every bend above 39 mph is too tight; deadband 0.02, limit 2.5 rad/s, turn radius at least 0.4 of the window | `Shape::Line` pieces with butt caps: they have a width at each end, `Shape::Polyline` has only one, so no new kit stroke is needed |
| Width and light of a thread | path, \|u\| | two terms: slow air widens it by 1 ÷ \|u\| and keeps its light; spreading widens and dims it by the same factor | the same pieces |
| Colour of the smoke | the shift point, then `limiter_held` | amber with the window's lamp on the crossing frame, at least as bright as in the build-up, and steady (TASK.md, item 1) | the same pieces |
| Eddies in a slide (a model) | `slip_deg` | none below 5.7°, full at 13.8°. `flow.rs` lets one go from the nose's lee edge and one from the tail every 0.55 car lengths, 125 px. A wake's slow beat has a Strouhal number of about 0.2 ([for spheres](https://en.wikipedia.org/wiki/Strouhal_number)): for 179 px across the stream that is 900 px. Fewer, larger eddies read calmer: show both on r3 at 3x | the parcels roll up on them; an eddy itself is never drawn |
| Which lip blows | direction of the stream | the side that faces the wind, 5° of play (guess); smoke already out travels on | new parcels only; ruled (TASK.md, item 1) |
| Density | drift | bright spots 59 px apart ride on the smoke, a quarter of that a frame at 880 px/s | light along the pieces |
| Smoke at a standstill | `speed` | below 5 m/s it fades to 30% in 1.5 s; without drift it keeps its last shape | opacity |
| Yaw figure and index | `slip_deg` | figure held by `Hysteresis`; the index on the turntable takes the same value; both hidden below 5 m/s, with a 120 ms fade | live |
| Column in the tube | `rpm` with `rpm_rate` | token `ribbon`: 0.070 s, damping 0.9, feed-forward, with the three needle rules of `instrument-motion` | live; a hollow head, the revs at its lowest point |
| Its light | raw `rpm` | 0.46 at idle and in cruise (0.50 at most), full from the shift zone on; the empty tube 0.20 or less (TASK.md, item 3); #FFD36A on the crossing frame; never by time | the lit pass times this level |
| Limiter strobe | `on_limiter` | 10 Hz, lit on its first frame: the lens, 21 px, with glow to 39 px; off with a 25 ms decay | `StrobeClock` |
| Gear change | `gear` | the new numeral whole on its first frame; one brighter parcel leaves each tube and rides with the smoke | `HeroGear`, the same pieces; goes on r3 |
| Light on metal and clay | `g_lat` | token `light`: 0.150 s, critically damped | cross-fade of three renders, key at -160°, -135° and -110°, `VirtualLight` |

After a gap of 0.09 s or more call `Smoke::settle`, so that the first frame is complete: 95 steps at once, so time it. Reduced flash: a 2 Hz breath, no brighter parcels.

**The car-shaped map** is ζ = z + c1/z + c2/z² + c3/z³ + s on the circle \|z\| = a. Fitted to r3's outline (`halfW` in `car.mjs`, 240 px long): a 90.5924, c1 3416.8, c2 -7100.02, c3 -6047480, s 0.5239; off by 1.7 px at most and 0.7 px on average. For 228 px scale a and s by 0.95, c1 by its square, c2 by its cube, c3 by its fourth power. In `flow.rs`: `Body` holds the five numbers; `plane` becomes ζ; the stretch becomes ζ′ = 1 - c1/z² - 2·c2/z³ - 3·c3/z⁴; the spin becomes -iω times those terms of ζ(z)·ζ(a²/z) that have a negative power of z; `circle` becomes Newton's method, needed only for the tubes and the tests. The eddies and their images live in the circle's plane and stay as they are. Checked on 2026-12-22: no air passes through the outline, turning or not, to 1e-14; every critical point lies inside, at 0.73 a or less. With c2, c3 and s at 0 it is the ellipse of RESEARCH.md section 4.1, so the old test values stay.

## Reuse

- `common::HeroGear`, fed with `update` and not `update_on_limiter`, so that its 2 Hz pulse is not drawn beside the strobe (RL20); `common::TabularSpeed`, `common::label::logo_zone`, `common::VirtualLight`, `fh6_kit::StrobeClock`, `fh6_kit::Hysteresis`.
- The rules for the column's level are `LimiterHold` in `porsche_analog/readout.rs` and `approach` in `common/tach.rs`, both private: copy them with their tests.
- `common/adas_road.rs` already assumes that a positive yaw rate turns right: the same check in the game answers both.
- `assets/glass/blue_noise_128.png` against banding in the dark window.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters aero_smoke_tunnel
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters aero_smoke_tunnel build --set aero_smoke_tunnel
cargo run --release -p preview-export -- --cluster AeroSmokeTunnel --out D:\FH6\dashes\aero_smoke_tunnel\renders\<date>_<label>
cargo run --release -p visual-review -- motion <render folder>\AeroSmokeTunnel\sequence
```

## Gaps

- `common::ribbon::PathRibbon` draws an arch or a squircle's rim, not a straight run with a corner, and `common::liquid::LiquidChannel` is a round mercury tube. Build the tube in the dash's folder and name it in the handover.
- The hero library has no car seen from above and cannot import a `.glb`. The r3 draft shapes its car as a height field (`car.mjs`); IsochromaticLoadPath wants the same plan view, so offer it.
- No photo of a car in smoke from above was found (`references\SOURCES.md`): the board draws that view from the model alone.
- A cluster has no fragment shader of its own, so the threads come from the kit's shapes. The board draws nine strands to a thread, about 7,500 pieces; the branch's plan has two or three. Draw the board with three, about 2,500 of the 16,384 pieces the kit takes a frame, so that it shows what the dash can draw. No blend mode keeps the lighter of two pieces, so overlaps show as beads; the drafts have them behind the tail. Look at 3x.
