# GtrNismoMfd assets

Built by `cargo run --release -p asset-forge -- --masters gtr_nismo_mfd build --set gtr_nismo_mfd` (recipe `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`). Each part is centred on its board position (tach 1845,1810; pod 2180,1655; MFM 1212,1640 top-left). The dash draws a procedural fallback when a file is missing.

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `tach_ring_l160.png` | colour | 944x944 | 275 KB | blender:gtr_nismo_mfd::PART kind=tach size=460x460 rim=26 margin=6 scale=2 samples=128 seed=3301 | MIT (asset-forge) | tach_ring; the two lights blend by lateral G |
| `tach_ring_l110.png` | colour | 944x944 | 266 KB | blender:gtr_nismo_mfd::PART kind=tach size=460x460 rim=26 margin=6 scale=2 samples=128 seed=3301 | MIT (asset-forge) | tach_ring; the two lights blend by lateral G |
| `pod_ring_l160.png` | colour | 496x496 | 99 KB | blender:gtr_nismo_mfd::PART kind=pod size=236x236 rim=20 margin=6 scale=2 samples=128 seed=3301 | MIT (asset-forge) | pod_ring; the two lights blend by lateral G |
| `pod_ring_l110.png` | colour | 496x496 | 96 KB | blender:gtr_nismo_mfd::PART kind=pod size=236x236 rim=20 margin=6 scale=2 samples=128 seed=3301 | MIT (asset-forge) | pod_ring; the two lights blend by lateral G |
| `mfm_bezel_l160.png` | colour | 784x744 | 165 KB | blender:gtr_nismo_mfd::PART kind=mfm size=380x360 rim=0 margin=6 scale=2 samples=128 seed=3301 | MIT (asset-forge) | mfm_bezel; the two lights blend by lateral G |
| `mfm_bezel_l110.png` | colour | 784x744 | 172 KB | blender:gtr_nismo_mfd::PART kind=mfm size=380x360 rim=0 margin=6 scale=2 samples=128 seed=3301 | MIT (asset-forge) | mfm_bezel; the two lights blend by lateral G |
