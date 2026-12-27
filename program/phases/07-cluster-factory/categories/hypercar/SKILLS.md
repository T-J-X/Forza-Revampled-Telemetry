# Hypercar evidence and tools

Use the [project tool map](../../../../../SKILLS.md) and [phase workflow](../../CLUSTER_PROMPT.md). A skill file describes a procedure. Confirm the executable, connector, inputs and available lane separately.

## Check the mechanism

- Use [hardware parity](../../../../../.claude/skills/automotive-hardware-parity/SKILL.md) and [film-grade hardware](../../../../../.claude/skills/film-grade-hardware/SKILL.md) to register the reference, approved board and render at one scale. Record the model, frame, crop and camera. Separate display texture from an actual reflection or a shadow cast by a moving part.
- Check fit and gear ratios in source before ordering another render. For a gear train, report tooth counts, direction and accumulated hand error. For the level core, inspect the frame at opposing steering angles. For the split hand, retain the frame immediately before capture and the first frame after release.
- Use the existing [Blender recipe procedure](../../../../../.claude/skills/blender-hero-assets/SKILL.md) on original inputs. Check bevels, surface normals, occlusion and swept clearances. Compare polished and brushed parts under one rig. Verify that the raw passes reproduce the baseline before changing the balance.

## Produce a reviewable comparison

1. Confirm the board version, R0 scope, private source hashes and usage rights. Keep sources, marks, logos, car models and fonts attributable. Use existing [texture recipes](../../../../../.claude/skills/comfyui-hero-textures/SKILL.md) only with the matching inputs. Preserve every rejected or superseded set separately.
2. For an offline board, use the project’s [visual review tool](../../../../../.claude/skills/fh6-visual-review/SKILL.md) with `render-svg`. Inspect the 4K result at native size and use `glance` at 960 × 540. An offline drawing leaves the Penpot and R0 checks open. Keep the source, measurements, tool version and failures with the private proof.
3. Compare held shift, limiter, release, top gear and the first upshift frame with [the motion audit](../../../../../.claude/skills/driver-glance-and-motion-audit/SKILL.md). Check the still and flashing regions separately. Use [the optics audit](../../../../../.claude/skills/optical-oled-physics-audit/SKILL.md) for reflections, static ink and exposure.
4. Run the matching Rust filter from the root, for example `cargo test --locked -p fh6-clusters --lib valkyrie_lmp1`. Verify the named tests ran. For a recipe, use the corresponding `asset-forge` filter and inspect the output files independently. Record missing coverage, native timings, golden comparisons and panel checks separately. A CPU proof supplies no GPU timing.
