# VisionPetals assets

Built by `cargo run --release -p asset-forge -- build --set vision_petals` (recipe `tools/asset-forge/src/recipes/vision_petals.rs`). The petals are computed by the kit (`docs/specs/optics.md`); this file is what their rims mirror. Without it the cluster uses the kit's analytic studio, which has the same lights in the same places.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: baked into `studio_env.png`) | dusk panorama, seamless left to right | 4096x2048 | 5708 KB (master) | comfyui:vision_petals::dusk_plate (SDXL base 1.0 + refiner when installed, 1408x704, 32 steps, seam column repainted at denoise 0.55, 4x-UltraSharp) seed=51203 prompt="360 degree equirectangular panorama of a calm still lake at deep blue dusk, low dark hills on the far shore, the last faint warm glow along the horizon, soft high clouds, the water a dark mirror of the sky, very dark and quiet, minimal, long exposure photograph, wide equirectangular panorama" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the picture on the cyclorama of the Blender studio: the dusk horizon and its mirror in the lake, seen as faint second reflections in every petal rim. Master `dusk_plate_master.png` |
| `studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance 16 | 4096x4096 | 1278 KB | blender:liquid_glass::STUDIO with this dash's lights (Cycles, 6 faces 4096 px, fov 94°, 256 samples, seed=51301): horizon ring 0..9° (radiance 0.9 plus a warm lobe towards the key and a cool one opposite), key strip 74x9° radiance (8.4, 7.9, 7.3), far strip 105x7° radiance (3.9, 4.6, 5.6), cyclorama with the ComfyUI dusk plate (softened by a 6 px Gaussian) at radiance 0.35; resampled to octahedral, cleared within 44° of the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what every petal, bead and lens reflects (`OpticalGlass` environment, gain 16). Masters `studio_env_master.png` (the same picture, 16-bit linear) and the cube faces `studio_px.exr` .. `studio_nz.exr` |

## 4K masters (FH6 drive, `FH6\dashes\vision_petals\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters/vision_petals/` when the drive is absent)

| File | What it is |
|---|---|
| `dusk_plate_master.png` | the ComfyUI dusk panorama on the Blender cyclorama |
| `studio_px.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_nx.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_py.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_ny.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_pz.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_nz.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_env_master.png` | `studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture |
