# Lightpainter board R2 (2026-12-16)

Files: `out/R2_<state>.png` (full 4K frames), `out/R2_<state>_env.png` (envelope at 1:1 with the board label above), sheets `out/R2_sheet_cockpit.png` and `out/R2_sheet_hood.png`. Source: `src/r2_board.py` (board tool on the FH6 drive, not in the repo). States: A rest (cruise), B build-up, C shift, D limiter, E drift + braking, F tripod re-placed (cockpit only). Board car: 8,500 rpm limiter, shift at 0.97 (8,245 rpm).

## What changed from R1 (orch-reviewers' "Open before Blender")

1. **Trail as lit light.** Each segment draws one car's exposure: a pair of lamp lines inside a lit body with a soft halo, its own cross-section, no bloom. Max blend (the requested kit `BlendMode::Max`), alpha cap 160. Width = speed: 0.28 s × v metres, clamped 4 to 13 m, then f ÷ depth (13 to 55 px across the frame). Fade by distance driven only (to 0 at 2,048 m). The 2 km fills the viewfinder: six stacked switchbacks drawn on a slope that faces the tripod (pitch 38°, f 1978.18 px), as at Stelvio.
2. **Static marks at 0.15** relative luminance (corner marks, rail, ticks, −3/−2/−1/0, MPH, the hollow 0-to-limiter box and the dark chevron). Caption at 0.19 (live). `visual-review static` over A–D: every mark 0.150; the only areas over the cap are the board's shared trail history and shared digit strokes (artefacts of four stills).
3. **Timer** "1′21″ · 2.0 km" at cap 22 px (Saira 500), clear of the corner mark.
4. **No blades.** The nine-pod strip is gone (rev-limiter spec §7: "Carry the cue in the stroke and the shutter"; RL1, no straight row of pods).
5. **Hood** keeps altitude (curtain), braking (red lamp pairs), the split and the stars; flatter camera (pitch 9°), same world ring (DGM12: one memory, two cameras).
6. **Axle split and drift** drawn (E): the newest 200 m split into front and rear axle trails at 6 × L sin β (L 2.7 m MODEL, β 31°: 8.3 m), with a lit caution hatch between them and the label "SLIP 31° · ×6".
7. **Full 4K frames** exported.

## The rev indication, built into the form (spec §7, RL1–RL20)

The concept's own devices: the light painting's **pen head** (the lamp at "now") and the **viewfinder's exposure rail** (a camera's meter, stops = log2(rpm ÷ shift), −3 to the limiter). No foreign row.

| Stage | Threshold (Signals) | Part of the form that carries it |
|---|---|---|
| Rest | below 0.75 × shift | Rail cursor only, dim (0.19). Pen head is the plain lamp at the trail's own level. |
| Build-up | 0.75 × shift (stage 1, −0.415 stop) | Rail fill lights from −0.415 stop to the cursor in primary, brightening; the pen head grows an 18-point diffraction star (nine-sided aperture) whose length follows the stops. |
| Shift | shift_rpm (0 stops) | Steady, 0 ms attack: rail fill, cursor and the 0-to-limiter box take the shift colour; the pen head and the last 80 m of stroke turn shift violet with the full star (the brightest the head ever shows, RL11); the gear numeral turns shift violet (RL20 steady cue at the gear). Nothing pulses. |
| Limiter | on_limiter (0.985 / 0.975 fallback) | Only the over-range chevron ">" at the rail's end, beside the gear, strobes white-hot 10 Hz 50% duty, lit on its first frame, 40 px tall (≤ 42, RL13), no red. Everything else holds steady. Reduced flash: a 2 Hz breath at 40% depth. HeroGear pulse not drawn (RL20: strobe beside the gear, not both). |

Red appears only for braking (lamp pairs go red, brake-onset stars). The rail carries no printed red (RL18).

## Decisions asked of the board (RESEARCH.md §9)

1. Scale end: −3 stops to the limiter, over-range chevron beyond; "+" positions never drawn.
2. Brightness: throttle (0.62 + 0.38 × throttle); physical dwell stays a `config.extra` option.
3. Split: ×6, near 200 m only, labelled.
4. Camera: tripod fixed in the world; re-placed with a 300 ms ease when the head nears the frame edge (F shows the same ring from the new place: near legs move far more than far ones, the parallax proof).
5. Best-lap second exposure: not in v1.

## Open

- Kit `BlendMode::Max` (shared code, coordinator) and the dash-private 1,024-node ring with arc length.
- Plates next: dark-frame grain (ComfyUI, ≤ 2%), 18-point star and cross-section LUT (asset-forge calc), and a Blender plate for the viewfinder rail and corner marks (machined, unlit) to replace the shutter blade sprite, which has no part left.

## R2.1 (2026-12-16, Lead · Design R0 hold on RL4)

The limiter has its own steady picture, so D with the strobe off is not C: the exposure clips, the pen head burns white-hot (a white core over the violet star) and the rail's 0-to-limiter box fills white, both steady. The chevron beside the gear stays the only strobe (40 px, 10 Hz, white, lit on its first frame); its off phase is a violet outline, never a dark gap. Frames: `out/R2_D_limiter_off.png`, `R2_D_limiter.png`, hood `R2_HD_limiter_off.png`, `R2_HD_limiter.png`. Sheet `out/R2_1_limiter_sheet.png`; diffs `out/diff_C_Doff/`, `out/diff_Doff_Don/`.
