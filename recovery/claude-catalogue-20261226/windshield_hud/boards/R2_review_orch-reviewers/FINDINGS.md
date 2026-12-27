# WindshieldHud board R2, cockpit (raised) and hood: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3D, Sonnet). Findings and yes/no only. The cockpit envelope is the PM's 3B raised one (about y 1275–1835).
orch-reviewers re-ran two zones itself:
- the crown over the sky (`R2_E`, 1440,1270 1000x50): **1.1:1**;
- the ribbon in `R2_C` (1780,1680 270x140): **1.6:1**.
Both confirmed.

| R1 / R1H finding | Fixed |
|---|---|
| Crown, dark ground (3:1 graphic) | **yes, with a gap**: A, C and D are 4.7–5.5:1, but B is 3.0 (cockpit) and 3.2 (hood), under the claimed 4.5 and 4.8 |
| Crown over the daylight stand-in | **no**: 1.1:1 in both views; there is no keyline on the crown |
| Ribbon contrast | **partly**: B 4.8 and 6.3, and D 5.2 and 3.6, but A is 2.5 and 2.8 and **C is 1.6:1 in both views** (R1's own complaint). The claimed A 3.8 and C 4.6 do not reproduce with full-ribbon zones |
| Ribbon reads as a road map | **partly**: an arc between rails in A and D; in C a short vertical stub with the rails fading out |
| MPH and chevron static | **yes**: 0.196. The hood chevron has a max of 0.580; check it |
| "Predicted" label | **partly**: present but unreadable at 1.0:1 (1640,1672 150x20), and it sits on the ribbon's glow. The source line (2198–2623, 1800–1830) is legible |
| Ruled stripe fill | **yes**: the brake zone is solid |
| Footnote collision | **yes** |
| Squint | NOT ASSESSED |
| Depth drawn | **partly**: one hairline (1285,1332 1275x2, 0.15), lost over the sky |

## Gates

- **Gear:** 18.6–18.7:1. **Speed:** 16–17:1. Both yes.
- **Over the sky:** the cockpit gear is **3.4:1, no**; the hood gear is 8.7:1; speed is 7.5–7.9:1, yes.
- **Envelope:** the crown spans y 1285–1332 and the rails end at about 1818, inside the raised envelope. Yes.

## TV lines

**TV1, TV2, TV3, TV6:** no. **TV4:** partly. **TV5:** yes as an idea (it overlaps TeslaAdas in function).