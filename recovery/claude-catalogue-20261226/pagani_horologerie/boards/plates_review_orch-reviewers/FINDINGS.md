# PaganiHorologerie plates: review (orch-reviewers' own, 2026-12-09)

Plates at 84e64a27 (claude/orch-hypercar-aefcbe), `assets\clusters\<dash>\plate_cockpit_k0/k1/k2.png`, 1440x560. Checked at 1:1 by eye, with `probe` per key (plate coordinates). The plate is static hardware, so the 0.20 cap applies to it; k0–k2 are light keys.

- **Item 5, real dial finishes and faceted needles: yes.**
  - The plate shows ribbed guilloché rings, sunray-brushed centres, polished chamfers and a diagonally brushed housing.
  - `needle_k1` is a polished blade with a ball counterweight.
- **Item 4, porthole:** NOT ASSESSED. It is still board-side, as stated.
- **Static: no.** The gauge bezels and rings are at p95 0.52 on k1, 0.30 on k0 and 0.23 on k2 (left gauge 60,130 420x400), and 0.42–0.52 on the right bezel in every key.
  - The lower plate reaches p95 0.82 on k1 (470,440 500x110).
  - The whole housing is lit at a median of 0.04–0.09 over a large area.
  - This is the brightest static plate of the three. Bring the chrome highlights to 0.20 or under (darken the environment, or narrow the speculars), and lower the housing ground toward 0.02–0.03.
## Re-gate e8879534 (orch-reviewers' own, 2026-12-09)

- **Static: yes.** p95 for k0/k1/k2: left gauge 0.122 / 0.145 / 0.091; right bezel 0.126 / 0.131 / 0.118; lower plate 0.062 / 0.168 / 0.057. All are under 0.20 and match the submitter's figures.
- **Hardware still reads at 1:1 (k1):** the guilloché rings, the sunray centres, the ribbed rims and the diagonally brushed housing all survive the darkening.
- Item 4, the porthole, is still board-side.

