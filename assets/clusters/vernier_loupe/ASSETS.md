# VernierLoupe assets

Built on the local card by `cargo run --release -p asset-forge -- build --set vernier_loupe` (Runpod closed on 2026-12-08) (recipe `tools/asset-forge/src/recipes/vernier_loupe.rs`, studio helpers `tools/asset-forge/src/hero/studio.rs`). The glass is computed by the kit (`docs/specs/optics.md`); this file is what it reflects. Without it the cluster uses the kit's analytic studio plus `OpticalGlass::ring` for the ring lamp.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `loupe_studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance 16 | 4096x4096 | 1308 KB | blender:vernier_loupe (the family bpy `liquid_glass::STUDIO`, Cycles, 6 faces 4096 px, fov 94°, 256 samples, seed=31301): key strip 74x9° radiance 8, far strip 105x7° radiance 4.7, horizon ring 0..4°, jeweller's ring lamp of 48 panels at 14° elevation, 1.5° wide, peak radiance [1.3, 1.2, 1.05] towards the key (-135°), falling as cos^2 of the azimuth from it to 0.08 of the peak (a lit arc, not a drawn circle); cyclorama with the ComfyUI optics bench panorama (comfyui:vernier_loupe_plate, SDXL base 1.0 + refiner when installed, 1408x704, dpmpp_2m karras 32 steps cfg 6, seam repainted at denoise 0.75 over 0.12 of the width each side, 4x-UltraSharp, 4096x2048, seed=31019, prompt "360 degree panorama of the inside of a dark precision optics laboratory at night, matte black velvet walls, a long black workbench in deep shadow, a single small warm lamp far away, faint cool light from a distant doorway, thin haze, polished black floor with faint reflections, low key, dark unlit ceiling, cinematic, photographic, wide equirectangular panorama", softened 3 px, its ceiling faded to black from 0.46 to 0.38 of the height and its floor from 0.84 to 0.92) at radiance 0.3; resampled to octahedral, black within 44° of the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what the loupe, the gear lens, the pods and the G-lens reflect (`OpticalGlass` environment, gain 16): the family's two strips and this dash's ring-lamp arc inside every round rim, brightest towards the key |

## 1:1 vetting (seed 31019; plate rebuilt on the local card 2026-12-15, the panel's KPR8 and item 48)

- Plate after the ceiling and floor fade (`*_soft_dark.png`, `visual-review crop` at 1x: `review\thread\fix3_2026-12-15\plate2_*_1to1.png` on the FH6 drive): black above 0.38 and below 0.92 of the height; the SDXL ceiling panels (0.30 to 0.38) and the white floor wedge (0.92 to 0.96) are gone. A first pass with the fade at 0.30 / 0.96 left the panels at about half their light and was rejected at 1:1.
- The room between 0.38 and 0.92: dark benches and shelving, the lit doorway the prompt asks for (left, plate x 500 to 620), two small monitor screens near the centre (x 2410 to 2560, y 980 to 1070), unreadable box textures on the benches (no readable lettering, sign or placard); the 4x-UltraSharp hatch is under the 3 px soften at 1:1.
- The centre (u = 0.5) shows no straight break in the floor at 1:1 any more (the closing audit's break of 2026-12-01 lay in the bottom band, now black).
- Environment map: no seam at the octahedral folds; the ring lamp is one closed arc at radiance [1.3, 1.2, 1.05], 1.5° wide, falling off away from the key; black within 44° of the viewer.
- Not recorded by the build: a tile seam score (`studio::panorama` prints none).

## 4K masters (the FH6 drive `FH6\dashes\vernier_loupe\masters\`, or the Google Drive folder `FH6 WheelDash v2 - 4K Masters/vernier_loupe/` without it)

| File | What it is |
|---|---|
| `optics_bench_plate_master.png` | the ComfyUI optics bench panorama on the Blender cyclorama (sRGB, 4096 x 2048) |
| `loupe_studio_px.exr` | one cube face of the Blender loupe studio, 32-bit float EXR, scene-linear radiance |
| `loupe_studio_nx.exr` | one cube face of the Blender loupe studio, 32-bit float EXR, scene-linear radiance |
| `loupe_studio_py.exr` | one cube face of the Blender loupe studio, 32-bit float EXR, scene-linear radiance |
| `loupe_studio_ny.exr` | one cube face of the Blender loupe studio, 32-bit float EXR, scene-linear radiance |
| `loupe_studio_pz.exr` | one cube face of the Blender loupe studio, 32-bit float EXR, scene-linear radiance |
| `loupe_studio_nz.exr` | one cube face of the Blender loupe studio, 32-bit float EXR, scene-linear radiance |
| `loupe_studio_env_master.png` | `loupe_studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture |
