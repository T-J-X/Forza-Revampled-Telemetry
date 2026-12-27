# RackFocus pre-built assets

Made before the dash thread by `cargo run --release -p asset-forge -- --lane cloud prebuild rack_focus` (kit in `tools/asset-forge/src/prebuild/kits.rs`). These are layout-independent: the 4K masters are in the Drive folder `FH6 WheelDash v2 - 4K Masters/rack_focus/prebuild/`, and `manifest.json` lists every file. Sprites are also here at 1:1 in `sprites/`, and computed maps (environment, matcaps, look-up tables) at their runtime size in `computed/`. Textures and swatches have no runtime copy yet: the dash's own recipe downsizes the master it picks to the size its Penpot layout needs.

Material realism only (the pure professional rule); the depth itself is the dash's defocus and parallax.

| Name | Kind | Size | Master (Drive) | Use | Generator |
|---|---|---|---|---|---|
| `obsidian_volcanic_glass` | texture (ComfyUI, seamless, sRGB) | 4096x4096 | masters/prebuild/textures/obsidian_volcanic_glass.png | the slab face's macro relief, seen only in its 18/255 crescent and the 1 px rim (RESEARCH.md §8, library gap 1) | comfyui hero::texture::make_texture (SDXL base 1.0 + refiner, 1024², half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=580001 prompt="macro photograph of polished black obsidian volcanic glass, faint conchoidal fracture ripples and subtle flow banding, near black, flat top-down view, even diffuse light, seamless tileable texture" extra negative="rock chunks, edges, colour, rainbow sheen, text, objects, lighting falloff, perspective, seams, blur, cartoon", tile seam score 1.1297 |
| `polished_obsidian` | swatch tile (Blender, seamless, 16-bit sRGB) + _normal + _rmh | 4096x4096 | masters/prebuild/swatches/polished_obsidian.png | the slab's rim and crescent highlight at the rest key (RESEARCH.md §8, library gap 2); the G-swing azimuths are the kit's light | blender:hero prebuild swatch, Cycles 256 samples, ortho top-down 2048 local px to 4096 px, hero rig at 16x span key -135°, Standard view; material {"coat":1.0,"coat_rough":0.02,"color":[0.003000000026077032,0.003000000026077032,0.0035000001080334187],"kind":"dielectric","name":"polished_obsidian","rough":0.05000000074505806} |
| `slim_pod_34_off` | sprite (Blender, sRGB, straight alpha; _0 rest key -135°, _1/_2 swing -160°/-110°) | 76x76 at 1:1 (152x152 master) | masters/prebuild/sprites/slim_pod_34_off_0.png | the 10 slim pods: a 58x34 lens in a 64x40 black-chrome collar (34 px lens height read from the brief, about 60 px wide to span 720 px; RESEARCH.md §11.4), tinted by the kit | blender:hero prebuild sprite, Cycles 256 samples, ortho square 76 local px at 2 px/px, hero rig, box-filtered to 1:1; parts collar, lens |
| `slim_pod_34_on` | sprite (Blender, sRGB, straight alpha; _0 rest key -135°, _1/_2 swing -160°/-110°) | 76x76 at 1:1 (152x152 master) | masters/prebuild/sprites/slim_pod_34_on_0.png | the 10 slim pods: a 58x34 lens in a 64x40 black-chrome collar (34 px lens height read from the brief, about 60 px wide to span 720 px; RESEARCH.md §11.4), tinted by the kit | blender:hero prebuild sprite, Cycles 256 samples, ortho square 76 local px at 2 px/px, hero rig, box-filtered to 1:1; parts collar, lens |

## Left to the dash thread (needs the Penpot layout)

- the slab outline, tile frames and focus-scale engraving (sized by the Penpot board)
- the eight-leaf iris bokeh kernels (CPU, the dash's own maths, RESEARCH.md §4)
