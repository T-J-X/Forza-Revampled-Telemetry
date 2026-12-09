# AmgOneF1 assets

Built by `cargo run --release -p asset-forge -- --masters amg_one_f1 build --set amg_one_f1` (recipe `tools/asset-forge/src/recipes/amg_one_f1.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws its procedural bar when the files are missing. The bar renders cover the runtime's `BAR_FRAME`, x −660..660, y 126..240 in local 4K px, at 1 px per px; `wheel_bar_1` is the key at the smaller azimuth, as the runtime blends it.

Shared files used: none at run time. The prebuilt `carbon_twill_rim` swatch (`assets/clusters/amg_one_f1/prebuild/manifest.json`) is the same hero material, `mat::carbon`; the bar re-makes it in its own render with a 4 px tow (a 3K weave at the bar's real scale, where the swatch's 12 px read coarse at 1:1) and with the fibre's reflectance raised from 0.018 to 0.12, because at 0.018 the weave showed only as relief and read as a basket. The bar has its own rig for the same reason: a narrow overhead strip across the bar lights the tows that run along it and leaves the others dark, which is how a twill reads on the car.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: rendered into the bar's grips) | seamless alcantara texture | 4096x4096 | master | comfyui:amg_one_f1::suede_texture (SDXL base 1.0 + refiner when installed, 1024², 4x-UltraSharp, then img::make_seamless at 0.04; no masked seam repaint, which redrew the nap as unlike blocks) seed=52101 prompt="macro photograph of black alcantara suede microfibre, soft nap, faint directional sheen, flat top-down, seamless tileable texture, even diffuse light, material scan"; block means within 1.24x, block contrast within 1.29x, seam score 1.168 | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the yoke grips' suede colour and relief (one repeat per 130 px). Master `comfyui/amg_one_alcantara_nap.png` |
| `wheel_bar_0.png` | the yoke's carbon top bar, 12 frosted LED lens caps (a pale lip round a smoked face) in thin black seats, alcantara grips over its ends; key at -135° (sRGB, straight alpha) | 1320x114 | 81 KB | blender:hero (amg_one_f1::bar_scene, Cycles 384 samples, ortho at 2 px per 4K px over x -660..660, y 126..240, box-filtered to 1:1; amg_one_f1::bar_rig; mat::carbon tow 3 px (3K at the bar's scale), fibre colour 0.055, coat roughness 0.16; soft knee from 0.14 toward 0.2) seed=0; covered-pixel luminance p95 0.105, max 0.196 (as rendered 0.105, 0.306) | MIT (asset-forge) | drawn at full light under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/beauty_0.png` |
| `wheel_bar_1.png` | the yoke's carbon top bar, 12 frosted LED lens caps (a pale lip round a smoked face) in thin black seats, alcantara grips over its ends; key at -160° (sRGB, straight alpha) | 1320x114 | 88 KB | blender:hero (amg_one_f1::bar_scene, Cycles 384 samples, ortho at 2 px per 4K px over x -660..660, y 126..240, box-filtered to 1:1; amg_one_f1::bar_rig; mat::carbon tow 3 px (3K at the bar's scale), fibre colour 0.055, coat roughness 0.16; soft knee from 0.14 toward 0.2) seed=0; covered-pixel luminance p95 0.100, max 0.196 (as rendered 0.100, 0.295) | MIT (asset-forge) | drawn at full light under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/beauty_1.png` |
| `wheel_bar_2.png` | the yoke's carbon top bar, 12 frosted LED lens caps (a pale lip round a smoked face) in thin black seats, alcantara grips over its ends; key at -110° (sRGB, straight alpha) | 1320x114 | 87 KB | blender:hero (amg_one_f1::bar_scene, Cycles 384 samples, ortho at 2 px per 4K px over x -660..660, y 126..240, box-filtered to 1:1; amg_one_f1::bar_rig; mat::carbon tow 3 px (3K at the bar's scale), fibre colour 0.055, coat roughness 0.16; soft knee from 0.14 toward 0.2) seed=0; covered-pixel luminance p95 0.105, max 0.195 (as rendered 0.105, 0.295) | MIT (asset-forge) | drawn at full light under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/beauty_2.png` |

## 4K masters (the FH6 drive, `D:\FH6\dashes\amg_one_f1\masters\`)

Copied by `--masters amg_one_f1`: the Blender outputs into `hero_amg_one_f1_wheel_bar/`, the ComfyUI texture into `comfyui/`. `comfyui/amg_one_alcantara_grip.png` in that folder is the rejected v5 texture (unlike blocks, invented shapes); nothing uses it.

| Master | What it is |
|---|---|
| `amg_one_alcantara_nap.png` | alcantara nap macro (ComfyUI, seamless 4096 px) |
| `beauty_0.png` | wheel bar, key -135° |
| `beauty_1.png` | wheel bar, key -160° |
| `beauty_2.png` | wheel bar, key -110° |
