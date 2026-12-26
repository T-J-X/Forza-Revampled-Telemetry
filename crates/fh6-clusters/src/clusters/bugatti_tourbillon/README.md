# Bugatti Tourbillon

Catalog row 9 · `ClusterTheme::BugattiTourbillon` (config value `"BugattiTourbillon"`) · Hypercar · Classic Analog family · target `recreation` · cockpit.

**What it is:** the real Tourbillon's cluster: three dials in one machined aluminium housing over an open watch movement, whose wheels and long arms turn with the hands. Speed and revs share the centre dial, power and torque the right one, tyre temperatures, boost and fuel the left one, and the window at 6 o'clock shows the gear, the speed and the logo of the car being driven. The steel rev ring is the rev limiter: it tempers from straw to blue as the revs climb to the shift point and holds one steady red on the limiter.

## Files
- `mod.rs`: the zone table, the signals and springs, `update` and `draw`.
- `draw.rs`: every drawn part: prints, hands, the tempered ring, the lines, the rubies, the window.
- `train.rs`: the movement's gearing: which hand turns which wheel and arm, by how much, and the blur of fast teeth.
- `zone.rs`: the rev limiter's phases, from rest over the build-up and the shift to the strobe.
- `art.rs`: the Blender plate, the covers and the sprites, their three keys and the fallback without assets.
- `spec.md` (the design as built), `MEASURED.md` (every radius and angle, measured on the photos), `RESEARCH.md` (sources; section 11 lists each departure from the car with its reason), `HISTORY.md`, `HANDOVER.md`; `AGENTS.md`, `SKILLS.md` and `TASK.md` for whoever works on it next.
- Assets: `assets/clusters/bugatti_tourbillon/` with its `ASSETS.md`, built by `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`.
- Goldens: `tests/golden/images/BugattiTourbillon_*.png`.

## Settings it follows
It has no option of its own. The speed unit (mph by default, or km/h) changes the outer scale, its figures and the window. The logo zone shows the car's logo, the driver's name or both. The Face light setting (Real, Dim, Dark) turns down the plate's light and the prints; the hands, the gear, the speed, the rubies and the rev lights stay as they are. The colours of the shift and the limiter never follow the car's brand.

## Commands
```
cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon
cargo run --release -p preview-export -- --cluster BugattiTourbillon
cargo test -p fh6-clusters bugatti_tourbillon
cargo test -p fh6-clusters --test dash_gates
cargo test -p asset-forge bugatti
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster BugattiTourbillon --stats
```
The asset build, the renders and the demo are GPU jobs: each goes through `gpu-lock` (`SKILLS.md` section 5). `BUGATTI_SKIN=trial` before the asset build renders a small check of the plate, `BUGATTI_SKIN=<skin>` a study of another metal; neither writes a runtime file. The goldens are written and checked as `docs/goldens.md` says, never on the PC's card.

## Penpot board
Page `07 · BugattiTourbillon` (`1f56c9c2-6544-80e9-8009-07e252a738b7`) in the master file. The build is board v2.9d; its script `gen29d.mjs` and its seven 4K pictures are in `D:\FH6\dashes\bugatti_tourbillon\boards\v2.9d\`. The older boards are on the same page, above it.

| State | Board ID on the page (row "v2.9d final", 2026-12-22) |
|---|---|
| 01 rest | `128a5a12-73eb-809c-8009-22f3bd6c10f7` |
| 02 mid cruise | `128a5a12-73eb-809c-8009-22f3c10cdba3` |
| 03 build-up | `128a5a12-73eb-809c-8009-22f3c608f74a` |
| 04 shift, held | `128a5a12-73eb-809c-8009-22f3cdc7de35` |
| 05 limiter, tip lit | `128a5a12-73eb-809c-8009-22f3d0b7e208` |
| 05b limiter, tip dark | `128a5a12-73eb-809c-8009-22f3d387411f` |
| 06 drift | `128a5a12-73eb-809c-8009-22f3c93da43b` |
