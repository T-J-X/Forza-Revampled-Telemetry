# WindshieldHud assets

Built by `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud` (recipe `tools/asset-forge/src/recipes/windshield_hud.rs`), to the target board P3T2 (Penpot `07 · WindshieldHud`, `P3T2_combiner_p3_target_v2`).

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `combiner_plate_l.png` | RGBA, sRGB, straight alpha (alpha tightened to the premultiplied peak) | 3600x1400 | 1498 KB | blender:windshield_hud::PLATE (Cycles, 384 samples, seed=18403), streak at -0.233 of the frame width; peak relative luminance 0.186, p95 0.0093, face median 0.0000 | MIT (asset-forge) | the combiner blade of the dash, G-swing key (lateral G left) |
| `combiner_plate.png` | RGBA, sRGB, straight alpha (alpha tightened to the premultiplied peak) | 3600x1400 | 1505 KB | blender:windshield_hud::PLATE (Cycles, 384 samples, seed=18403), streak at +0.000 of the frame width; peak relative luminance 0.189, p95 0.0093, face median 0.0000 | MIT (asset-forge) | the combiner blade of the dash, G-swing key (centre) |
| `combiner_plate_r.png` | RGBA, sRGB, straight alpha (alpha tightened to the premultiplied peak) | 3600x1400 | 1552 KB | blender:windshield_hud::PLATE (Cycles, 384 samples, seed=18403), streak at +0.233 of the frame width; peak relative luminance 0.182, p95 0.0094, face median 0.0000 | MIT (asset-forge) | the combiner blade of the dash, G-swing key (lateral G right) |

The blade: 1.8 m wide at the top corners, top edge on the rev crown's arc (rise 0.085 m), sides tapered 0.124 m each to the column gap, no mount; clear glass n 1.52, Abbe 18 (stylised, so the rim's dispersion shows), 10 mm thick with a 0.35 wedge, rim bevel 3.5 mm in 5 segments; thin film 420 nm (n 1.38) in a 0.07 m band along the top edge; eye 1.5 m; two strip lights 1 m behind the eye (radiance 2.6 broad, 3.4 thin), a sky band (1.6) only the top of the face mirrors, a light over the top rim (3) and side lights (1.2); world black, Cycles transparent glass. The edge light at the shift and limiter, the crown ghost and the etched fiducials are live layers of the dash, not in these files.

## 4K masters (`D:\FH6\dashes\windshield_hud\masters\`)

| File | What it is |
|---|---|
| `combiner_plate_l_master.png`, `combiner_plate_master.png`, `combiner_plate_r_master.png` | the Cycles renders, 16-bit RGBA, before the alpha pass |
