# Retro Cyber

Catalog row 19 · `ClusterTheme::RetroCyber` (config value `"RetroCyber"`) · Sci-Fi · cockpit+hood · build #6 · ★ pattern-setter (VFD dialect).

**What it is:** the Toyota Supra A70 "Panoramic Digital Meter" (1986 to 1993), the full-width vacuum-fluorescent panel, as a 2027 production revival. One long smoked lens, stepped like the A70's panel (a low strip across the width with a raised part over the centre), covers bare VFD cells on black, over one thin printed rule with its labels. From left to right: throttle and brake (in the form of the A70's fuel gauge); the centre window, with a bowed band of thin bars between a ticked scale arc and a baseline, the big blue-green seven-segment speed, the amber gear, and lateral G where the A70 has its trip; slip angle (its temperature gauge, the mirror image of the others); and power and boost (its oil and turbo). All five gauges lean 15°, as the real ones. Everything live is blue-green, every scale and gauge frame lit lime, the print white. Research, the photos it is measured from and the deliberate changes: [`RESEARCH.md`](RESEARCH.md).

**Board:** R2.5, sent to Lead · Design on 2026-12-22 and not answered yet; R2.4 is the last one passed (`D:\FH6\dashes\retro_cyber\boards\r25\`, 27 pages from `boards\gen\rc_board_r25.mjs`). The reviewed final also goes to the Penpot page `07 · RetroCyber` (`6fe75c5e-bb22-8084-8008-fd924684ddca` in file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`), which still shows the first build's boards until then. Change the board before the code.

## Signature moments
- **Ignition:** on the first observed `IsRaceOn` 0 → 1 after launch, the filaments warm for 150 ms, then 8 sectors light left to right (40 ms each) as an all-segments self-test and settle to ghost. Segments switch, they never fade. Gear and speed are live from frame 1.
- **The red zone is the rev limiter:** the scale arc's red part starts at the car's shift point. There, on one frame, its segments light hot red, the lit band and the lime scale step up and the gear's halo doubles, all steady. On the limiter only the last segment flashes (white to dim red, at most 42 px, in the driver's limiter light setting), the one before it dims and the band falls to 65 %.
- **Glass:** the kit's optical lens (PMMA, crisp edge) and one soft reflection across its face, lit by a studio light that swings with lateral G.

## OSD key
`config.extra["RetroCyberPhosphor"]`, the VFD tube colour: `a70` (default), `lime`, `amber`, `ice`. The colours are in [`spec.md`](spec.md).

## GPU budget
Under 0.5 ms in every state of both views (AGENTS.md rule 7); the measured times are in `HANDOVER.md`. What keeps it there: no frame of this dash blooms (the cells glow with local halos, a lit run in pieces of 52 px); the lens's glass is drawn only along its edge, its face is one gradient and one sheen; the grid mesh and the filaments go only where a cell can light; the moulding is drawn on rectangles that cover only its ring.

## Files
- `mod.rs`: the zone tables for both views (`Geom`: `COCKPIT`, `HOOD`), the tach scale (`Scale`), the rev states (`RevState`), the gauges, the boot, the cluster (`update`, `draw`) and its tests.
- `spec.md` (the catalog brief, now superseded by `RESEARCH.md` where they differ), `RESEARCH.md`, `HANDOVER.md`, and the dash's own `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`.
- Assets: `assets/clusters/retro_cyber/` with its `ASSETS.md`, built by `tools/asset-forge/src/recipes/retro_cyber.rs`: the Blender surround (two key lights per view, cross-faded by the virtual light) and a computed phosphor powder. Each has a procedural fallback; the shared `assets/scifi/vfd_hex_mesh.png` gives the grid mesh.
- Goldens: `tests/golden/images/RetroCyber_*.png` and `RetroCyber_hood_*.png`.

The print follows the palette; the phosphor follows the OSD key. The logo zone, over the tach legend in the cockpit and right of it in the hood, shows the car's brand logo at the zone's left edge (on a Toyota its emblem alone, so that it fills the zone's height), the driver's own name, or both, and stays empty when `ShowLogo` is off. Power reads in the user's unit (hp or kW), speed in km/h or mph.

## Commands
```
cargo run --release -p asset-forge -- --masters retro_cyber build --set retro_cyber
cargo run --release -p preview-export -- --cluster RetroCyber
cargo test -p fh6-clusters retro_cyber
cargo test -p fh6-clusters --test dash_gates
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters retro_cyber
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster RetroCyber --stats
```
The asset build, the renders and the demo use the PC's card: hold its lane with `gpu-lock` (root `SKILLS.md` section 5). Goldens are written and checked on lavapipe in WSL only (`docs/goldens.md`).
