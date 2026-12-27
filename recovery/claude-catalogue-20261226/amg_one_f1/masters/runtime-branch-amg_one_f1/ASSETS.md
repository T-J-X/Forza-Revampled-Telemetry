# AmgOneF1 assets

Built by `cargo run --release -p asset-forge -- --lane cloud --masters amg_one_f1 build --set amg_one_f1` (recipe `tools/asset-forge/src/recipes/amg_one_f1.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws its procedural bar when the files are missing. The bar renders cover the runtime's `BAR_FRAME`, x −660..660, y 126..240 in local 4K px, at 1 px per px; `wheel_bar_1` is the key at the smaller azimuth, as the runtime blends it.

Shared files used: the prebuilt `carbon_twill_rim` swatch's material (`assets/clusters/amg_one_f1/prebuild/manifest.json`) is re-made procedurally in the same render (colour 0.018, roughness 0.32) with a finer tow (8 px for a 3K weave at the bar's real scale, where the swatch's 12 px read coarse at 1:1), so the bar and the swatch are one carbon.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| (no runtime file: rendered into the bar's shoulders) | seamless alcantara texture | 4096x4096 | master | comfyui:amg_one_f1::ALCANTARA (SDXL base 1.0 + refiner when installed, 1024², half-offset seam repaint at denoise 0.55, 4x-UltraSharp) seed=52016 prompt="macro photograph of dark charcoal grey alcantara suede microfibre upholstery, soft short nap, faint directional sheen, fine fibre texture, flat top-down, seamless tileable texture, even diffuse studio light, material scan" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the yoke shoulders' suede colour and relief (one repeat per 220 px). Master `comfyui/amg_one_alcantara_grip.png` |
| `wheel_bar_0.png` | the yoke's carbon top bar, 12 domed LED lenses in black cups, alcantara shoulders; key at -135° (sRGB, straight alpha) | 1320x114 | 87 KB | blender:hero (amg_one_f1::bar_scene, Cycles 384 samples, ortho at 2 px per 4K px over x -660..660, y 126..240, box-filtered to 1:1; hero rig at 0.55 power; mat::carbon tow 8 px (3K at the bar's scale), finish as the prebuilt carbon_twill_rim) seed=0; covered-pixel luminance p95 0.010 | MIT (asset-forge) | drawn at full strength under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/beauty_0.png` |
| `wheel_bar_1.png` | the yoke's carbon top bar, 12 domed LED lenses in black cups, alcantara shoulders; key at -160° (sRGB, straight alpha) | 1320x114 | 85 KB | blender:hero (amg_one_f1::bar_scene, Cycles 384 samples, ortho at 2 px per 4K px over x -660..660, y 126..240, box-filtered to 1:1; hero rig at 0.55 power; mat::carbon tow 8 px (3K at the bar's scale), finish as the prebuilt carbon_twill_rim) seed=0; covered-pixel luminance p95 0.011 | MIT (asset-forge) | drawn at full strength under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/beauty_1.png` |
| `wheel_bar_2.png` | the yoke's carbon top bar, 12 domed LED lenses in black cups, alcantara shoulders; key at -110° (sRGB, straight alpha) | 1320x114 | 85 KB | blender:hero (amg_one_f1::bar_scene, Cycles 384 samples, ortho at 2 px per 4K px over x -660..660, y 126..240, box-filtered to 1:1; hero rig at 0.55 power; mat::carbon tow 8 px (3K at the bar's scale), finish as the prebuilt carbon_twill_rim) seed=0; covered-pixel luminance p95 0.011 | MIT (asset-forge) | drawn at full strength under the live LED light; the cluster cross-fades the azimuths with the virtual light. Master `hero_amg_one_f1_wheel_bar/beauty_2.png` |

## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/amg_one_f1/`)

Copied by `--masters amg_one_f1`: the Blender outputs into `hero_amg_one_f1_wheel_bar/`, the ComfyUI texture into `comfyui/`.

| Master | What it is |
|---|---|
| `amg_one_alcantara_grip.png` | alcantara grip macro (ComfyUI, seamless 4096 px) |
| `beauty_0.png` | wheel bar, key -135° |
| `beauty_1.png` | wheel bar, key -160° |
| `beauty_2.png` | wheel bar, key -110° |
