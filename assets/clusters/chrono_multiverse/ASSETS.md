# ChronoMultiverse assets

Built by `cargo run --release -p asset-forge -- --masters chrono_multiverse build --set chrono_multiverse` (recipe `tools/asset-forge/src/recipes/chrono_multiverse.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. The ferrofluid crown is not an asset: the cluster computes it from the Rosensweig profile each frame.

No ComfyUI texture: soft iron, phenolic and enamelled copper are procedural hero materials (kit-and-prebuild-reuse-gate KPR4).

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `core_0.png` | one wound electromagnet core seen from the front: soft-iron rod, phenolic bobbin, six windings of enamelled copper (two layers of ten turns), soft-iron foot; 88 x 280 px round the core centre; key at -135° (sRGB, straight alpha) | 88x280 | 34 KB | blender:hero (chrono_multiverse::core, Cycles 192 samples, ortho at 4 px per 4K px, box-filtered to 1:1; hero rig at power 0.55 with the sky at 0.4) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `core/beauty_0.png` |
| `core_1.png` | one wound electromagnet core seen from the front: soft-iron rod, phenolic bobbin, six windings of enamelled copper (two layers of ten turns), soft-iron foot; 88 x 280 px round the core centre; key at -160° (sRGB, straight alpha) | 88x280 | 36 KB | blender:hero (chrono_multiverse::core, Cycles 192 samples, ortho at 4 px per 4K px, box-filtered to 1:1; hero rig at power 0.55 with the sky at 0.4) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `core/beauty_1.png` |
| `core_2.png` | one wound electromagnet core seen from the front: soft-iron rod, phenolic bobbin, six windings of enamelled copper (two layers of ten turns), soft-iron foot; 88 x 280 px round the core centre; key at -110° (sRGB, straight alpha) | 88x280 | 34 KB | blender:hero (chrono_multiverse::core, Cycles 192 samples, ortho at 4 px per 4K px, box-filtered to 1:1; hero rig at power 0.55 with the sky at 0.4) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `core/beauty_2.png` |
| `pole_0.png` | the gear pole piece: a soft-iron disc of radius 150 px, 20 px high, seen 8.5° from above (lapped top ellipse over its wall, polished chamfer); 320 x 88 px round its centre; key at -135° (sRGB, straight alpha) | 320x88 | 18 KB | blender:hero (chrono_multiverse::pole, Cycles 192 samples, ortho at 4 px per 4K px, box-filtered to 1:1; hero rig at power 0.55 with the sky at 0.4) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `pole/beauty_0.png` |
| `pole_1.png` | the gear pole piece: a soft-iron disc of radius 150 px, 20 px high, seen 8.5° from above (lapped top ellipse over its wall, polished chamfer); 320 x 88 px round its centre; key at -160° (sRGB, straight alpha) | 320x88 | 17 KB | blender:hero (chrono_multiverse::pole, Cycles 192 samples, ortho at 4 px per 4K px, box-filtered to 1:1; hero rig at power 0.55 with the sky at 0.4) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `pole/beauty_1.png` |
| `pole_2.png` | the gear pole piece: a soft-iron disc of radius 150 px, 20 px high, seen 8.5° from above (lapped top ellipse over its wall, polished chamfer); 320 x 88 px round its centre; key at -110° (sRGB, straight alpha) | 320x88 | 17 KB | blender:hero (chrono_multiverse::pole, Cycles 192 samples, ortho at 4 px per 4K px, box-filtered to 1:1; hero rig at power 0.55 with the sky at 0.4) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `pole/beauty_2.png` |

## 4K masters (`--masters chrono_multiverse`)

The Blender outputs in one sub-folder per job, and a `*_preview.png` beside each.

| Master | What it is |
|---|---|
| `beauty_0.png` | core, key -135° |
| `beauty_1.png` | core, key -160° |
| `beauty_2.png` | core, key -110° |
| `beauty_0.png` | pole, key -135° |
| `beauty_1.png` | pole, key -160° |
| `beauty_2.png` | pole, key -110° |
| `beauty_0.png` | crown look-dev (reference for the board and the build's shading, not shipped), key -135° |
| `beauty_1.png` | crown look-dev (reference for the board and the build's shading, not shipped), key -160° |
| `beauty_2.png` | crown look-dev (reference for the board and the build's shading, not shipped), key -110° |

9 preview(s) written.
