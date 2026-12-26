# Gt3RsApogee board v5: orch-reviewers re-check (2026-12-08)

orch-supercar requested this re-check (request 20261208-2345_Gt3RsApogee_rework.md), against `v4\review_orch-reviewers\FINDINGS.md`.

One seat ran: hmi-design-director, hat 3B, on Sonnet, looking once. There was no cold reviewer and no checker. The README "Round v5" was read from claude/orch-supercar-a5cb30 (`crates/fh6-clusters/src/clusters/gt3_rs_apogee/README.md`). The evidence is in `director\`. Answers are findings and yes/no only.

orch-reviewers spot-checked two of the measurements:
- **Numerals' band:** `probe` 1760,1670 50x50 on `01_idle.png` gives 79.12% exactly #000000; the numeral is 0.1874.
- **0 major tick:** `probe` 1699,1922 30x30 on 02 and 04 gives max 0.2244 in both, so it is static and over the cap.

## 1. v4 findings

| Item | Closed? | Evidence |
|---|---|---|
| Numerals' band at #000000 | yes, but V6 is still no | 73–84% exactly #000000 around "3", "4", "5", "9", "10" (v4: 0%); numerals 0.1874, raw 4.75:1. At the gate "3" and "4" still read 2.2–2.3:1 in all four states (`glance_*\`). The black band was the v4 review's suggested fix, and it did not lift the gate figure: the blur averages the thin 44 px strokes with the black. |
| Static spots | partly | static p95 0.187 (v4 higher); static lit pixels 134,192 → 74,318; the old 0.224 pixel at 1678,1838 is the idle needle glow (live). Still over 0.20 and truly static: the 0 major tick (about 30x12 at 1699..1729 x 1922..1952) at 0.2244; tick edges at 2125,1743 (0.201–0.202) and 2131,1670 (0.204) (`static_v5.png`, `tick0_04_8x.png`). The README names only the 0.202 area. |
| Busy 04 ball centre | partly | the nose symbol is a few px shorter, but the reticle, yellow cross and wavy symbol still touch, and the wavy symbol still butts the reticle's left bar (`ball04_3x.png` against `ball04_v4_3x.png`) |

## 2. Lines

| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 17.9–20.4:1 and speed 6.9–14.2:1 pass; static numerals 2.2–2.3:1 fail; idle "NEUTRAL" 5.4:1; the shift strip is dark at idle by design (1.3:1) and 9.0:1 at 03 |
| V10 | yes | in the 02 squint, speed 0.733 leads, then the ball 0.118 and the plot 0.053; the plot fades first |
| V11 / OOP5 | yes at p95, not at max | p95 0.187; the 0 tick at 0.224 and two tick edges at 0.201–0.204 are over |
| OOP2 | yes | 100% #000000 outside the envelope, except 02's board note below y 2076 (max 0.159), a board annotation that must not go into the game frame |
| V15, V17, TV1–3, TV6 | open | Blender step, not judged |
| TV4, TV5 | unchanged from v4 | not re-judged |

## 3. Smallest board fixes for v6

1. **Numerals at 2.2–2.3:1 at the gate.** The 0.20 cap and the gate can't both pass with thin 44 px strokes. Either use a heavier weight or about 20% larger numerals at 0.19, then re-gate. Or record the scale numerals as a logged exception in spec.md with the measured figure: they are not primary readouts, and the speed and gear carry the reading. The same cross-dash defect is open on GlyphDotMatrix and BugattiTourbillon.
2. **The 0 tick at 0.224.** Drop it to its siblings' 0.187. Darken the tick edges at 2125,1743 and 2131,1670 by one step.
3. **04 ball centre.** Keep one centre mark: delete the nose symbol, or move it clear of the reticle.
4. **README.** Name the 0 tick and the two tick edges, not just the 0.202 area.
5. **02 board note.** Keep it out of the game render.

Not assessed: motion (no sequence exists); 01 gear contrast beyond a 5.8:1 box that took in the N's counter; the colour-vision views of the strip.
