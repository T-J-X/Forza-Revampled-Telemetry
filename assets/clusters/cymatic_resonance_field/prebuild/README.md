# CymaticResonanceField pre-built assets

Made before the dash thread by `cargo run --release -p asset-forge -- --lane cloud prebuild cymatic_resonance_field` (kit in `tools/asset-forge/src/prebuild/kits.rs`). These are layout-independent: the 4K masters are in the Drive folder `FH6 WheelDash v2 - 4K Masters/cymatic_resonance_field/prebuild/`, and `manifest.json` lists every file. Sprites are also here at 1:1 in `sprites/`, and computed maps (environment, matcaps, look-up tables) at their runtime size in `computed/`. Textures and swatches have no runtime copy yet: the dash's own recipe downsizes the master it picks to the size its Penpot layout needs.

Resonant plate surfaces; shared dither uses assets/glass/blue_noise_128.png.

| Name | Kind | Size | Master (Drive) | Use | Generator |
|---|---|---|---|---|---|
| `cymatic_obsidian_plate` | texture (ComfyUI, seamless, sRGB) | 4096x4096 | cymatic_resonance_field/prebuild/textures/cymatic_obsidian_plate.png | substrate mineral micro-grain under the resonant standing-wave plate; shared dither uses assets/glass/blue_noise_128.png | comfyui hero::texture::make_texture_sized (SDXL base 1.0 + refiner, 4096x4096, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=140002 prompt="macro photograph of fine matte black bead-blasted acoustic ceramic slate surface, subtle micro-pitted mineral grain, flat top-down view, even diffuse light, seamless tileable texture" extra negative="waves, ripples, rings, mandala, text, objects, lighting falloff, perspective, seams, blur, cartoon", tile seam score 0.7170 |
| `anodised_chassis_tile` | swatch tile (Blender, seamless, 16-bit sRGB) + _normal + _rmh | 4096x4096 | cymatic_resonance_field/prebuild/swatches/anodised_chassis_tile.png | dark bead-blasted anodised acoustic frame finish | blender:hero prebuild swatch, Cycles 256 samples, ortho top-down 2048 local px to 4096 px, hero rig at 16x span key -135°, Standard view; material {"coat":1.0,"coat_rough":0.18,"color":[0.02199999988079071,0.024000000208616257,0.02800000086426735],"finish":"bead","grain":1.0,"kind":"metal","metallic":0.5,"name":"anodised_chassis_tile","rough":0.3199999928474426} |
| `membrane_sand_grain` | surface texture (computed, seamless): colour 16-bit sRGB, plus _height (16-bit linear), _normal (tangent, green up) and _direction where the material has them; masters only, the dash downsizes | 4096x4096 master | cymatic_resonance_field/prebuild/computed/membrane_sand_grain_master.png | micro-grain overlay for the vibrating plate; shared blue-noise dither lives at assets/glass/blue_noise_128.png | computed: prebuild::surf PowderCoat, seed 140001: soft orange peel: two-octave fbm of 40 px cells, 600 px tone drift; no flecks |

## Left to the dash thread (needs the Penpot layout)

- the clamp boss and acoustic aperture ring: sized on the Penpot board
