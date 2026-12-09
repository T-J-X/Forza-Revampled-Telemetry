# CarplayIsland assets

Built by `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island` (recipe `tools/asset-forge/src/recipes/carplay_island.rs`). The glass is computed by the kit (`docs/specs/optics.md`); this file is what it reflects. The cluster uses the kit's analytic studio when the file is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance 16 | 4096x4096 | 1029 KB | blender:liquid_glass::STUDIO via carplay_island (Cycles, 6 faces 4096 px, fov 94°, 256 samples, seed=18301): one key strip 116x7° at 53° above the view axis, radiance 8; horizon ring 0..9° (lobe to the key); cyclorama with the ComfyUI cabin plate (comfyui:carplay_island::cabin_plate, SDXL base 1.0 + refiner when installed, 1408x704, 32 steps, seam band ±12% repainted at denoise 0.85, 4x-UltraSharp, 4096x2048, seed=18203, prompt="360 degree panorama of the inside of a dark luxury car cabin at night, black leather seats and dashboard, black headliner, a few small warm amber practical lights, faint city lights far away through tinted glass, low key, cinematic, photographic, wide equirectangular panorama") softened and at radiance 0.3; resampled to octahedral, cleared round the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what the island, the cards and the dials' glass reflect (`OpticalGlass` environment, gain 16): the island's top rim mirrors the key strip as one line at every width |

## 4K masters (`D:\FH6\dashes\carplay_island\masters\`)

| File | What it is |
|---|---|
| `cabin_plate_master.png` | the ComfyUI cabin panorama on the Blender cyclorama, sRGB |
| `studio_px.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_nx.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_py.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_ny.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_pz.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_nz.exr` | one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance |
| `studio_env_master.png` | `studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture |
