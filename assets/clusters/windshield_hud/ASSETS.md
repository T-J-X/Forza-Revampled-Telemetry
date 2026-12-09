# WindshieldHud assets

Built by `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud` (recipe `tools/asset-forge/src/recipes/windshield_hud.rs`).

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `combiner_plate.png` | RGBA, sRGB, premultiplied by the render | 3600x1400 | 1410 KB | blender:windshield_hud::PLATE (Cycles, 256 samples, seed=18401): a 1.8 x 0.7 m clear pane, 12 mm thick, n 1.52, tilted 28° away from the viewer, one 2.4 x 0.45 m strip light (radiance 1.2) 0.9 m above it, orthographic camera, black world; peak relative luminance 0.013, under the 0.2 static ceiling | MIT (asset-forge) | the combiner glass of the dash: one Fresnel sheen band, the bevelled top edge and a ghost second-surface edge, under the instrument layer |

## 4K masters (`D:\FH6\dashes\windshield_hud\masters\`)

| File | What it is |
|---|---|
| `combiner_plate_master.png` | the Cycles render, 16-bit RGBA |
