# RackFocus assets

Built by `cargo run --release -p asset-forge -- --masters rack_focus build --set rack_focus` (recipe `tools/asset-forge/src/recipes/rack_focus.rs`, rig and shared materials from `recipes/gt7_hood_pro.rs`). The pre-built obsidian texture, swatch and pod sprites are in `prebuild/` (`asset-forge prebuild rack_focus`). The cluster draws a procedural fallback for every file that is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `plate_0.png` | the racked slab's static hardware: a near-black polished obsidian slab under a clear coat (obsidian flow banding from the prebuilt obsidian_volcanic_glass texture, seed 580001) with its top rim, ten black-chrome pod collars (64 x 40 px) with unlit smoked lenses in the top lip, the rev bar's black-glass carrier and four domed telltale coins; covers the 1440 x 560 envelope; key at -135° (sRGB, straight alpha) | 1440x560 | 263 KB | blender:hero (rack_focus::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1, highlights eased under 0.2 linear luminance; Gt7HoodPro's band rig) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_0.png` |
| `plate_1.png` | the racked slab's static hardware: a near-black polished obsidian slab under a clear coat (obsidian flow banding from the prebuilt obsidian_volcanic_glass texture, seed 580001) with its top rim, ten black-chrome pod collars (64 x 40 px) with unlit smoked lenses in the top lip, the rev bar's black-glass carrier and four domed telltale coins; covers the 1440 x 560 envelope; key at -160° (sRGB, straight alpha) | 1440x560 | 298 KB | blender:hero (rack_focus::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1, highlights eased under 0.2 linear luminance; Gt7HoodPro's band rig) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_1.png` |
| `plate_2.png` | the racked slab's static hardware: a near-black polished obsidian slab under a clear coat (obsidian flow banding from the prebuilt obsidian_volcanic_glass texture, seed 580001) with its top rim, ten black-chrome pod collars (64 x 40 px) with unlit smoked lenses in the top lip, the rev bar's black-glass carrier and four domed telltale coins; covers the 1440 x 560 envelope; key at -110° (sRGB, straight alpha) | 1440x560 | 250 KB | blender:hero (rack_focus::plate, Cycles 192 samples, ortho at 2 px per 4K px, box-filtered to 1:1, highlights eased under 0.2 linear luminance; Gt7HoodPro's band rig) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `plate/beauty_2.png` |

## 4K masters (`D:\FH6\dashes\rack_focus\masters\`, Drive as fallback)

Copied by `--masters rack_focus`, one sub-folder per job (`hero_rack_focus_<stem>`).

| Master | What it is |
|---|---|
| `beauty_0.png` | plate, key -135° |
| `beauty_1.png` | plate, key -160° |
| `beauty_2.png` | plate, key -110° |
