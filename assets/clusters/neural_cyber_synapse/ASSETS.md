# NeuralCyberSynapse assets

Built by `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set neural_cyber_synapse` (recipe `tools/asset-forge/src/recipes/neural_cyber_synapse.rs`). Every sprite is neutral white; the dash tints it with the palette. Suffix `_0` is the rest key, `_1` and `_2` the G-swing keys.

| File | Size | Bytes | Generator | Licence | Used for |
|---|---|---|---|---|---|
| `synaptic_bouton_30_off_0.png` | 40x40 | 1946 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_off, Cycles 256 samples, master 320x320); interim runtime-derived tone grade, not a master rerender | MIT (asset-forge) | unlit bouton: the dark glass bulb at the end of each fibre |
| `synaptic_bouton_30_off_1.png` | 40x40 | 1942 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_off, Cycles 256 samples, master 320x320); interim runtime-derived tone grade, not a master rerender | MIT (asset-forge) | unlit bouton: the dark glass bulb at the end of each fibre |
| `synaptic_bouton_30_off_2.png` | 40x40 | 1958 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_off, Cycles 256 samples, master 320x320); interim runtime-derived tone grade, not a master rerender | MIT (asset-forge) | unlit bouton: the dark glass bulb at the end of each fibre |
| `synaptic_bouton_30_on_0.png` | 40x40 | 1881 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_on, Cycles 256 samples, master 320x320) | MIT (asset-forge) | lit bouton: the shift-strip lamp, tinted by stage |
| `synaptic_bouton_30_on_1.png` | 40x40 | 1851 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_on, Cycles 256 samples, master 320x320) | MIT (asset-forge) | lit bouton: the shift-strip lamp, tinted by stage |
| `synaptic_bouton_30_on_2.png` | 40x40 | 1824 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_on, Cycles 256 samples, master 320x320) | MIT (asset-forge) | lit bouton: the shift-strip lamp, tinted by stage |
| `soma_body_260_0.png` | 272x272 | 26707 | blender:hero (neural_cyber_synapse::soma_body_260, Cycles 256 samples, master 2176x2176); interim runtime-derived tone grade, not a master rerender | MIT (asset-forge) | cell body round the gear: membrane rim, dark interior |
| `soma_body_260_1.png` | 272x272 | 26367 | blender:hero (neural_cyber_synapse::soma_body_260, Cycles 256 samples, master 2176x2176); interim runtime-derived tone grade, not a master rerender | MIT (asset-forge) | cell body round the gear: membrane rim, dark interior |
| `soma_body_260_2.png` | 272x272 | 25186 | blender:hero (neural_cyber_synapse::soma_body_260, Cycles 256 samples, master 2176x2176); interim runtime-derived tone grade, not a master rerender | MIT (asset-forge) | cell body round the gear: membrane rim, dark interior |
| `vesicle_16_0.png` | 24x24 | 908 | blender:hero (neural_cyber_synapse::vesicle_16, Cycles 256 samples, master 192x192) | MIT (asset-forge) | upshift vesicle particle |
| `vesicle_16_1.png` | 24x24 | 897 | blender:hero (neural_cyber_synapse::vesicle_16, Cycles 256 samples, master 192x192) | MIT (asset-forge) | upshift vesicle particle |
| `vesicle_16_2.png` | 24x24 | 883 | blender:hero (neural_cyber_synapse::vesicle_16, Cycles 256 samples, master 192x192) | MIT (asset-forge) | upshift vesicle particle |

12 preview(s) written beside the masters.

The neuropil candidates (`neural_cyber_synapse_neuropil_haze_a` to `_d`, ComfyUI SDXL base 1.0 + refiner, seeds 370111 to 370114, then the recipe's defocus and seamless pass, CreativeML Open RAIL++-M) are masters only until one passes Tools · Asset check.

**Interim static-sprite tone grade (2026-12-26).** The six unlit bouton/soma PNGs above are derivatives of the existing committed 8-bit runtime renders, not new Blender renders. The original blobs remain in Git history. The recipe's existing monotonic grade was applied in true linear luminance at runtime resolution, preserving the pixel geometry and alpha exactly; RGB channels were scaled together and re-encoded to sRGB. All six measured below the existing 0.35 peak / 0.20 p95 caps (the cap test now decodes sRGB exactly once). These runtime derivatives are an interim development correction, not a recreation of the 8x masters or a visual sign-off. The master-grade/box-down build and R7 artwork/visual review remain pending.
