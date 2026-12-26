# SimPitWall assets

Built by `cargo run --release -p asset-forge -- --masters sim_pit_wall build --set sim_pit_wall` (recipe `tools/asset-forge/src/recipes/sim_pit_wall.rs`, hero library `tools/asset-forge/src/hero/`). The pre-built kit is in `prebuild/` (`asset-forge prebuild sim_pit_wall`). The cluster draws a procedural fallback for every file that is missing. The plates cover the cockpit envelope, x −720..720, y −320..240 in local 4K px, at 1 px per px; `plate_1` is the key at the smaller azimuth, as the runtime blends it.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: rendered into the plate) | seamless anti-glare grain texture | 4096x4096 | master | computed: prebuild::surf Antiglare seed=160001 (Worley soft bumps of 22 px cells over a 256 px low swell; luminance 0.5 +- 0.04), its height made neutral (mean 0.5, deviation 0.08 over a 96 px window) | MIT (asset-forge) | the plot panes' roughness variation and faint bump (one repeat per 384 px). Master `sim_pit_wall_antiglare_grain_neutral_eb711a0c29c8.png` |
| `plate_0.png` | the pit-wall screen's static hardware: the rev plot pane (1340 x 90 px) and the g-g pane (296 x 296 px) in etched black anti-glare glass, each in a 2 px dark anodised frame edge 1.6 px proud of the glass, and the channel table's 2 px anodised header rule; key at -135° (sRGB, straight alpha) | 1440x560 | 78 KB | blender:hero (sim_pit_wall::plate_scene, Cycles 256 samples, ortho at 2 px per 4K px over the 1440 x 560 envelope, box-filtered to 1:1; the plate's rig (no softbox over the panes, no HDRI) at 0.25 power) seed=0; pane p99 0.0008, edge p95 0.189, edge max 0.307 | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_0.png` |
| `plate_1.png` | the pit-wall screen's static hardware: the rev plot pane (1340 x 90 px) and the g-g pane (296 x 296 px) in etched black anti-glare glass, each in a 2 px dark anodised frame edge 1.6 px proud of the glass, and the channel table's 2 px anodised header rule; key at -160° (sRGB, straight alpha) | 1440x560 | 95 KB | blender:hero (sim_pit_wall::plate_scene, Cycles 256 samples, ortho at 2 px per 4K px over the 1440 x 560 envelope, box-filtered to 1:1; the plate's rig (no softbox over the panes, no HDRI) at 0.25 power) seed=0; pane p99 0.0016, edge p95 0.167, edge max 0.342 | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_1.png` |
| `plate_2.png` | the pit-wall screen's static hardware: the rev plot pane (1340 x 90 px) and the g-g pane (296 x 296 px) in etched black anti-glare glass, each in a 2 px dark anodised frame edge 1.6 px proud of the glass, and the channel table's 2 px anodised header rule; key at -110° (sRGB, straight alpha) | 1440x560 | 61 KB | blender:hero (sim_pit_wall::plate_scene, Cycles 256 samples, ortho at 2 px per 4K px over the 1440 x 560 envelope, box-filtered to 1:1; the plate's rig (no softbox over the panes, no HDRI) at 0.25 power) seed=0; pane p99 0.0006, edge p95 0.181, edge max 0.296 | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_2.png` |

## 4K masters (`D:\FH6\dashes\sim_pit_wall\masters\`, Drive as fallback)

Copied by `--masters sim_pit_wall`: the Blender outputs into `hero_sim_pit_wall_plate/`, the neutral grain into `computed/`.

| Master | What it is |
|---|---|
| `sim_pit_wall_antiglare_grain_neutral_eb711a0c29c8.png` | anti-glare grain (computed, seamless 4096 px), height made neutral (mid-grey mean, fixed spread): the file Blender reads |
| `beauty_0.png` | plate, key -135° |
| `beauty_1.png` | plate, key -160° |
| `beauty_2.png` | plate, key -110° |
