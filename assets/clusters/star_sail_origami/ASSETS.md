# StarSailOrigami assets

Built by `cargo run --release -p asset-forge -- --masters <dir> build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`). The Blender asset is the pre-build kit swatch `brushed_film_hairline`.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `film_crinkle_shade.png` | slope shade, 8-bit sRGB grey, linear mean 0.55, ceiling 1.0, seamless | 2048x2048 | 1860 KB | procedural:star_sail_origami::crinkle_height (4096 px master, toroidal Voronoi facets with tilt fading to the creases, periodic-noise warp; octaves 7 cells w0.55 warp0.35 crease0.5; 18 cells w0.6 warp0.3 crease0.42; 44 cells w0.4 warp0.25 crease0.36; 104 cells w0.18 warp0.2 crease0.3; seed=700203), box-resampled, 3x3 pre-blur, soft knee at p1..p99 (tanh), shaded by slope from the rest light (star_sail_origami::shade) | MIT (asset-forge, computed) | Multiplied over each Miura facet filled at tone / 0.55 (RESEARCH.md section 8 LIBRARY GAP; Asset check Check 1 condition) |

## 4K masters (`D:\FH6\dashes\star_sail_origami\masters\film_crinkle_v3\`)

| File | What it is |
|---|---|
| `film_crinkle_height_master.png` | the 4096 px height, 16-bit grey |
| `film_crinkle_lit_master.png` | the height lit as aluminium from azimuth -135 deg, elevation 45 deg (vetting only, sRGB) |
| `crop_1to1_centre.png` | a 1024 px 1:1 crop of the lit master |

`film_crinkle_v3c\` holds `film_crinkle_shade_master.png` (the 4096 px shade, sRGB) and its 1024 px 1:1 `crop_1to1_centre.png`.
