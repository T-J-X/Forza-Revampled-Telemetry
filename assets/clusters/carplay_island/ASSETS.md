# CarplayIsland assets

Built by `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island` (recipe `tools/asset-forge/src/recipes/carplay_island.rs`). The glass is computed by the kit (`docs/specs/optics.md`); this file is what it reflects. The cluster uses the kit's analytic studio when the file is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance 16 | 4096x4096 | 1323 KB | blender:liquid_glass::STUDIO via carplay_island (Cycles, 6 faces 4096 px, fov 94°, 256 samples, seed=18301): four soft boxes (key high on the left at radiance 2.3, kick on the right, two fills); horizon ring 0..9°; cyclorama with the ComfyUI cabin plate (comfyui:carplay_island::CABIN through hero::texture::make_panorama: SDXL base 1.0 + refiner when installed, 1408x704, joined across the wrap, 4096x2048, 4x-UltraSharp across the seam and a cubic filter elsewhere, seed=18203, prompt="360 degree panorama of the inside of a dark luxury car cabin at night, black leather seats and dashboard, black headliner, a few small warm amber practical lights, faint city lights far away through tinted glass, low key, cinematic, photographic, wide equirectangular panorama") softened by 28 px, 12% of its colour kept, at radiance 1.5; resampled to octahedral, cleared round the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what the island, the pane and the dials' sapphire reflect (`OpticalGlass` environment, gain 16) |
| `dial_rev_0.png` | sprite, sRGB, straight alpha | 500x500 | 133 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.177, brightest 0.261) |
| `dial_rev_1.png` | sprite, sRGB, straight alpha | 500x500 | 134 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.177, brightest 0.261) |
| `dial_rev_2.png` | sprite, sRGB, straight alpha | 500x500 | 129 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.177, brightest 0.261) |
| `dial_speed_0.png` | sprite, sRGB, straight alpha | 500x500 | 131 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.177, brightest 0.261) |
| `dial_speed_1.png` | sprite, sRGB, straight alpha | 500x500 | 132 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.177, brightest 0.261) |
| `dial_speed_2.png` | sprite, sRGB, straight alpha | 500x500 | 127 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.177, brightest 0.261) |
| `light_speed.png` | sprite, sRGB, straight alpha | 500x500 | 91 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | the scale's own light on the channel's floor and walls, white = 1.10 x the floor's median; the dash multiplies its live light with it |
| `dial_compact_0.png` | sprite, sRGB, straight alpha | 500x500 | 113 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.179, brightest 0.269) |
| `dial_compact_1.png` | sprite, sRGB, straight alpha | 500x500 | 113 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.178, brightest 0.269) |
| `dial_compact_2.png` | sprite, sRGB, straight alpha | 500x500 | 109 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | dial body under one light key (rest, -25 deg, +25 deg), cross-faded by the virtual light (relative luminance: p95 0.178, brightest 0.269) |
| `light_compact.png` | sprite, sRGB, straight alpha | 500x500 | 76 KB | blender:carplay_island::dial (Cycles, 192 samples, seed=18411), box-filtered from the 4x master | MIT (asset-forge) | the scale's own light on the channel's floor and walls, white = 1.10 x the floor's median; the dash multiplies its live light with it |
| `car_0.png` | sprite, sRGB, straight alpha | 146x310 | 45 KB | blender:carplay_island::car (Cycles, 192 samples, seed=18401), box-filtered from the 8x master, exposed for a p95 of 0.192, its mid tones lifted by 0.4 round 0.08 | MIT (asset-forge) | plan-view car under one light key (rest, left, right), cross-faded by the virtual light (relative luminance: p95 0.188, brightest 0.346) |
| `car_1.png` | sprite, sRGB, straight alpha | 146x310 | 44 KB | blender:carplay_island::car (Cycles, 192 samples, seed=18401), box-filtered from the 8x master, exposed for a p95 of 0.192, its mid tones lifted by 0.4 round 0.08 | MIT (asset-forge) | plan-view car under one light key (rest, left, right), cross-faded by the virtual light (relative luminance: p95 0.188, brightest 0.341) |
| `car_2.png` | sprite, sRGB, straight alpha | 146x310 | 45 KB | blender:carplay_island::car (Cycles, 192 samples, seed=18401), box-filtered from the 8x master, exposed for a p95 of 0.192, its mid tones lifted by 0.4 round 0.08 | MIT (asset-forge) | plan-view car under one light key (rest, left, right), cross-faded by the virtual light (relative luminance: p95 0.188, brightest 0.345) |
| `car_brake.png` | sprite, sRGB, straight alpha | 146x310 | 5 KB | blender:carplay_island::car (Cycles, 192 samples, seed=18401), box-filtered from the 8x master | MIT (asset-forge) | the brake lamps alone and the light they throw, added by the brake pedal |

## 4K masters (`D:\FH6\dashes\carplay_island\masters\`)

| File | What it is |
|---|---|
| `cabin_plate_master.png` | the ComfyUI cabin panorama on the Blender cyclorama, sRGB: SDXL's picture enlarged, its seam from the 4x upscale |
| `cabin_plate_base.png` | the picture SDXL drew, before its seam and its upscale (1408 x 704 px, sRGB) |
| `studio_px.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_nx.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_py.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_ny.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_pz.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_nz.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_env_master.png` | `studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture |
| `rev_metal_0.png` | a dial pass of the Blender scene, 16-bit |
| `rev_metal_1.png` | a dial pass of the Blender scene, 16-bit |
| `rev_metal_2.png` | a dial pass of the Blender scene, 16-bit |
| `speed_metal_0.png` | a dial pass of the Blender scene, 16-bit |
| `speed_metal_1.png` | a dial pass of the Blender scene, 16-bit |
| `speed_metal_2.png` | a dial pass of the Blender scene, 16-bit |
| `speed_light.png` | a dial pass of the Blender scene, 16-bit |
| `compact_metal_0.png` | a dial pass of the Blender scene, 16-bit |
| `compact_metal_1.png` | a dial pass of the Blender scene, 16-bit |
| `compact_metal_2.png` | a dial pass of the Blender scene, 16-bit |
| `compact_light.png` | a dial pass of the Blender scene, 16-bit |
| `car_0.png` | a pass of the plan-view car, 16-bit |
| `car_1.png` | a pass of the plan-view car, 16-bit |
| `car_2.png` | a pass of the plan-view car, 16-bit |
| `car_brake.png` | a pass of the plan-view car, 16-bit |
