# AmgOneF1 pre-built assets

Made before the dash thread by `cargo run --release -p asset-forge -- --lane cloud prebuild amg_one_f1` (kit in `tools/asset-forge/src/prebuild/kits.rs`). These are layout-independent: the 4K masters are in the Drive folder `FH6 WheelDash v2 - 4K Masters/amg_one_f1/prebuild/`, and `manifest.json` lists every file. Sprites are also here at 1:1 in `sprites/`, and computed maps (environment, matcaps, look-up tables) at their runtime size in `computed/`. Textures and swatches have no runtime copy yet: the dash's own recipe downsizes the master it picks to the size its Penpot layout needs.

Twill carbon is Blender, never SDXL; cowl suede and anti-glare grain support the carbon surround.

| Name | Kind | Size | Master (Drive) | Use | Generator |
|---|---|---|---|---|---|
| `amg_alcantara_cowl` | texture (ComfyUI, seamless, sRGB) | 4096x4096 | amg_one_f1/prebuild/textures/amg_alcantara_cowl.png | cowl micro-suede surround behind the F1 carbon rim | comfyui hero::texture::make_texture_sized (SDXL base 1.0 + refiner, 4096x4096, half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=160002 prompt="macro photograph of fine dark charcoal automotive micro-suede alcantara fabric, tight matte micro-fibres, subtle nap variation, flat top-down view, even diffuse light, seamless tileable texture" extra negative="stitching, seams, logo, text, leather pebbles, bright highlight, perspective, blur, cartoon", tile seam score 1.3333 |
| `carbon_twill_rim` | swatch tile (Blender, seamless, 16-bit sRGB) + _normal + _rmh | 4096x4096 | amg_one_f1/prebuild/swatches/carbon_twill_rim.png | surface of the 780 px carbon rim arc (2x2 twill, 12 px tows) | blender:hero prebuild swatch, Cycles 256 samples, ortho top-down 2016 local px to 4096 px, hero rig at 16x span key -135°, Standard view; material {"color":[0.017999999225139618,0.017999999225139618,0.019999999552965164],"kind":"carbon","name":"carbon_twill_rim","rough":0.3199999928474426,"tow":12.0} |
| `antiglare_matte_grain` | surface texture (computed, seamless): colour 16-bit sRGB, plus _height (16-bit linear), _normal (tangent, green up) and _direction where the material has them; masters only, the dash downsizes | 4096x4096 master | amg_one_f1/prebuild/computed/antiglare_matte_grain_master.png | labelled micro-grain over the screen face (luminance modulation of 4% at most); the pixel grid stays procedural | computed: prebuild::surf Antiglare, seed 160001: Worley soft bumps of 22 px cells over a 256 px low swell; luminance 0.5 +- 0.04 |
| `aluminium_fresnel_lut` | Fresnel LUT 256x1, 16-bit linear sRGB reflectance, x = cos theta 0..1 | 256x1 runtime (256x1 master) | amg_one_f1/prebuild/computed/aluminium_fresnel_lut_master.png | exact Rakic 1995 aluminium Fresnel reflectance LUT (256x1 linear) | computed: prebuild::liquid::conductor_reflectance, exact unpolarised, integrated 380..780 nm with the CIE 1931 fit (Wyman 2013), flat spectrum = white; Al, A. D. Rakić, Appl. Opt. 34, 4755 (1995), via refractiveindex.info (CC0) |

## Left to the dash thread (needs the Penpot layout)

- the housing, the rim arc and the F1 shift-light caps: need the Penpot layout and the cap pitch
