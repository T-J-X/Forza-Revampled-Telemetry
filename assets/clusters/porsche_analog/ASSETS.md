# PorscheAnalog assets

Built by `cargo run --release -p asset-forge -- build --set porsche_analog` (recipe: `tools/asset-forge/src/recipes/porsche_analog.rs`). The shared ledger (`assets/ASSETS.md`, `assets/assets.json`) carries the same rows. Both files are luminance maps over true black, added (never alpha-blended) by the cluster, and each has a procedural fallback when it is missing.

| File | Tool | Recipe + seed | Size | Used for | Fallback |
|---|---|---|---|---|---|
| `sunray_face.png` | Blender 5.3 Cycles | `porsche_analog::SUNRAY_FACE` (black-anodised metal, radial brushing as an anisotropic BSDF on a radial tangent, angular micro-striations in the roughness, 900-scale grain bump, one softbox key at the tokens' rest light), seed 7301, 256 samples, denoised | 2048² | Added over the tach face at ≤ 12% on screen, rotated by (light − rest) so the sunray flash swings with lateral G | `sunburst()`: two ±9° conic wedges with 24 striations |
| `sapphire_reflection.png` | ComfyUI (SDXL base 1.0 + 4x-UltraSharp) | `workflows/sdxl_plate.json`, seed 7303, 32 steps, cfg 6.5, prompt in the recipe; post: blacks < 3% crushed, 99.9th-percentile normalised, γ 2.2, disc mask, 1024² | 1024² | Added inside the R 96 sapphire hub lens at ≤ 10%, turning with the light: the dome reflects a studio, not a flat grey | the lens's fresnel ramp and 18/255 crescents only |

Licences: the Blender render is MIT (asset-forge); the SDXL output is CreativeML Open RAIL++-M (SDXL), MIT for the recipe.
