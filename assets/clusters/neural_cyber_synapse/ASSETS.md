# NeuralCyberSynapse assets

Built by `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set neural_cyber_synapse` (recipe `tools/asset-forge/src/recipes/neural_cyber_synapse.rs`). Every sprite is neutral white; the dash tints it with the palette. Suffix `_0` is the rest key, `_1` and `_2` the G-swing keys.

| File | Size | Bytes | Generator | Licence | Used for |
|---|---|---|---|---|---|
| `synaptic_bouton_30_off_0.png` | 40x40 | 1824 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_off, Cycles 256 samples, master 320x320) | MIT (asset-forge) | unlit bouton: the dark glass bulb at the end of each fibre |
| `synaptic_bouton_30_off_1.png` | 40x40 | 1809 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_off, Cycles 256 samples, master 320x320) | MIT (asset-forge) | unlit bouton: the dark glass bulb at the end of each fibre |
| `synaptic_bouton_30_off_2.png` | 40x40 | 1795 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_off, Cycles 256 samples, master 320x320) | MIT (asset-forge) | unlit bouton: the dark glass bulb at the end of each fibre |
| `synaptic_bouton_30_on_0.png` | 40x40 | 1881 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_on, Cycles 256 samples, master 320x320) | MIT (asset-forge) | lit bouton: the shift-strip lamp, tinted by stage |
| `synaptic_bouton_30_on_1.png` | 40x40 | 1851 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_on, Cycles 256 samples, master 320x320) | MIT (asset-forge) | lit bouton: the shift-strip lamp, tinted by stage |
| `synaptic_bouton_30_on_2.png` | 40x40 | 1824 | blender:hero (neural_cyber_synapse::synaptic_bouton_30_on, Cycles 256 samples, master 320x320) | MIT (asset-forge) | lit bouton: the shift-strip lamp, tinted by stage |
| `soma_body_260_0.png` | 272x272 | 24073 | blender:hero (neural_cyber_synapse::soma_body_260, Cycles 256 samples, master 2176x2176) | MIT (asset-forge) | cell body round the gear: membrane rim, dark interior |
| `soma_body_260_1.png` | 272x272 | 23508 | blender:hero (neural_cyber_synapse::soma_body_260, Cycles 256 samples, master 2176x2176) | MIT (asset-forge) | cell body round the gear: membrane rim, dark interior |
| `soma_body_260_2.png` | 272x272 | 24434 | blender:hero (neural_cyber_synapse::soma_body_260, Cycles 256 samples, master 2176x2176) | MIT (asset-forge) | cell body round the gear: membrane rim, dark interior |
| `vesicle_16_0.png` | 24x24 | 908 | blender:hero (neural_cyber_synapse::vesicle_16, Cycles 256 samples, master 192x192) | MIT (asset-forge) | upshift vesicle particle |
| `vesicle_16_1.png` | 24x24 | 897 | blender:hero (neural_cyber_synapse::vesicle_16, Cycles 256 samples, master 192x192) | MIT (asset-forge) | upshift vesicle particle |
| `vesicle_16_2.png` | 24x24 | 883 | blender:hero (neural_cyber_synapse::vesicle_16, Cycles 256 samples, master 192x192) | MIT (asset-forge) | upshift vesicle particle |

12 preview(s) written beside the masters.

The neuropil candidates (`neural_cyber_synapse_neuropil_haze_a` to `_d`, ComfyUI SDXL base 1.0 + refiner, seeds 370111 to 370114, then the recipe's defocus and seamless pass, CreativeML Open RAIL++-M) are masters only until one passes Tools · Asset check.
