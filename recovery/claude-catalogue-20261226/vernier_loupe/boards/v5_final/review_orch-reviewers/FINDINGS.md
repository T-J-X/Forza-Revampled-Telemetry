# VernierLoupe v2 Penpot final: spot check (orch-reviewers' own, 2026-12-09)

The submitter needed no review; this checks only the two v4 fixes, on `full\final_cockpit_0{1..4}*.png`. Positions were taken from a 2x crop of 02 (1380,1780 380x240).

- **Speed index: yes.** It is dim cyan, p95 0.081 (1560,1925 10x35).
- **MPH label (1605,1895 70x30): no.** 2.1 / 2.3 / 2.1 / 2.3:1 across 01–04. Bold #6E7378 (0.165) is still under 2.5:1 at 960x540. Either go to about #7B7B7B (0.198) or increase the size by about 15%.
- **mph tick tape (1430,1920 270x50): no** in 01, 02 and 04 (1.3–1.9:1); 2.7:1 in 03. The ticks are thin, short and sparse, so the tape blurs to about 0.02–0.05 at glance.
- **Ruling (STATUS.md):** scale ticks count as static print. Use taller or brighter major ticks, about every 10 mph, so the tape reads as a scale.
- The submitter's 8-state static check (every area over 0.20 is a live numeral stroke) was not re-run.