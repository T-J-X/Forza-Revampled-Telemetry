# AMG MBUX Superscreen

Catalog row 4 · `ClusterTheme::AmgMbuxSuperscreen` (config value `"AmgMbuxSuperscreen"`) · Modern Digital 2027 · cockpit · build #9.

Status: **complete** (Phase 7 cluster chat). See `HANDOVER.md` for the exit criteria, critique and numbers, and the module docs in `mod.rs` for the zone table.

## What it is
"Pillar-to-pillar black glass" as one physical object. The whole cockpit envelope is modelled in Blender to the cluster's layout and rendered in Cycles once per key light: a black glass pane with a clear-coated bevel and a ceramic frit band printed round it; a brushed aluminium trim strip under it holding a frosted acrylic light guide; a dark brushed-titanium performance-bar extrusion with 40 matte glass cells; 11 gloss-black diamond LED caps in gunmetal bezels; the gunmetal bezel of the gear lens; the dark titanium rim of the trail window. The metals get their grain from a ComfyUI SDXL brushed-aluminium plate and the frit its dots from a ComfyUI frit plate. Lateral G blends the two key-light renders and slides a separately rendered glass sheen across the pane.

Every live value is light on that hardware:
1. The gear (Saira Condensed 700, cap 180) under a Blender polished sapphire dome (Ø260), and the 11 diamonds lit inside their caps.
2. The speed (Saira 300, cap 112, no bloom).
3. The performance bar: the glass cells fill from idle to the car's shift rpm in `primary`, the light extracted dot by dot through the ComfyUI light-guide plate, led by an end cap in the live phase colour.
4. The trail window: a phase-painted light curtain of the last 120 trail samples behind the Blender ego arrow, seen from an orbit camera pitched 55° on the car's right, plus a dashed 1.5 s predicted arc.
5. Shy power / torque (derived) / boost tiles, and the logo zone.

Signature moments: the phase-painted contrail; the limiter, where only the diamonds strobe while the bar holds full and the lens rim holds a steady `shift`; the gear change, with a light sweep across the lens bezel.

## Files this cluster owns
- `crates/fh6-clusters/src/clusters/amg_mbux_superscreen/`: `mod.rs`, `spec.md` (the brief), this README, `HANDOVER.md`.
- `assets/clusters/amg_mbux_superscreen/` (ledger `ASSETS.md` there) and `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`.
- `tests/golden/images/AmgMbuxSuperscreen_*.png`.

## Commands
```
cargo run --release -p asset-forge -- build --set amg_mbux_superscreen
cargo run --release -p preview-export -- --cluster AmgMbuxSuperscreen
cargo test -p fh6-clusters amg_mbux_superscreen
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_superscreen
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxSuperscreen --stats
```
The asset build touches the shared `assets/ASSETS.md`, `assets.json`, `contact-sheet.html` and `forge.lock.json` through asset-forge's generic ledger step; revert those four files after a build (`git checkout -- assets/ASSETS.md assets/assets.json assets/contact-sheet.html assets/forge.lock.json`): this cluster's ledger is its own `ASSETS.md`.
