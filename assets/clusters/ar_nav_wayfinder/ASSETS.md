# ArNavWayfinder assets

Built by `cargo run --release -p asset-forge -- --masters ar_nav_wayfinder build --set ar_nav_wayfinder` (recipe `tools/asset-forge/src/recipes/ar_nav_wayfinder.rs`, local GPU lane). The dash draws the road edges, rails, gear and readouts itself; without these files it draws a flat road fill and the kit's vector gate frames.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `ground.png` | road ground grain, greyscale, seamless, levels stretched to 0..1 (the dash tints it to 6 % luminance or less) | 1024x1024 | 978 KB | comfyui:ar_nav_wayfinder::GROUND (SDXL base 1.0 + refiner when installed, 1024 px txt2img, no upscaler) then asset-forge patch_tile (4096 px, patch grid 256 px, lighting flattened at radius 40) seed=361705 prompt="close-up photograph looking straight down at worn dark tarmac road surface, dense fine angular grit and sand pressed into matte black bitumen, tiny sharp stone chips a few millimetres across, rough porous texture, uniform and even all over, sharp focus, even overcast daylight, flat orthographic view filling the whole frame, monochrome greyscale, seamless tileable texture" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the asphalt grain inside the road edges, in perspective, world-fixed. Master `ar_nav_wayfinder_ground_e.png` |
| `gate_frame.png` | next-gate frame, straight alpha, sRGB; nine-slice border 0.148 of the width on every side | 512x256 | 11 KB | blender:hero (Cycles 384 samples, ortho, hero rig key -135°, Standard view) parts: two posts and a lintel 1800x760 px, members 180 px, extruded 140 px, chamfer 22 px, black anodised aluminium; one 44 px frosted acrylic light guide (IOR 1.49, roughness 0.35) over a piano-black channel | MIT (asset-forge) | the solid gate frames on the road, drawn as a nine-slice. Master `gate_frame_beauty.png` (4096x2048, 16-bit) |
| `gate_glow.png` | the lit light guides only, white, straight alpha (alpha = light), sRGB | 512x256 | 2 KB | blender:hero, the same parts with the channel floors emissive (strength 6), emission pass | MIT (asset-forge) | added over `gate_frame.png`, tinted amber (next gate) or ink (solid far gate). Master `gate_glow_emission.png` (4096x2048, 16-bit) |

## 4K masters (`D:\FH6\dashes\ar_nav_wayfinder\masters\`)

| File | What it is |
|---|---|
| `ar_nav_wayfinder_ground_e_photo.png` | the SDXL photograph the ground candidate below is laid from, 1024 px sRGB, as ComfyUI wrote it |
| `ar_nav_wayfinder_ground_e.png` | ground candidate, 4096 px seamless greyscale tile of 1:1 patches of the photograph above |
| `ar_nav_wayfinder_ground_e_preview.png` | 1024 px preview of the ground candidate above |
| `ar_nav_wayfinder_ground_f_photo.png` | the SDXL photograph the ground candidate below is laid from, 1024 px sRGB, as ComfyUI wrote it |
| `ar_nav_wayfinder_ground_f.png` | ground candidate, 4096 px seamless greyscale tile of 1:1 patches of the photograph above |
| `ar_nav_wayfinder_ground_f_preview.png` | 1024 px preview of the ground candidate above |
| `gate_frame_beauty.png` | Blender beauty of the unlit gate frame, 4096x2048, 16-bit straight alpha |
| `gate_glow_emission.png` | Blender emission pass of the lit light guides, 4096x2048, 16-bit |
