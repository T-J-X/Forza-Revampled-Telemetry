# AbyssalShearBloom assets

Built by `cargo run --release -p asset-forge -- --lane local --masters abyssal_shear_bloom build --set abyssal_shear_bloom` (recipe `tools/asset-forge/src/recipes/abyssal_shear_bloom.rs`).

| File | Size | Bytes | Generator | Licence | Used for |
|---|---|---|---|---|---|
| `plankton_grain_luma.png` | 1024x1024 | 597294 | comfyui:sdxl (seed 66047, seam pass, 4x-UltraSharp; master 4096 px) | CreativeML Open RAIL++-M output (SDXL); upscaler 4x-UltraSharp, non-commercial (kept, TJX 2026-12-09); MIT (asset-forge) | plankton sparks: modulates the shear emission at <= 3 % luminance; never draws the figure |
| `walls_0.png` | 1440x560 | 72851 | blender:hero (abyssal_shear_bloom::walls, Cycles 256 samples, key 0: azimuth -135°; grade knee 0.12 ceiling 0.32; seed-free) | MIT (asset-forge) | smoked-glass wall of the tentacle and cell (static; knee to 0.32) |
| `walls_1.png` | 1440x560 | 75879 | blender:hero (abyssal_shear_bloom::walls, Cycles 256 samples, key 1: azimuth -160°; grade knee 0.12 ceiling 0.32; seed-free) | MIT (asset-forge) | smoked-glass wall of the tentacle and cell (static; knee to 0.32) |
| `walls_2.png` | 1440x560 | 73284 | blender:hero (abyssal_shear_bloom::walls, Cycles 256 samples, key 2: azimuth -110°; grade knee 0.12 ceiling 0.32; seed-free) | MIT (asset-forge) | smoked-glass wall of the tentacle and cell (static; knee to 0.32) |
| `walls_lit_0.png` | 1440x560 | 91045 | blender:hero (abyssal_shear_bloom::walls_lit, Cycles 256 samples, key 0: azimuth -135°; live light, ungraded; seed-free) | MIT (asset-forge) | the wall carrying the shear layer's light; revealed by the dash up to the rpm front |
| `photophore_0.png` | 48x48 | 2082 | blender:hero (abyssal_shear_bloom::photophore, Cycles 256 samples, key 0: azimuth -135°; grade knee 0.12 ceiling 0.32; seed-free) | MIT (asset-forge) | pole photophore, unlit: clear lens, silvered cup, pigment collar (static) |
| `photophore_1.png` | 48x48 | 2049 | blender:hero (abyssal_shear_bloom::photophore, Cycles 256 samples, key 1: azimuth -160°; grade knee 0.12 ceiling 0.32; seed-free) | MIT (asset-forge) | pole photophore, unlit: clear lens, silvered cup, pigment collar (static) |
| `photophore_2.png` | 48x48 | 2034 | blender:hero (abyssal_shear_bloom::photophore, Cycles 256 samples, key 2: azimuth -110°; grade knee 0.12 ceiling 0.32; seed-free) | MIT (asset-forge) | pole photophore, unlit: clear lens, silvered cup, pigment collar (static) |
| `photophore_lit_0.png` | 48x48 | 1717 | blender:hero (abyssal_shear_bloom::photophore_lit, Cycles 256 samples, key 0: azimuth -135°; live light, ungraded; seed-free) | MIT (asset-forge) | pole photophore, lit: the limiter strobe's body (24 x 30 px) |

8 preview(s) written beside the masters.
