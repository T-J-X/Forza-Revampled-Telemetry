# LiquidMorph assets

Built by `cargo run --release -p asset-forge -- --masters liquid_morph build --set liquid_morph` (recipe `tools/asset-forge/src/recipes/liquid_morph.rs`). The drops are computed by the kit (`docs/specs/optics.md`); these files are what they reflect. The cluster uses the kit's analytic studio when a file is missing.

## Runtime files (in git)

None yet: the plate is baked into the studio environment by the Blender step.

## Generated masters

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `studio_plate_master.png` | studio panorama, seamless left to right | 4096x2048 | 5690 KB | comfyui:liquid_morph::studio_plate (SDXL base 1.0 + refiner when installed, 1408x704, dpmpp_2m karras 32 steps cfg 6, seam column repainted at denoise 0.55, 4x-UltraSharp) seed=24203 prompt="360 degree panorama of the inside of a large dark art gallery at night, black painted walls, polished black floor, a few small soft white lights far away, almost everything in deep shadow, low key, cinematic, photographic, wide equirectangular panorama" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the picture on the cyclorama of the Blender studio: the few soft lights the drops' rims mirror |

## Where the masters are

| File | State |
|---|---|
| `studio_plate_master.png` | copied to the masters folder's `comfyui/` |
| `studio_plate_preview.png` | copied to the masters folder's `comfyui/` |
