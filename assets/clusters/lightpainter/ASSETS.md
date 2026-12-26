# Lightpainter assets

Built by `cargo run --release -p asset-forge -- --masters lightpainter build --set lightpainter` (recipe `tools/asset-forge/src/recipes/lightpainter.rs`). Without the files the cluster draws a plain procedural road and viewfinder.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `road.ktx2`, places in `road_atlas.json` | road surface, verge, guard stones and lamp light, 158 cells (sRGB, premultiplied, one level) | 2048x1875 | 3548 KB | comfyui:lightpainter pictures (SDXL base 1.0 and refiner, 1024 px, dpmpp_2m karras 30 steps cfg 6.0, no seam pass and no upscale) seeds asphalt [71207, 71219], wear [75101, 75107, 75119], rubble [72201, 72219]; calc:lightpainter::ground, masonry, cells; blender:lightpainter_stones (Cycles 96 samples, ortho from the road and from behind) | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the lit road: the light is laid under and over these cells live, nothing of it is baked in |
| `viewfinder.ktx2`, places in `viewfinder.json` | exposure scale as the focus ring of a lens with its steel index, and four corner brackets in black titanium, three layouts, three light keys (sRGB, premultiplied) | 2048x700 | 1453 KB | blender:hero (lightpainter::viewfinder, Cycles 256 samples, 2 px per 4K px, -3 stops, knee .12 to .35) seed=0; cockpit key -135°: p95 0.064, peak 0.345; cockpit key -160°: p95 0.068, peak 0.345; cockpit key -110°: p95 0.057, peak 0.345; cockpit exposure × 1.00; hood key -135°: p95 0.063, peak 0.345; hood key -160°: p95 0.064, peak 0.345; hood key -110°: p95 0.059, peak 0.344; hood exposure × 1.00; compact key -135°: p95 0.076, peak 0.345; compact key -160°: p95 0.078, peak 0.345; compact key -110°: p95 0.074, peak 0.345; compact exposure × 1.00 | MIT (asset-forge) | the still metal round the live light |
| `star18_256.png` | eighteen-ray lens star, luminance = alpha (linear, peak 1) | 256x256 | 5 KB | calc:lightpainter::star (|FFT|² of a 9-sided opening, averaged over 16 wavelengths ± 0.3, shown at intensity^0.3, faded out at the edge) seed=0 | MIT (asset-forge) | the star on the lamps |

## Masters (`D:\FH6\dashes\lightpainter\masters\`)

| Master | What it is |
|---|---|
| `pictures_asphalt_71207.png` | ComfyUI picture of the asphalt (SDXL base and refiner, plain 1024 px) |
| `pictures_asphalt_71219.png` | ComfyUI picture of the asphalt (SDXL base and refiner, plain 1024 px) |
| `pictures_wear_75101.png` | ComfyUI picture of the wear (SDXL base and refiner, plain 1024 px) |
| `pictures_wear_75107.png` | ComfyUI picture of the wear (SDXL base and refiner, plain 1024 px) |
| `pictures_wear_75119.png` | ComfyUI picture of the wear (SDXL base and refiner, plain 1024 px) |
| `pictures_rubble_72201.png` | ComfyUI picture of the rubble (SDXL base and refiner, plain 1024 px) |
| `pictures_rubble_72219.png` | ComfyUI picture of the rubble (SDXL base and refiner, plain 1024 px) |
| `road_0.png` | 80 m of asphalt, 5.26 m wide, raked by the lamps: the share of the light it keeps |
| `road_1.png` | 80 m of asphalt, 7.54 m wide, raked by the lamps: the share of the light it keeps |
| `road_2.png` | 80 m of asphalt, 10.8 m wide, raked by the lamps: the share of the light it keeps |
| `verge.png` | 80 m of verge, premultiplied, linear |
| `stones_in.png` | 80 m of guard stones, in view, in four strips of 4096 px, premultiplied, linear |
| `stones_hot.png` | 80 m of guard stones, hot view, in four strips of 4096 px, premultiplied, linear |
| `stones_out.png` | 80 m of guard stones, out view, in four strips of 4096 px, premultiplied, linear |
| `road_atlas.png` | the road's texture as a picture |
| `viewfinder_cockpit_beauty_0.png` | cockpit viewfinder, key -135°, 2 px per 4K px |
| `viewfinder_cockpit_beauty_1.png` | cockpit viewfinder, key -160°, 2 px per 4K px |
| `viewfinder_cockpit_beauty_2.png` | cockpit viewfinder, key -110°, 2 px per 4K px |
| `viewfinder_hood_beauty_0.png` | hood viewfinder, key -135°, 2 px per 4K px |
| `viewfinder_hood_beauty_1.png` | hood viewfinder, key -160°, 2 px per 4K px |
| `viewfinder_hood_beauty_2.png` | hood viewfinder, key -110°, 2 px per 4K px |
| `viewfinder_compact_beauty_0.png` | compact viewfinder, key -135°, 2 px per 4K px |
| `viewfinder_compact_beauty_1.png` | compact viewfinder, key -160°, 2 px per 4K px |
| `viewfinder_compact_beauty_2.png` | compact viewfinder, key -110°, 2 px per 4K px |
| `star18_512.png` | eighteen-ray lens star, 512 px (16-bit) |
