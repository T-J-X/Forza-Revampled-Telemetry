# CymaticResonanceField: ComfyUI sand macro, 1:1 vet (KPR8)

2026-12-16, recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`, prompt `SAND_PROMPT`, seeds 280201 (a) and 280202 (b).

## Round 1: `texture::make_texture` (seam pass + 4x-UltraSharp to 4096): rejected, both

| Check | a | b |
|---|---|---|
| Seam pass | no: a blurred band along the centre cross, plain in the whole-tile preview | no: the same band |
| Grain at 1:1 (centre 1024 crop) | no: hatched "venetian blind" stripes and smeared blobs the upscaler invented | no: the same |
| Greyscale as asked | no: blue and pink tints | no: blue and pink tints |

Evidence: `vet_previews.png`, `vet_a_centre_1to1.png`, `vet_b_centre_1to1.png`, `vet_a_corner_1to1.png`, `vet_b_corner_1to1.png`. Files `cymatic_resonance_field_sand_macro_{a,b}.png` (4096) are kept here as the rejected round.

## Round 2: SDXL's own 1024 base, no seam pass, no upscale

The raw bases of round 1 (ComfyUI `output\hero_cymatic_resonance_field_sand_macro_{a,b}_00001_.png`) are clean at 1:1 (`vet_raw.png`): even, distinct grains, small glints, no stripes. b is picked (a carries dark specks of dirt). The cluster needs no tiling and no more than its 896 px sand map, so the recipe now keeps the 1024 base as the master (a listed departure from "every asset 4K") and writes `sand_macro.png` at 896 px, greyscale luminance. Round 2 regenerates the bases through the recipe (`*_base1024.png`); its vet follows here when they land.

### Round 2 result (2026-12-16)
`cymatic_resonance_field_sand_macro_{a,b}_base1024.png` regenerated through the recipe (SDXL base + refiner 0.8, nothing after). 1:1 (`vet2_sheet.png`): both clean, with even distinct grains, small glints and no stripes, tints or seam cross. **b picked**: a has dark specks of dirt. Runtime `assets/clusters/cymatic_resonance_field/sand_macro.png`: 896x896, greyscale luminance (sRGB), p5 0.18 / median 0.27 / p95 0.36 relative luminance, neutral (chroma 0). The cluster uses it only for each computed grain's brightness; it places no grain and is never tiled.
