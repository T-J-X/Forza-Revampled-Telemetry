# BoschDdu: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Boards: full and compact | `automotive-hardware-parity`, `driver-glance-and-motion-audit`, `penpot` MCP on one writer | First turn `ddu10_press.jpg` to a front view: its screen corners are (1240, 552), (4038, 609), (4027, 2562) and (1246, 2412) px, and the screen is 152.4 x 91.44 mm. One perspective transform does it, in a throwaway script outside the repo. Check: the gauge's outer hairline is then a circle of 34.5 mm radius, within about 1%. Lay it under the board at 4.09 px/mm. The race page needs its first board |
| Case texture | `comfyui-hero-textures` | The bead blast exists (seed 71207). Remake it only if it still reads as noise under the new light |
| Case, lights, trough | `film-grade-hardware`, `blender-hero-assets` | The table below. `MASTER_SCALE` 5 gives 4400 x 2800 px (the box filter needs a whole number); today's master is 1760 x 1120 |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` (`GEOM`, `draw_leds`, `draw_horizon`, `draw_rev`, `draw_fuel`, `draw_laps`), `race.rs`, `hardware.rs` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift and limiter, both panel sets, the GPU cost while dimmed |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-motorsport |

## Blender plan

The recipe renders one housing in Cycles, 384 samples, with three light keys (rest at -135 degrees, 25 to each side) blended by lateral G. The rows run from the back to the front. Levels are linear luminance in Bosch's photo. "Seen" is our render of 2026-12-01 beside it.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Back shell | the grey metal of the case, a little lighter (0.12) | parted from the frame by a dark seam (0.06) | bead blast | missing | the seam shows in the wall at 3x |
| Case wall | satin grey metal, fine bead. Bosch names no material; ours is anodised aluminium | 0.10 at the bevel, falling to the seam | bead blast, ComfyUI seed 71207 | built, with 6 px a side for everything (`WALL`); seen as a thin bright tube round black | about 7 of the 15 px a side are wall, and it has depth |
| Bevel | the same metal, machined smoother, about 5 px wide from the front | the photo's own levels, as ruled (item 3 of [TASK.md](TASK.md)): 0.26 at the top and left, 0.05 at the right, 0.03 at the foot, no outline; it moves with the key | none | built as an even line, p95 0.50 (sign-off audit) to 0.54 (scrim panel) | brightest over darkest 7 or more on every key (FG7), at these levels |
| Joint | black seal, matt | a real gap of 3 px with a floor | none | missing: `GLASS_GAP` is 0.05 | black all round at 3x |
| Cover glass | black glass, bonded, edge to edge | the ground edge is a hairline of 0.01 to 0.02; the face mirrors nothing | none | built without the ground edge | `#000000` where unlit |
| Dark lights, 20 | flat grey windows in the glass's black print, 0.07 | square ends, no rim, no relief, no highlight | none | built as raised round lozenges | flat, 28 x 7 at most |
| Light sensor | a smoked window of 5 mm (21 px), 0.01, under the right-hand lights ([manual](https://www.manualslib.com/manual/1580875/Bosch-Ddu-10.html), p. 142) | none | none | built at 16 px, with a ring | a faint flat disc |
| Gauge trough | dark dished track, rendered without band, needle or print | lips 0.035, groove 0.011, the dish inside 0.045; a blue wash rises from the horizon | none | missing; seen as an empty black hole | a bowl with depth that runs on under the horizon |
| Lit lights | light, not hardware: a flat, even core with square ends, a halo of at most 6 px | none on the metal round it | none | drawn in code as a pale pill with an even rim | beside the photo's green and yellow lights |
| Needle | a white hairline from the band's outer edge in to half the ring's radius, fading out | its own shadow on the trough | none | drawn in code as a thick bar from ring to ring | crisp at 3x |

No screw shows on the front. **In the recipe:** `housing_outline()` takes the new outline (keep the crest at -316, lower the corners), and `GEOM` in `mod.rs` the same numbers, because a test compares the two. `body_profile()` gets a band each for shell, seam, wall, bevel and joint, and `body_mesh()` a material slot per band (`Mesh.mats`, `Part::mesh`): `mat::machined_alu()` in the body's colour, the bevel at a lower roughness. The windows are `Part::extrude` with no bevel, flush with the glass. `housing_rig()` keeps its key and gets the four soft surround lights of `film-grade-hardware` step 3 (`Light::soft`); lower the exposure, do not darken the metal.

The lights, the beam, the horizon, the headings and all figures are light, so the kit draws them: a slot is `Shape::rect` filled with one colour plus `Painter::glow`; the horizon and the beam are fills with `Gradient::linear`; the halo of PREDICTED is a bloom layer, as on the gear (`LayerOptions`, `GEAR_BLOOM`). That saves an emission pass for each colour group. Spec 6.1 asks for rendered lit lenses that light the brow. The photo shows neither, and the spec gives way to it (item 1 of [TASK.md](TASK.md)).

## Motion plan

A race display has no mass to move: a light is on or off, and the band stands where the rpm is. So only the G ring and the light over the case may lag.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Top lights | revs against 0.75 to 1.00 of `shift_rpm` | on at once; off in a straight 0.05 s (`RELEASE_S`); held until 120 rpm under their step (token `hysteresisRpm`); on a gear change straight to the data (issue 101, F29) | kit | built without the last rule, and the level is capped at 9.5 of 10 lights: the ninth comes on at about 0.95 and the tenth at 0.98 of the shift point instead (spec 6.1) |
| Shift | `shift_rpm` | all ten change to the shift lamp on one frame and hold | kit | built |
| Limiter | `on_limiter` only | the fifth and sixth light, white-hot, each at most 42 px wide with its glow: 10 Hz (token `limiterStrobe`), or a 2 Hz breath 40% deep, or steady, as the driver chose; the other eight do not change | kit | built with the middle six; the coordinator's `claude/limiter-style`, part 2 |
| Rev band and needle | the rpm, one value for both, no spring | on a limiter bounce they rest on the highest rpm of the last 0.3 s (`PEAK_HOLD_S`); a drop over 500 rpm lets go (`BOUNCE_RPM`). Both are our guesses: no Bosch source. Level 0.30 to 0.40 as in the photo; 0.50 is the most before the shift zone (RL18) | kit | built. With the rpm held just under the shift point, 1,456 px still flash at 30 Hz (coordinator's audit, 2026-12-22): name the part (IM11) |
| Band colour | the shift state | a real page switches colour at its limit, with hysteresis (RESEARCH.md item 10): white on the shift frame, back on the release frame. On the limiter it reads `sig.limiter_held`: the kit keeps that for 0.5 s after the last limiter frame, so that a bounce cannot flash it, and an upshift ends it on its frame (spec RL13, note of 2026-12-22; PR 183) | kit | built with a 0.10 s fade and a 0.35 s hold (`ARC_FADE_S`, `ARC_HOLD_S`): drop both |
| Gear | `gear` | `HeroGear`, whole on its first frame; no pulse on the limiter (Lead · Design, 2026-12-22) | text | built with a 2 Hz pulse after 0.5 s: it goes |
| Beam flare | a gear change | 0.25 s, from 0.6 down to 0 (`FLARE_S`, `FLARE_PEAK`), our own flourish | kit | built; judge 0.6 again once the beam is at its real level |
| Tyre bars, fuel ring | tyre temperatures; fuel | bar colour turns 1.5 °C past its step; the ring moves in steps of 0.6% (`FUEL_HYST_PCT`) | kit | built; the ring becomes a 270 degree gauge |
| Lap figures | the lap fields | a finished lap stands 5 s as LAST (`LAP_HOLD_S`); the figures switch on their frame, as a Bosch page changes on an event | text | built |
| G ring | lateral and long G | `GBall`, the token spring; full at 1.5 g | kit | built |
| Side lights | brake; driven wheel slip under throttle | latched steps of a fifth; spin 0.6 to 1.4 in steps of 0.2, off 0.05 lower | kit | built |
| Digits | speed, rpm, power, boost, G | hysteresis on the raw value: rpm 30, power 1% or 3, G 0.03 | text | built |
| Light over the case | lateral G | `VirtualLight`, three keys | plate cross-fade | built |
| Return after a pause | `dt` of 0.09 s or more | snap (`RESUME_DT`) | none | built |

## Reuse

- `common::HeroGear`, `common::gball::GBall`, `common::speed::TabularSpeed`, `common::lap::LapTracker`, `common::race`, `common::VirtualLight`, `common::label::logo_zone`.
- Bosch housing v4 of orch-scrim holds this dash's case inside its own: `D:\FH6\orchestrators\scrim\shots\bosch_v4_full.png`. The new outline breaks that fit: change the case here first, then tell orch-scrim. On the carbon the case needs a contact shadow, a dark gap of 2 px all round and a soft shadow below (Lead · Design, 2026-12-22): orch-scrim builds it, board v3's picture in the car shows it.
- Forged carbon for the plate round the case is orch-scrim's; this dash renders none.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters bosch_ddu
cargo test -p fh6-clusters --test dash_gates
cargo test -p asset-forge bosch_ddu
cargo run --release -p asset-forge -- --masters bosch_ddu build --set bosch_ddu
cargo run --release -p preview-export -- --cluster BoschDdu --out D:\FH6\dashes\bosch_ddu\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\BoschDdu\held_sequence --frames 45-71
```

## Gaps

- The recipe takes its caps from its own rig. The highlight knee of `film-grade-hardware` is not on `main`: take `img::cap_highlights` from commit `2e3b1a14`.
- No face in the font pack has the photo's wide figures with a foot under the 1. Tomorrow has the foot but cut corners, Share Tech Mono has it but is narrow and slashes the zero. The ruling takes regular Saira, spaced to the photo (item 1 of [TASK.md](TASK.md)).
