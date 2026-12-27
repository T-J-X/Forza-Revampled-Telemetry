# CarplayIsland plates: stage 4 1:1 look check (Lead · Design, 2026-12-15): PASS, two checks carried to the first render
Evidence: tools\asset-checks\carplay_island\studio_env_key_1to1.png and v2_studio_env_stretch24.png; masters\studio_env_master.png measured in numpy (linear luminance).

| Line | Yes/No | Finding |
|---|---|---|
| Key strip and horizon ring give thin rims | yes | The studio is a clean diamond horizon ring, a chevron key and a soft-edged diagonal key strip on black. Those are the shapes that make thin bright rims on sapphire pieces, as on board R7. At 1:1 the key's edge is soft and even, with no banding. |
| No cabin structure in the reflections at 1:1 | yes, carried | The cabin residue, measured away from the key and ring (41 px clearance), is p99 0.028 and max 0.042, about 1/8 of the key's 0.342. Sapphire reflects about 7.7 % at normal incidence (n 1.768), so face-on it is 0.003 or less, which is invisible. Only at the grazing rim can it reach a few percent. **First render:** crop a lens rim 1:1 in preview-export. If curved cabin lines show in the rim, lower the cyclorama radiance from 0.3 to 0.15 and re-bake. |
| Studio never drawn as a surface | yes | It is used only as the OpticalGlass reflection and refraction source. |
| Cabin plate sharpness (SDXL artefacts, A2) | yes | It is used only blurred and desaturated inside the bake; no 1:1 artefact survives into the studio. |
| Rim brightness against R7 | carried | The 8-bit runtime PNG peaks at 0.342 linear. **First render:** the rims at glance must be at least as bright as R7's. If not, raise the kit's studio intensity, or use the EXR faces' HDR range, not a brighter texture. |

**PASS: CarplayIsland may code from day one.** The two checks above are judged on its first preview-export render.
