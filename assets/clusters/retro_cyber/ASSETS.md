# RetroCyber assets

Built by `cargo run --release -p asset-forge -- --masters retro_cyber build --set retro_cyber` (recipe `tools/asset-forge/src/recipes/retro_cyber.rs`, hero library `tools/asset-forge/src/hero/`) on the PC's card. The cluster draws a procedural fallback for each when the file is missing.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `phosphor_grain.png` | grey modulation, tileable | 1024x1024 | 689 KB | computed:retro_cyber::powder_source (150000 grains per 1024 px, r 0.7–1.9 plate px, seed 61906) at 4096 px, box-filtered to 1024 px → grey, high-pass, 0.64–1 display level, tile seam score 1.022 | MIT (asset-forge) | tinted fill of every lit bar and segment. Master `computed/retro_cyber_phosphor_master.png` |
| `surround_cockpit_l160.png` | colour, straight alpha, lens cut out | 1446x558 | 100 KB | blender:hero (retro_cyber::surround_scene: extrude moulding 21 px wide 10 px high, mat::anodised graphite; extrude lip 5 px, mat::polished gunmetal; Rig::hero key -160°, Cycles 384 samples, ortho 2 px per 4K px over x -723..723, y -323..235, 16-bit master box-filtered to 1:1) seed=0 | MIT (asset-forge) | the A70 moulding round the lens; blended with the other azimuth by lateral G. Master `hero_retro_cyber_surround_cockpit/beauty_0.png` |
| `surround_cockpit_l110.png` | colour, straight alpha, lens cut out | 1446x558 | 93 KB | blender:hero (retro_cyber::surround_scene: extrude moulding 21 px wide 10 px high, mat::anodised graphite; extrude lip 5 px, mat::polished gunmetal; Rig::hero key -110°, Cycles 384 samples, ortho 2 px per 4K px over x -723..723, y -323..235, 16-bit master box-filtered to 1:1) seed=0 | MIT (asset-forge) | the A70 moulding round the lens; blended with the other azimuth by lateral G. Master `hero_retro_cyber_surround_cockpit/beauty_1.png` |
| `surround_hood_l160.png` | colour, straight alpha, lens cut out | 1766x394 | 82 KB | blender:hero (retro_cyber::surround_scene: extrude moulding 17 px wide 10 px high, mat::anodised graphite; extrude lip 5 px, mat::polished gunmetal; Rig::hero key -160°, Cycles 384 samples, ortho 2 px per 4K px over x -883..883, y -223..171, 16-bit master box-filtered to 1:1) seed=0 | MIT (asset-forge) | the A70 moulding round the lens; blended with the other azimuth by lateral G. Master `hero_retro_cyber_surround_hood/beauty_0.png` |
| `surround_hood_l110.png` | colour, straight alpha, lens cut out | 1766x394 | 75 KB | blender:hero (retro_cyber::surround_scene: extrude moulding 17 px wide 10 px high, mat::anodised graphite; extrude lip 5 px, mat::polished gunmetal; Rig::hero key -110°, Cycles 384 samples, ortho 2 px per 4K px over x -883..883, y -223..171, 16-bit master box-filtered to 1:1) seed=0 | MIT (asset-forge) | the A70 moulding round the lens; blended with the other azimuth by lateral G. Master `hero_retro_cyber_surround_hood/beauty_1.png` |

## 4K masters (`D:\FH6\dashes\retro_cyber\masters\`, copied by `--masters retro_cyber`)

| Master | What it is |
|---|---|
| `retro_cyber_phosphor_master.png` | phosphor grain (computed, seamless, 16-bit, 4096 px) |
| `beauty_0.png` | cockpit surround, key -160° (Blender, 16-bit, 2 px per 4K px) |
| `beauty_1.png` | cockpit surround, key -110° (Blender, 16-bit, 2 px per 4K px) |
| `beauty_0.png` | hood surround, key -160° (Blender, 16-bit, 2 px per 4K px) |
| `beauty_1.png` | hood surround, key -110° (Blender, 16-bit, 2 px per 4K px) |
