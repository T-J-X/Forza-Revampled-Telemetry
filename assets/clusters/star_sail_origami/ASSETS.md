# StarSailOrigami assets

Built by `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`). The Blender asset is the pre-build kit swatch `brushed_film_hairline`.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `film_crinkle_height.png` | height, 16-bit grey, linear, seamless | 2048x2048 | 6083 KB | comfyui:star_sail_origami::film_crinkle_height (hero::texture seamless tile: SDXL txt2img, half-offset seam repaint, 4x upscale to 4096, seed=700202, prompt="orthographic top-down scan of a flat sheet of crinkled ultra thin aluminised polyimide solar sail film, fine dense random micro crinkles and small sharp creases, uniform mid grey, relief only, flat top-down view, even diffuse light, seamless tileable texture, material scan"), luminance as height, resampled | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the facets' fine crinkle under the Lambert fill and the glint (RESEARCH.md section 8 LIBRARY GAP) |

## 4K masters (`D:\FH6\dashes\star_sail_origami\masters\film_crinkle_v2\`)

| File | What it is |
|---|---|
| `film_crinkle_height_master.png` | the 4096 px height, 16-bit grey |
| `film_crinkle_sdxl_master.png` | the seamless SDXL tile as generated, sRGB |
