# Gt7CockpitPro pre-built assets

Made before the dash thread by `cargo run --release -p asset-forge -- --lane cloud prebuild gt7_cockpit_pro` (kit in `tools/asset-forge/src/prebuild/kits.rs`). These are layout-independent: the 4K masters are in the Drive folder `FH6 WheelDash v2 - 4K Masters/gt7_cockpit_pro/prebuild/`, and `manifest.json` lists every file. Sprites are also here at 1:1 in `sprites/`, and computed maps (environment, matcaps, look-up tables) at their runtime size in `computed/`. Textures and swatches have no runtime copy yet: the dash's own recipe downsizes the master it picks to the size its Penpot layout needs.

Shares Gt7HoodPro's materials; only the layout-independent arch lens and carrier texture are pre-built.

| Name | Kind | Size | Master (Drive) | Use | Generator |
|---|---|---|---|---|---|
| `antiglare_micro_matrix` | texture (ComfyUI, seamless, sRGB) | 4096x4096 | masters/prebuild/textures/antiglare_micro_matrix.png | the arch's black-glass LED carrier (RESEARCH.md §8 library gap: the brief's fine matrix re-made at the cockpit scale), sampled into the Blender carrier | comfyui hero::texture::make_texture (SDXL base 1.0 + refiner, 1024², half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=220001 prompt="macro photograph of an anti-glare matte black display coating over a fine regular micro-matrix of tiny square pixel cells, near black, uniform, flat top-down view, even diffuse light, seamless tileable texture" extra negative="text, numbers, glow, colour, moire bands, objects, lighting falloff, perspective, seams, blur, cartoon", tile seam score 2.8282 |
| `arch_lens_9x30` | sprite (Blender, sRGB, straight alpha; _0 rest key -135°, _1/_2 swing -160°/-110°) | 46x46 at 1:1 (92x92 master) | masters/prebuild/sprites/arch_lens_9x30_0.png | one unlit smoked LED lens of the arch (9x30 tick in a 13x34 black-glass cell, widened at board r6 so the gaps are about half a tick, Gt7HoodPro's lens material), rendered upright at the rest key and the two swing keys; the kit instances it radially on any arch radius (RESEARCH.md §8 library gap) and draws the lit LED over it | blender:hero prebuild sprite, Cycles 256 samples, ortho square 46 local px at 2 px/px, hero rig, box-filtered to 1:1; parts cell, lens |

## Left to the dash thread (needs the Penpot layout)

- the arch carrier, feet, pod and slots as one plate (sized by the reviewed Penpot board)
