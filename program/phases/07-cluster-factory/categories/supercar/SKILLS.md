# Supercar evidence and tools

Use the [project tool map](../../../../../SKILLS.md) and [phase workflow](../../CLUSTER_PROMPT.md). A skill file describes a procedure. Confirm the executable, connector, inputs and available lane separately.

## Check the production display

- Use [hardware parity](../../../../../.claude/skills/automotive-hardware-parity/SKILL.md) before drawing. Match model year, trim, menu, units, gear, revs and exposure. Record the source pixel scale. Check case, glyph width, glow and the position of the red band on the actual screen.
- Fit a dial to independent landmarks. Keep several marks out of the fit to test registration. For a tunnel, compare the near and far band widths and the position of the moving tip. On the 720S, follow the fold through the hinge and recheck the strip at its final angle.
- Retain the original OLED black and menu colour. The four AMG menus default to red except for electric-blue Supersport. Record a deliberate change on an inspired board. The GT3 RS is a recreation in both the current [spec](../../../../../crates/fh6-clusters/src/clusters/gt3_rs_apogee/spec.md) and build table. Use the 992.1 photographs.
- Check real metal and lit glass with [film-grade hardware](../../../../../.claude/skills/film-grade-hardware/SKILL.md) and the existing [Blender recipe procedure](../../../../../.claude/skills/blender-hero-assets/SKILL.md). Separate the direct light, return and display ink before changing a reflection.

## Produce a reviewable comparison

1. Confirm the board version, R0 scope, private source hashes and usage rights. Keep sources, marks, logos, car models and fonts attributable. Use existing [texture recipes](../../../../../.claude/skills/comfyui-hero-textures/SKILL.md) only with the matching inputs. Preserve every rejected or superseded set separately.
2. For an offline board, use the project’s [visual review tool](../../../../../.claude/skills/fh6-visual-review/SKILL.md) with `render-svg`. Inspect the 4K result at native size and use `glance` at 960 × 540. An offline drawing leaves the Penpot and R0 checks open. Keep the source, measurements, tool version and failures with the private proof.
3. Compare held shift, limiter, release, top gear and the first upshift frame with [the motion audit](../../../../../.claude/skills/driver-glance-and-motion-audit/SKILL.md). Check the still and flashing regions separately. Use [the optics audit](../../../../../.claude/skills/optical-oled-physics-audit/SKILL.md) for reflections, static ink and exposure.
4. Run the matching Rust filter from the root, for example `cargo test --locked -p fh6-clusters --lib amg_mbux_supersport`. Verify the named tests ran. For a recipe, use the corresponding `asset-forge` filter and inspect the output files independently. Record missing coverage, native timings, golden comparisons and panel checks separately. A CPU proof supplies no GPU timing.
