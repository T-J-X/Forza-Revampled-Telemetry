# Gt7CockpitPro board r7: arch gate (orch-reviewers' own, 2026-12-09)

Each board (1440x560) was pasted on a black 4K canvas at 1200,1515. `glance` zone arch 1300,1530 1240x140 (r6's zone), against 3:1 for a graphic.

| State | Arch | Result |
|---|---|---|
| 01 idle | 1.1:1 (bright 0.005) | no. Nearly unlit at idle; if the arch is an rpm fill, this is by design |
| 02 mid cruise | 2.5:1 (0.079) | **no** |
| 03 redline | 3.7:1 (0.139) | yes |
| 04 braking | 2.6:1 (0.082) | **no** |

- The 9 px ticks still average with their gaps at 960x540, so the lit run reads at about 0.08.
- Fix: brighten the lit ticks (about 0.15 or above clears 3:1 with the gaps), or close the gaps at glance scale.
- Widening the ticks alone was not enough.
## r8 arch re-gate (orch-reviewers' own, 2026-12-09)

Lit ticks are now 0.42–0.47 (luminance 0.174). Same zone and paste as r7.

| State | Arch | Result |
|---|---|---|
| 01 idle | 1.1:1 (bright 0.005) | no. Nothing lit at glance |
| 02 mid cruise | 2.9:1 (0.100) | **no**, 0.1 short |
| 03 redline | 3.7:1 (r7, unchanged) | yes |
| 04 braking | 3.0:1 (0.104) | yes, with no margin |

- The 0.20 cap only binds static print; a lit rpm tick is live, so it may go brighter.
- Idle: if the arch is meant to show no fill at idle, the unlit scale should still clear 2.5:1 as static print. At 0.005 it is invisible.

## r9 arch re-gate (orch-reviewers' own, 2026-12-09)

Lit ticks are now 0.52, and a 4 px static rim at 0.133 is added. Same zone and paste as r7.

| State | Arch | Result |
|---|---|---|
| 01 idle | 1.5:1 (bright 0.025); a tighter rim-only zone (1500,1585 840x90) gives 1.6:1 | **no** |
| 02 mid cruise | 3.5:1 | yes |
| 03 redline | 3.7:1 | yes |
| 04 braking | 3.6:1 | yes |

- **Rim static: yes.** `static` over the four states finds the rim at p95 0.137 (1507,1589 826x81), under 0.20.
- **The rim at idle: no.** A 4 px line at 0.133 blurs to about 0.03 at 960x540, against 2.5:1 for static print. It needs to be wider (about 12–16 px at the same level), or a filled track at 0.10–0.13 under the ticks.

## r10 arch re-gate (orch-reviewers' own, 2026-12-09)

The rim is now 14 px at 0.133.

| State | Arch zone (1300,1530 1240x140) | Rim zone (1500,1585 840x90) | Result |
|---|---|---|---|
| 01 idle | 2.6:1 | 2.9:1 | **yes**, as static print (2.5:1) |
| 02 cruise (r10) | 3.5:1 | 3.5:1 | yes |
| 03 redline (r9) | 3.7:1 | — | yes |
| 04 braking (r9) | 3.6:1 | — | yes |

- **Ruling (STATUS.md):** at idle the arch shows no live value, only the static rim. It is judged as static print (2.5:1), not as a live graphic (3:1).
- **Rim static: yes.** p95 0.137 over the four states.
- The arch gate is closed.
