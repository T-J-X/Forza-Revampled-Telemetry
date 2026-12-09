# Gt7CockpitPro assets

Built by `cargo run --release -p asset-forge -- --masters gt7_cockpit_pro build --set gt7_cockpit_pro` (recipe `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs`, materials and rig shared with `recipes/gt7_hood_pro.rs`). `prebuild/` keeps orch-motorsport's pre-built kit (`asset-forge prebuild gt7_cockpit_pro`); the plate draws its own lenses, so the cluster loads none of it. The cluster draws a procedural fallback for every file that is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: rendered into `plate_*.png`) | seamless forged-carbon texture | 4096x4096 | master | computed (the scrim's shared forged carbon v3b layout and direction map, by Tools · ComfyUI: CPU procedural, `fc3.py` seed 93001, no SDXL, broken-polygon flakes, seamless by construction; reused on the Project Lead's direction; `D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_layout.png` and `orchestrators\scrim\forged_carbon\forged_carbon_v3b_direction.png`) | MIT (project) | GT7's pod face behind the readout: levels stretched to the 0.01..0.99 percentiles, one repeat per 1800 px (wider than the pod, which sees it from 620 to 1400 px across), `mat::forged` with each flake's anisotropic lobe from the direction map (0.85), under frosted Liquid Glass (TJX). Master `forged_carbon_v3b_layout.png` |
| `plate_0.png` | the meter's static hardware: GT7's trapezoid pod as frosted Liquid Glass over forged carbon, an arch carrier in black glass on a polished black-chrome plinth with a brushed-steel rim lip with 95 radial smoked LED lenses (9 x 30 px), the steering rail with its notch and stops, two black-glass pedal slots on black-chrome bases, the G puck's concave black-glass dish in a polished ring and the SLIDE lamp's domed lens in its ring; covers the 1440 x 560 envelope; key at -135° (sRGB, straight alpha) | 1440x560 | 308 KB | blender:hero (gt7_cockpit_pro::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; Gt7HoodPro's band rig and materials) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_0.png` |
| `plate_1.png` | the meter's static hardware: GT7's trapezoid pod as frosted Liquid Glass over forged carbon, an arch carrier in black glass on a polished black-chrome plinth with a brushed-steel rim lip with 95 radial smoked LED lenses (9 x 30 px), the steering rail with its notch and stops, two black-glass pedal slots on black-chrome bases, the G puck's concave black-glass dish in a polished ring and the SLIDE lamp's domed lens in its ring; covers the 1440 x 560 envelope; key at -160° (sRGB, straight alpha) | 1440x560 | 319 KB | blender:hero (gt7_cockpit_pro::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; Gt7HoodPro's band rig and materials) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_1.png` |
| `plate_2.png` | the meter's static hardware: GT7's trapezoid pod as frosted Liquid Glass over forged carbon, an arch carrier in black glass on a polished black-chrome plinth with a brushed-steel rim lip with 95 radial smoked LED lenses (9 x 30 px), the steering rail with its notch and stops, two black-glass pedal slots on black-chrome bases, the G puck's concave black-glass dish in a polished ring and the SLIDE lamp's domed lens in its ring; covers the 1440 x 560 envelope; key at -110° (sRGB, straight alpha) | 1440x560 | 305 KB | blender:hero (gt7_cockpit_pro::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1; Gt7HoodPro's band rig and materials) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_2.png` |

## 4K masters (`D:\FH6\dashes\gt7_cockpit_pro\masters\`, Drive as fallback)

Copied by `--masters gt7_cockpit_pro`, one sub-folder per job (`hero_gt7_cockpit_pro_<stem>`).

| Master | What it is |
|---|---|
| `forged_carbon_v3b_layout.png` | forged carbon (the scrim's shared tile v3b layout, CPU procedural `fc3.py` seed 93001, seamless 4096 px): the pod face's colour |
| `forged_carbon_v3b_direction.png` | forged carbon fibre direction (the scrim's v3b, seamless 4096 px): each flake's anisotropic lobe |
| `beauty_0.png` | plate, key -135° |
| `beauty_1.png` | plate, key -160° |
| `beauty_2.png` | plate, key -110° |
