# RackFocus board r4: re-check (orch-reviewers' own measurements, 2026-12-09)

- **(1) Balance:** the linear-luminance centroid over 1220–2620, 1545–2045 is x 1737, **−183 px** from 1920. Left/right light is **5.5:1**.
  - History: r1 −294 px / 7.2:1, r2 −240 / 6.1, r3 −202 / 6.9.
  - It is better, and still left-heavy.
- **(2) Three depths at glance: no.**
  - At 1:1, `1.12`, `30` and `62` are visibly softer than the gear and `74` (`r4_crop_out.png`).
  - But 2.2 px is about 0.5 px at 960x540, so at glance plane 1 and plane 0 read as one. It is a 1:1 cue only.
- **(3) Plane 1 at or over 4.5:1: yes.** G 5.9:1 (2170,1850 110x70) and inputs 6.1:1 (2310,1830 150x110).
- **Gates:** gear 19.5:1 and speed 16.5:1, both yes. The G coin is as in r3, yes.
- **(4)** Every gate is yes. Balance and depth are design findings with no fixed threshold, so whether the board step passes is the category orchestrator's call.