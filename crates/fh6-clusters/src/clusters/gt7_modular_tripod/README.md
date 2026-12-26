# GT7 Modular Tripod

Catalog row 14 · `ClusterTheme::Gt7ModularTripod` (config value `"Gt7ModularTripod"`) · Motorsport category · target `recreation` · Race Dash family · cockpit+hood · build #40.

**What it is:** the full meter Gran Turismo 7 draws in its Normal View, rebuilt as hardware. Two round dials that fill instead of pointing, speed left and revs right; between them the trapezoid pod with a hundred red ticks on its arch, the speed, the gear and the box that names the next gear; under the pod the display with its pages. Three separate pieces of smoked glass and polished steel, no panel behind them. Status: **built**, in review.

Board: Penpot page `07 · Gt7ModularTripod` (`489cb0aa-4cff-80d3-8009-10e47fa37a57`), r5.1. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files
- `mod.rs`: the zone table, the `Cluster` (`update`, `draw`) and the faces. `geom.rs`: both views' layouts. `compact.rs`: the layout for a car's own binnacle. `look.rs`: the colours and the light of every still part.
- State with no painter, each with its own tests: `rev.rs` (strip, gear box, ring fill, scale), `lamps.rs` (telltales, kerb rings, braking tint, red share of the pedal bars), `gauges.rs` (learned speedometer scale, odometer, fuel, boost or power), `pages.rs` (which page is up, and what each page shows).
- Drawing: `pod.rs`, `dials.rs`, `display.rs`, `icons.rs` (the pictograms as shapes), `hardware.rs` (the rendered plates and the fallback without them).
- `tests.rs`: the dash's tests, and the `Rig` that drives it as the host does.
- `spec.md` (the catalog brief; where it differs from GT7's own meter, `RESEARCH.md` wins), `RESEARCH.md`, `HANDOVER.md`, and the dash's rule files `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`.
- Assets: `assets/clusters/gt7_modular_tripod/` with its `ASSETS.md`, built by `tools/asset-forge/src/recipes/gt7_modular_tripod.rs` with `room.rs` and `trim.rs`.
- Goldens: `tests/golden/images/Gt7ModularTripod_*.png`. Its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator.

## The compact layout
Inside a car's own binnacle the dash shows at 0.44 to 0.9 of its size, so `compact.rs` lays the meter out again in a box of 1200 × 540 local px round the anchor: the pod grown out into a roof over both dials, the gear, the speed, the revs, the next gear, LOCK, SPIN and the logo. It is drawn in the cockpit view when `Layout::envelope` is that box; no host sends it yet, so the dash shows its full layout everywhere. The plate recipe renders its hardware with the other two (`plate_compact_*`, `box_compact_*`, `suggest_compact_*`).

## Option (config extra key, hot-reloaded)
| Key | Values | Default |
|---|---|---|
| `Gt7ModularTripodPage` | the display's page: `TRAIL`, `G-G`, `SLIP`, `POWER`, `BRAKE`, `LAP` | `G-G` |

GT7 turns its pages with the D-pad, which the overlay may not take. One event turns the page by itself: a front lock under heavy braking shows `BRAKE`, at most once in five seconds. `LAP` needs laps from the game; without them the dash shows `G-G`.

Shared settings it follows: units, palette, display font, logo or name, the limiter style (strobe, breath, steady) and the Face light, which takes down the still print and never a live light.

## Commands
```
cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set gt7_modular_tripod
cargo run --release -p preview-export -- --cluster Gt7ModularTripod
cargo test -p fh6-clusters gt7_modular_tripod
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster Gt7ModularTripod --stats
```
The asset build, the renders and the demo are GPU jobs: hold the lock of the lane you run on (root `SKILLS.md`, section 5). Goldens are written and checked on lavapipe in WSL only (`docs/goldens.md`). GitHub runs the tests at every push.

### Historical round-one board

#### Design board (drawn ahead by orch-motorsport, 2026-12-08)
Penpot page `07 · Gt7ModularTripod` `489cb0aa-4cff-80d3-8009-10e47fa37a57`, round 1: 02 mid cruise (cockpit) `489cb0aa-4cff-80d3-8009-10e47fdd35b7`, drawn to `RESEARCH.md` §11.4 and §11.7 (GT7's Normal View meter at scale 0.79, tyre block left out; MFD page G-G). Exports and the side-by-side with GT7: `D:\FH6\dashes\gt7_modular_tripod\boards\`. Sent to orch-reviewers (`board`). Still to draw: the other three states, the other MFD pages and the hood layout.
