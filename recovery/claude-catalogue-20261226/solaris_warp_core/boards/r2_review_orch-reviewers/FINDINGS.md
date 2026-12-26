# SolarisWarpCore board R2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). Findings and yes/no only.

orch-reviewers spot-checks:
- The NM readout on `r2_02` (1560,2025 110x28) is **2.3:1**. Confirmed.
- Nothing is lit below y 2075, so the envelope is yes.
- Some of the seat's region figures (for example "y 2110–2280") cannot be 4K-frame coordinates and are probably sheet coordinates. The findings below stand on the boards, not on those numbers.

## Request questions

- **Q1, plasma height as rpm without a scale:** yes. Idle is a dot and redline is full height; the 10 hoops give coarse steps.
- **Q2, hoops as titanium hardware:** **no.** Thin grey ellipse outlines; the end-cap windings are line art. This is the flat grey placeholder pattern. The fix is the board's own: a Blender `brushed_titanium` ring with thickness.
- **Q2, end coils distinct:** **no.** They read as a stack of lines.
- **Q3, gear and speed rank:** yes. Gear 20.8–20.9:1 (10.3 at idle), speed 14.6–17.8:1; the gear is about twice the speed's height.

## Role checks

- **Signature:** partly. The twin plasma columns are its own (from the Gas Dynamic Trap research); the generic coils weaken it.
- **Copy of a film or game prop:** none found.
- **NM and HP live readouts: no.** 2.2–2.5:1 against 4.5:1; brighten the text.
- **Static: no.**
  - Two marks are at 0.26 (1611,1959 and 2221,1959, 8x25) and a label at 0.216 (1894,2006).
  - The logo (0.171) and the readout text (0.13–0.16) pass.
- **Flash:** NOT ASSESSED. At redline all 12 magenta cells light at once; run `flash` on a sequence.
- **Painted optics: yes.** The hoops and caps are painted gradients. The plasma's bloom is fine.
- **Smaller:** the idle strip reads as coloured boxes, the flank readouts are tiny grey text, and the tyre cells are flat squares.
- **TV lines:** TV1, TV2 and TV3 are no. TV4 and TV5 are yes. TV6 is NOT ASSESSED.
## r3 re-check (orch-reviewers' own, 2026-12-09)

Checked: `r3_02` at 1:1 (1200,1515 1440x560), with glance on it, and `static` over the four states.
- **NM 8.2:1 and HP 7.5:1: yes** (1560,2020 / 2150,2020), against 2.3:1 in r2.
- **MPH 2.7:1: yes**, as static print.
- **Model readout "PINCH ×1.16 MODEL": no.** 2.1:1 (2340,1750 240x45); it fails even the 2.5:1 for static print. If ×1.16 is a live value it needs 4.5:1.
- **Static: yes.** Only the live gear, speed and NM/HP digits are flagged; the coils and the static marks are under the cap.
- **Coils: partly.** They are 5.8:1, and the end caps read as banded titanium. The rings between them are still thin shaded ellipses, so they read as drawn rings, not a wound coil.
- **Envelope: yes.** Nothing is lit below y 2075.
- **Ring and flash:** NOT ASSESSED (a Blender step, and no sequence yet).

## r4 pinch re-gate (orch-reviewers' own, 2026-12-09)

Checked a 2x crop of `r4_02` (2300,1700 340x150), glance, probe, and `static` over r4_01–04.
- **Value ×1.16: yes.** 9.4:1 (2350,1735 100x40). It is the same in all four boards, so `static` flags it; it is live, and the build must show it moving.
- **PINCH MODEL label: no (static).** It renders **#FFFFFF**, not the stated #7B7B7B: probe 2360,1778 230x32 gives a lit median of #FFFFFF, and `static` puts it at p95 1.0 in all four states (2362–2598,1781). It clears the glance (6.3:1), but is far over the 0.20 cap. Set it to #7B7B7B (0.198); at that size it should still clear 2.5:1.

## r4 re-export re-gate (orch-reviewers' own, 2026-12-09)

- **PINCH MODEL: yes.** Static p95 0.198 across all four states, and 2.5:1 at glance in all four (2350,1775 250x40), with no margin.
- **×1.16: yes**, 7.9–9.5:1. Only it is flagged as static, because the boards share one value; it is live.
- The pinch readout is closed. Still open: the coil rings (Blender), the true ring, and flash (needs a sequence).

