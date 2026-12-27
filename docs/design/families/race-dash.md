# Family: Race Dash

**Pattern-setter:** ★ `BoschDdu` · **Members:** `BoschDdu`, `ValkyrieLmp1`, `Gt7ModularTripod`; new: `RackFocus`, `BionicSpaceframe` · **Hero:** [`heroes/race-dash/`](../heroes/race-dash/) · **Template:** [`race-dash-template.png`](race-dash-template.png)

Added in Phase 3 on the research's recommendation (RESEARCH.md §10): four vendors, F1 and LMDh converge on an architecture no other family owns.

## Language
An honest race display. A machined housing carries a top LED bar with recessed lens pods; a true-black screen shows a giant gear and tabular data grouped by alignment and micro-labels alone. Every lamp has a threshold, a priority and a real telemetry source; warnings outrank shift lights; nominal states are neutral and colour appears only by exception.

**Is not:** a wireframe of outlined tiles, iOS-button pods, permanent decorative alarm lamps, five saturated hues at the limiter.

## Layout grammar (cockpit)
| Zone | Element | Geometry |
|---|---|---|
| Z5 | hooded housing | 1240 wide at the top, 1180 at the bottom, top corners 120, bottom 40, carbon twill, 1 px light-driven rim |
| Z1 | 10 LED lens pods in the bar (the strip) | 88 × 30, 26 px gaps, x −557 + 114·i, y −306 |
| Z3 | segmented rev bar | 45 segments, 1000 px span at y −236, 72% of `primary`, stage colours above 7300 / 8000 rpm |
| Z4 | signed longitudinal-g bar | ±260 px at y −160, ink for accel, warning for braking |
| Z1 | giant gear | `race` 800 cap 236, centred |
| Z2 | speed (left column) | `race` 700 cap 112, tabular, ghost 8s |
| Z4 | lap data (right column), tyre quad under the gear, alarm lamps (bottom row) | hairline dividers at x ±170 fade at both ends |

## Materials and light
Carbon twill (Phase 6 texture, procedural 2×2 fallback) with a diagonal sheen; pods use the LED-lens optics in `components.shiftLights.pod` (2-stop radial, inner rim, top glint). Parallax: housing ±4, screen ±2, data 0.

## Type and colour
`race` (Saira Condensed 700/800) for every value; labels `text` 700 caps at 25–30% of value height. `primary` = rev bar; `shift` = pods at shift, steady, and the REV lamp (family default `#B27CFF`, ≥ 60° from primary). On the limiter, never at the shift point, the lit rev segments turn steady ink, the strip turns `warning` red and holds, and only the white core in it flashes.

## Alarm lamps (only with a source)
Left: FUEL (fuel < 10%), TC (rear slip ratio > 1.0 with throttle > 20%), ABS (front slip ratio > 1.0 with brake > 20%). FH6 sends the slip ratio normalised: 0 is full grip and above 1.0 is past the grip limit (FH6 Data Out, cited in `crates/fh6-clusters/src/clusters/rack_focus/RESEARCH.md` section 5), so both thresholds are the limit itself; the earlier 0.15 read the field as a raw ratio, which in these units is near full grip (corrected 2026-11-28, `common::race::TC_REAR_SLIP` and `ABS_FRONT_SLIP`). Right: REV (limiter), TYRE (any tyre overheated). No lamp without a packet field behind it. `fh6-core` decodes every FH6 field since main 60c99c9 (fuel, lap data, tyre temperatures and slip included); their units and signs are confirmed only at the real-game check C, so a dash keeps each assumed unit in one named constant (Bosch DDU: `clusters/bosch_ddu/race.rs`).

## Motion and signature moments
- **Signature:** the outside-in fill landing on the centre pair above the gear; at the shift point the whole strip holds the steady shift colour; on the limiter, never at the shift point, a strip of lamps turns red and holds, and a white core of at most 42 px flashes at 10 Hz in the one or two lamps nearest the gear (`common::shift::LimiterLamps`; tokens `revStages.doc`, rev-limiter spec RL4–RL7 and RL13).
- **Gear change:** token motion; the gear is the only large moving element.
- **Event pages:** an event (pit, flag) may swap the rank-4 area (Bosch event pages), never the gear.

## Do / Don't
- Do align data instead of boxing it.
- Don't light green for nominal; don't keep lamps that can never light.

## Phase 6 assets
Carbon weave albedo + normal, anodised-aluminium bar, LED-lens normal, Allen-bolt sprites (optional).

## References
Bosch DDU 10/11, AiM MXG Strada, MoTeC C1xx and SLM-C priorities, Cosworth CCW Mk3, McLaren MCL40 and Porsche 963 wheels (RESEARCH.md §3).
