# SynthwaveOutrun assets

Built by `cargo run --release -p asset-forge -- --masters synthwave_outrun build --set synthwave_outrun` (recipe `tools/asset-forge/src/recipes/synthwave_outrun.rs`). Board positions: housing top-left (1200, 1515), tube top-left (1220, 1535). The dash draws a procedural fallback for each when the file is missing.

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `crt_mask.png` | multiplier tile, tileable | 12x12 | 108 B | computed: synthwave_outrun::mask_tile (board R3 slot and scan patterns) | MIT (asset-forge) | the tube's slot mask and scanlines |
| `crt_bezel_l160.png` | colour | 2904x1144 | 662 KB | blender:synthwave_outrun::PART kind=bezel size=1440x560 margin=6 scale=2 samples=128 seed=3101 | MIT (asset-forge) | the housing; the two lights blend by lateral G |
| `crt_bezel_l110.png` | colour | 2904x1144 | 646 KB | blender:synthwave_outrun::PART kind=bezel size=1440x560 margin=6 scale=2 samples=128 seed=3101 | MIT (asset-forge) | the housing; the two lights blend by lateral G |
| `crt_glass.png` | colour | 2800x1040 | 282 KB | blender:synthwave_outrun::PART kind=glass size=1400x520 margin=0 scale=2 samples=128 seed=3101 | MIT (asset-forge) | the faceplate's reflection, added over the scene |
