# Gt7CockpitPro assets

Built by `cargo run --release -p asset-forge -- --masters gt7_cockpit_pro build --set gt7_cockpit_pro` (recipe `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs`, materials and rig shared with `recipes/gt7_hood_pro.rs`). The pre-built arch lens sprite and anti-glare texture are in `prebuild/` (`asset-forge prebuild gt7_cockpit_pro`). The cluster draws a procedural fallback for every file that is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `plate_0.png` | the meter's static hardware: an arch carrier in black glass on a polished black-chrome plinth with a brushed-steel rim lip with 95 radial smoked LED lenses (9 x 30 px), the steering rail with its notch and stops, two black-glass pedal slots on black-chrome bases, the G puck's concave black-glass dish in a polished ring and the SLIDE lamp's domed lens in its ring; covers the 1440 x 560 envelope; key at -135° (sRGB, straight alpha) | 1440x560 | 163 KB | blender:hero (gt7_cockpit_pro::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; Gt7HoodPro's band rig and materials) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_0.png` |
| `plate_1.png` | the meter's static hardware: an arch carrier in black glass on a polished black-chrome plinth with a brushed-steel rim lip with 95 radial smoked LED lenses (9 x 30 px), the steering rail with its notch and stops, two black-glass pedal slots on black-chrome bases, the G puck's concave black-glass dish in a polished ring and the SLIDE lamp's domed lens in its ring; covers the 1440 x 560 envelope; key at -160° (sRGB, straight alpha) | 1440x560 | 176 KB | blender:hero (gt7_cockpit_pro::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; Gt7HoodPro's band rig and materials) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_1.png` |
| `plate_2.png` | the meter's static hardware: an arch carrier in black glass on a polished black-chrome plinth with a brushed-steel rim lip with 95 radial smoked LED lenses (9 x 30 px), the steering rail with its notch and stops, two black-glass pedal slots on black-chrome bases, the G puck's concave black-glass dish in a polished ring and the SLIDE lamp's domed lens in its ring; covers the 1440 x 560 envelope; key at -110° (sRGB, straight alpha) | 1440x560 | 158 KB | blender:hero (gt7_cockpit_pro::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; Gt7HoodPro's band rig and materials) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_2.png` |

## 4K masters (`D:\FH6\dashes\gt7_cockpit_pro\masters\`, Drive as fallback)

Copied by `--masters gt7_cockpit_pro`, one sub-folder per job (`hero_gt7_cockpit_pro_<stem>`).

| Master | What it is |
|---|---|
| `beauty_0.png` | plate, key -135° |
| `beauty_1.png` | plate, key -160° |
| `beauty_2.png` | plate, key -110° |
