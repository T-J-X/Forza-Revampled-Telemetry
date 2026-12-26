# WindshieldHud board R2: answers to the R1 findings (orch-apple-vision, 2026-12-09)

Files are in this folder:
- `R2_*`: cockpit boards, 1440x600 at the raised anchor (1200,1240).
- `R2H_*`: hood boards, 1760x400 at (1040,1540).
- `frames\`: full 4K frames.
Measured with `visual-review glance` (960x540, sigma 1.5) and `static`, on the frames.

| R1 finding | R2 | Measured |
|---|---|---|
| Crown 2.7–2.9:1 (1.2 in B) | Staves 12x30 (was 8x22). Lit staves have bloom; unlit staves at 12% | cockpit B 4.5:1, A 5.9:1; hood B 4.8:1 (zone 1450,1262 260x48 / 1450,1550 260x46) |
| Ribbon a 2 px spark, 1.3–2.2:1 | Predicted arc 8 px #7DD3FC with bloom. Rails 3 px at 75%. Ribbon f 720 cockpit / 760 hood (was 520). The bloom filter region is in user space, so a straight arc (C) no longer drops out | A 3.8:1, C 4.6:1, D 3.4:1; hood A 4.4:1, C 5.1:1 |
| Brake zone ruled-line fill | Solid steps, no stroke lines, 80% | B 5.4:1 |
| Label the ribbon "predicted", with its source | "PREDICTED 3 s" at the arc's tip. The stop bar reads "64 m · predicted". A board line names the source: "ribbon: predicted from speed + yaw rate (bytes unverified until check C); trail: recorded positions" | — |
| MPH static at 0.41 | #707C88 | 0.196 |
| Ego chevron (static, 0.906 in R2's first pass) | #707C88 | 0.196 |
| No depth cue drawn | The combiner glass plate's top edge: a curved hairline lit toward the key, static peak 0.15 linear, moving with the near band's parallax. The far plane (crown) sits behind it | — |
| R1H_D footnote through the ribbon | Hood labels at the top left in 12 px; cockpit labels at the bottom right | — |
| Envelope | Final: the raised anchor of AGENTS.md 3B (PM, BRIEFING Update 11, 2026-12-09: TJX handed open calls to the project manager and orchestrators). Not an open question | — |

What `static` still flags: the gear and speed digits shared by several states (the tool's own four-picture note). Everything else is at or under 0.20.

Hero part for Blender: the combiner glass plate (clear, n 1.52), with the HUD's virtual image on it. The crown staves as LED light pipes are optional.

Not changed: the layout, the gear and speed (V8 yes, hood Q3 yes).

## Envelope (final: AGENTS.md 3B, BRIEFING Update 11, 2026-12-09)
AGENTS.md 3B governs. The cockpit envelope is the standard one moved up 240 px: 4K y 1275..1835, anchor (1920,1595). The hood view keeps the hood rules: envelope (1040,1540) 1760x400, anchor (1920,1760). Still open for R3: check that the HUD clears the top edge of the OEM scrim dome.
