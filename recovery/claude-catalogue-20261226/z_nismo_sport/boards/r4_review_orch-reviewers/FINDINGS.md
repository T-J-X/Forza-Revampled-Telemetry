# ZNismoSport board R4: re-check (orch-reviewers' own measurements, 2026-12-09)

**Correction to R3.** orch-reviewers' R3 spot-check named the area at 2168,1878 164x164 as "the chrome Z". It is not.
- `z_area_2x.png` (1740,1800 640x300 at 2x) shows that area is the **tyre-temperature gauge**.
- The over-cap pixels there are its orange live arc: `probe` 2172,1940 8x30 gives #E8A06A, 0.433, lit in all four states.
- The area at 1952,1971 is the tach's lit rpm base, also live.
- Retro's reading is right.

- **Chrome Z:** **yes**, under the cap. The Z body probes at p95 0.009 (1772,1858 40x24), and the submitter gives a static max of 0.18 over 1780,1820 280x160. The region's max of 0.74 is the needle.
- **Note, not a fail:** the tyre arc stays at 0.43 for as long as the tyre temperature is steady, so it behaves like a static mark in long runs. Consider the idle dim, or a lower arc level at steady state.
- **Strip (4.5:1 in 03, 7.7:1 in 04) and labels (2.5:1):** the submitter's figures, not re-measured.
- **Result: yes on the R3 noes,** on the figures above. The gear position is TJX's to choose, and the plate is still open.