# Vernier Loupe

Catalog row 31 · `ClusterTheme::VernierLoupe` (config value `"VernierLoupe"`) · Liquid Glass category · target `concept` · Liquid Glass family · cockpit+hood. Build #17.

One large round sapphire contact magnifier, the loupe, fixed over the binnacle's centre, magnifies its own print ×2.5: the rpm to the nearest 10, a tape of 100 rpm ticks that slides under a fixed index, and a 10-over-9 vernier whose lit line reads the tens. The cluster draws the print into the kit's detail plane and the loupe refracts it; over the last 300 rpm before the shift point the loupe swells to the aplanatic ×n² (×3.13). A ring of light just outside the loupe's rim fills with the rpm and is the rev limiter (stage colours, a steady shift lamp, the limiter strobe). The speed reads through a cut-corner sapphire slab with an mph tape, the gear sits under a cut-corner prism, a G-lens roves a dot lattice outboard on the left, magnifying it more under load, and the logo zone sits outboard on the right. Benchmark: the Rolex Cyclops lens (`RESEARCH.md`; the v2 departures are its §15). The module docs (`mod.rs`) hold the zone table, the signature moments and the telemetry.

## Design board (Penpot)
Master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · VernierLoupe` (`93a2be9b-27c0-8018-8009-04e040aecffd`). Boards (1:1 at 4K px, each the view's envelope plus a 20 px margin):

| Board | ID |
|---|---|
| Cockpit · 01 idle | `10456061-031e-800e-8009-04f796be305a` |
| Cockpit · 02 mid cruise | `10456061-031e-800e-8009-04f7a185823f` |
| Cockpit · 03 redline strobe | `10456061-031e-800e-8009-04f7b31a9c77` |
| Cockpit · 04 drift braking | `10456061-031e-800e-8009-04f7cb4c8d98` |
| Hood · 01 idle | `10456061-031e-800e-8009-04f7e6d604a6` |
| Hood · 02 mid cruise | `10456061-031e-800e-8009-04f801735a59` |
| Hood · 03 redline strobe | `10456061-031e-800e-8009-04f8225218c6` |
| Hood · 04 drift braking | `10456061-031e-800e-8009-04f84a01b597` |
| 4K frame · cockpit 02 in the binnacle (3840×2160, guides) | `e49e5e49-ddfa-80ee-8009-053a8973e91f` |
| Motion notes and signature moments | `e49e5e49-ddfa-80ee-8009-053abc568d66` |
| Cockpit · 02 fix round 1 (loupe field and micro print, vernier plate, speed bar lens, G label) | `07666ff2-2080-8013-8009-06467d34b230` |
| Cockpit · 01 idle · v2 final (the loupe as hero: one magnified rpm reading, slider-window speed, prism gear; orch-reviewers v2–v4, 2026-12-09) | `75ca64ea-6610-80dd-8009-117ee726f6ef` |
| Cockpit · 02 mid cruise · v2 final | `75ca64ea-6610-80dd-8009-117ee7fa27d3` |
| Cockpit · 03 redline strobe · v2 final | `75ca64ea-6610-80dd-8009-117ee8ea031a` |
| Cockpit · 04 drift braking · v2 final | `75ca64ea-6610-80dd-8009-117ee999b580` |
| Hood · 01 idle · v2 final | `75ca64ea-6610-80dd-8009-117eea56f14b` |
| Hood · 02 mid cruise · v2 final | `75ca64ea-6610-80dd-8009-117eeb0a7ac9` |
| Hood · 03 redline strobe · v2 final | `75ca64ea-6610-80dd-8009-117eebd34d27` |
| Hood · 04 drift braking · v2 final | `75ca64ea-6610-80dd-8009-117eec87cf88` |
| Cockpit · 03 fix round 1 (pods: full cores, dark off phase, pod-tall fused bar; loupe at ×3.13; vernier flipped left) | `07666ff2-2080-8013-8009-0647109fb6e1` |
| Fix round 1 notes (text, below the boards) | on the same page |

Board order: v1's boards came before v1's code. For v2 the drafts v2 to v4 passed orch-reviewers and the eight "v2 final" boards were drawn before the v2 code was committed (exports `D:\FH6\dashes\vernier_loupe\boards\v5_final\`, 2026-12-09 03:53 UTC; code `f143dd0f` and `6e763b91`, 04:20 and 05:49 UTC). The rev limiter in the loupe's ring has its own board of the four states on the same page at y 6580 (2026-12-10, R0 yes; code `2e044f2b`).

## Files this dash owns
- `crates/fh6-clusters/src/clusters/vernier_loupe/`: `mod.rs` (the `Cluster` impl and `make`), `tests.rs` (the maths row and the zone table, no GPU), `spec.md` (the brief), `RESEARCH.md`, this README and `HANDOVER.md`.
- `assets/clusters/vernier_loupe/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/vernier_loupe.rs`.
- `tests/golden/images/VernierLoupe_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.
- Shared, added by this thread: `tools/asset-forge/src/hero/studio.rs` (parameterized glass-family studio helpers in the hero library); `VirtualLight::snap(g_lat)` in `crates/fh6-clusters/src/common/mod.rs` (jumps the shared light to where lateral G puts it, for a dash showing again after a gap).

## Commands
```
cargo run --release -p asset-forge -- build --set vernier_loupe
cargo run --release -p preview-export -- --cluster VernierLoupe
cargo test -p fh6-clusters vernier_loupe
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster VernierLoupe --stats
```
