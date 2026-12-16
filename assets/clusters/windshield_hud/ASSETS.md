# WindshieldHud assets

Built by `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud` (recipe `tools/asset-forge/src/recipes/windshield_hud.rs`).

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `combiner_plate.png` | RGBA, sRGB, premultiplied by the render | 3600x1400 | 2348 KB | blender:windshield_hud::PLATE (Cycles, 256 samples, seed=18401): a 1.8 x 0.7 m clear pane, 6 mm thick, n 1.52, tilted 28° away from the viewer, a 0.6 wedge, coating tint [0.92, 1.0, 0.94], perspective camera 1.5 m from the pane, world = sky-to-road gradient (sky radiance 4.8); peak relative luminance 0.190, under the 0.2 static ceiling | MIT (asset-forge) | the combiner glass of the dash: Fresnel rise to the top and bottom edges, a soft off-axis sky/road reflection gradient, a wedge double image on the bevel, under the instrument layer |

## 4K masters (`D:\FH6\dashes\windshield_hud\masters\`)

| File | What it is |
|---|---|
| `combiner_plate_master.png` | the Cycles render, 16-bit RGBA |
