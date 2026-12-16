# StarSailOrigami assets

Built by `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`). The Blender asset is the pre-build kit swatch `brushed_film_hairline`.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `film_crinkle_shade.png` | diffuse, 8-bit sRGB grey, linear mean 0.55, sd 0.075, seamless | 2048x2048 | 527 KB | procedural:star_sail_origami v4 (388 fold tents: long directional folds, radial wrinkles from 3 tension points, a mid crease network; built and shaded at 4096 px, box-downsampled; seed=700204), n.l from the rest light | MIT (asset-forge, computed) | Multiplied over each Miura facet filled at tone / 0.55 |
| `film_crinkle_spec.png` | specular, 8-bit sRGB grey, (n.h)^80 from the rest light, seamless | 2048x2048 | 576 KB | procedural:star_sail_origami v4 (388 fold tents: long directional folds, radial wrinkles from 3 tension points, a mid crease network; built and shaded at 4096 px, box-downsampled; seed=700204) | MIT (asset-forge, computed) | Added over each facet with a gain that keeps it at 0.35 or under (the crease glints) |

## 4K masters (`D:\FH6\dashes\star_sail_origami\masters\film_crinkle_v4\`)

| File | What it is |
|---|---|
| `film_crinkle_height_master.png` | the 4096 px height, 16-bit grey, normalised |
| `film_crinkle_shade_master.png` | the 4096 px diffuse, sRGB |
| `film_crinkle_spec_master.png` | the 4096 px specular, sRGB |

Retired: `film_crinkle_v1`, `_v2` (SDXL, failed at 1:1), `v3` and `v3b`/`v3c` (Voronoi; v3c sent back at stage 4 as plaster).
