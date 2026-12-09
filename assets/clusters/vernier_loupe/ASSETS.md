# VernierLoupe assets

Built on the local card by `cargo run --release -p asset-forge -- build --set vernier_loupe` (Runpod closed on 2026-12-08) (recipe `tools/asset-forge/src/recipes/vernier_loupe.rs`, studio helpers `tools/asset-forge/src/hero/studio.rs`). The glass is computed by the kit (`docs/specs/optics.md`); this file is what it reflects. Without it the cluster uses the kit's analytic studio plus `OpticalGlass::ring` for the ring lamp.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `loupe_studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance 16 | 4096x4096 | 1594 KB | blender:vernier_loupe (the family bpy `liquid_glass::STUDIO`, Cycles, 6 faces 4096 px, fov 94°, 256 samples, seed=31301): key strip 74x9° radiance 8, far strip 105x7° radiance 4.7, horizon ring 0..4°, jeweller's ring lamp of 48 panels at 14° elevation, 1.5° wide, peak radiance [1.3, 1.2, 1.05] towards the key (-135°), falling as cos^2 of the azimuth from it to 0.08 of the peak (a lit arc, not a drawn circle); cyclorama with the ComfyUI optics bench panorama (comfyui:vernier_loupe_plate, SDXL base 1.0 + refiner when installed, 1408x704, dpmpp_2m karras 32 steps cfg 6, seam repainted at denoise 0.55, 4x-UltraSharp, 4096x2048, seed=31019, prompt "360 degree panorama of the inside of a dark precision optics laboratory at night, matte black velvet walls, a long black workbench in deep shadow, a single small warm lamp far away, faint cool light from a distant doorway, thin haze, polished black floor with faint reflections, low key, dark unlit ceiling, cinematic, photographic, wide equirectangular panorama", softened 3 px) at radiance 0.3; resampled to octahedral, black within 44° of the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what the loupe, the gear lens, the pods and the G-lens reflect (`OpticalGlass` environment, gain 16): the family's two strips and this dash's ring-lamp arc inside every round rim, brightest towards the key |

## 1:1 vetting (seed 31019, 2026-11-30)

- Plate, `visual-review crop` at 1x and 2x: the wrap shows no seam; the centre (u = 0.5) shows a straight vertical break in the floor tones and the bright bottom band (plate x 2048, y 1340 to 2048; found by the closing audit, 2026-12-01: the seam repaint does not reach the floor; at radiance 0.12 behind a 6 px soften it was not seen in the renders, and a wider repaint mask is a recipe follow-up); the old sign region and both bench walls carry no readable lettering, sign or placard (SDXL leaves glyph-like box textures on the benches, unreadable at 1:1, and the map shows the plate at radiance 0.12 behind a 6 px soften). The ceiling panels stay bright in the plate itself; at 0.12 they read as dim reflections only.
- Environment map: no seam at the octahedral folds; the ring lamp is one closed even circle at radiance [1.3, 1.2, 1.05]; black within 44° of the viewer.
- Not recorded by the build: whether the SDXL refiner was installed on the pod (the job uses it when present), and a tile seam score (`studio::panorama` prints none).
- Regenerated on the local card on 2026-12-08 (Runpod closed): the same seed gives the same picture, mean dE 0.81 against the cloud plate with 4.5% of pixels over dE 3, so the look above holds; the lamp is 1.5° wide and falls off away from the key.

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
