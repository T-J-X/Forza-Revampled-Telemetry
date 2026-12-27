# Gt3RsApogee board v9.0 (992.2 digital: rs26, std26, my27): R0 (Lead · Design, 2026-12-15): HOLD
Evidence:
- `real_vs_board_rs26.png`, `versions_04_small.png`, `sector_v9.png`.
- `visual-review static` on states 01–04 of each version (maps in this folder).
- numpy diffs of 04 vs 05 and 05 vs 05b.
- The board shipped no check/ folder: no glance or static output.

| Line | Yes/No | Finding |
|---|---|---|
| Direction: TJX's 992.2 ask, "i want all" | yes | Three versions of one dash with a shared side-pod set: rs26 with the yellow tach ring and GT3 RS script, std26 with the white ring, centre speed and gear box, my27 with the tick ring. They read as one 992.2 family. The default version is TJX's call (rs26 proposed); I do not answer it. |
| rs26 ring at rest, dim | **yes, ruled** | A full-yellow static ring would be a burn-in slab. Rest dim plus a live yellow fill to the current rpm is right. **But** the lit fill must be the real saturated RS yellow: on the shift frame the whole ring goes pale cream, not the photo's yellow. Keep the hue saturated and step the brightness, not the saturation. |
| Known gaps (script, Porsche Next, tyre page for aero) | yes, accepted for R0 | Porsche Next is not OFL. There is no aero telemetry, so the tyre page is an honest stand-in. Log all three in RESEARCH.md as departures. |
| RL1 / golden rule | yes | The rev device is the tach's own ring and sector; there is no row. |
| RL15 | yes | The sector runs from live shift to limit. |
| RL20 | yes | rs26/my27 have a gear underline at the shift, std26 a gear box. |
| **RL4** | **no** | The limiter on phase is the shift picture: the same red sector at the same brightness, in all three versions. Most of the 04-vs-05 difference (7,110–9,514 px) is the needle and the speed digit moving, not the cue. This is the Bugatti v2.5 defect. |
| **RL13** | **no** | The strobe is red ↔ dark red (red on-phase px: rs26 1,929, std26 407, my27 186), and RL13 forbids a red flash. The area is small, so this is a colour fix, not a layout fix. **Fix, the same as your v8.3 pass:** on phase **white-hot** (core about #FFE8EC, sector only); off phase red-dark; the shift stays steady red; 10 Hz, lit on its first frame. |
| **Static ≤ 0.20 (RL18, the burn-in cap)** | **no** | Static p95 is **0.407 (rs26), 0.591 (std26), 0.591 (my27)**, with max 0.897. Over the cap in every version: the four side-pod rims and their scales (0.591, rims at 414x414), the tach's outer circle (std26/my27 0.591), the tyre-page speed numerals (0.591), the car outline (0.591), the GT3 RS script and the 1/min label (0.27–0.41), and the tach numerals (0.4–0.9). Static print may go to 2.5:1 contrast, no higher than needed. **Fix:** rims and scale ticks at or below 0.10; static numerals and labels around 0.12–0.18; the white is only for live readouts (speed, gear, pod values, needle). Run `visual-review static` with the sequence folder so shared digit strokes stop reading as static. |
| Glance gate | **not assessed** | No glance output was posted. Run gear 7:1, speed 4.5:1 and pod values 4.5:1 per version at 960x540. |

**HOLD.** Fixes for v9.1:
1. The static rims, scales and numerals under the cap, in all three versions.
2. Limiter on white-hot, off red-dark, sector only.
3. The rs26 lit fill in saturated RS yellow.
4. Post `check\` with glance, static and the 04/05/05b diff per version.

Re-check: the numbers above, plus the sector sheet.

## v9.1 re-check (2026-12-15): PASS
Re-measured by me, not taken from CHECK_v9_1.md.
- **Static: yes.** `visual-review static` on states 01, 02, 03, 04 and 06 gives p95 **0.164** in all three versions. What remains over the cap is shared stroke parts of the live gear and pod digits (12–419 px, the same strokes across states), not print.
- **RL4 / RL13: yes.**
  - On/off diffs: rs26 2,244 px, std26 618, my27 408, all in the sector only.
  - Red on the on phase: **0** px. White-hot on: 1,932 / 438 / 190 px.
  - Shift (steady red), limiter on (white-hot) and off (red-dark) are three different pictures.
- **rs26 sweep: yes.** Saturated #F2D31B, one colour, it grows with the revs and has no cream stage.
- **Glance: yes.** Gear 8.8–14.5:1, speed 8.6–14.4:1.
- **The dropped outline frame, the speed-free car page and the single G scale: yes.** These are cleaner than v9.0.
- **Nit, carried to code:** my27's shift sector is three thin red ticks. At 960x540 they are about 1.5 px each, so the gear bar carries RL12 alone. In code, thicken the lit sector ticks to at least 2 px at glance, or fill the sector band behind them.
- **Still TJX's:** the default version, and the 2026 vs 2027 close-up photos for a real-vs-board check of std26 and my27.

## v9.2 re-check (2026-12-15): PASS
Re-measured by me: static over nine states, and the 05/05b diff.
- **Rev device: yes, golden rule.** Ref 07's segmented shift-assist arc outside the scale is the real 992.2 device, in the tach's own ring zone, so it is not an added row. Stages 1, 2 and 3 build yellow → amber → orange; the shift adds the red end segment and the gear bar; the limiter is white-hot on and red-dark off.
- **RL13: yes.** On/off changes 864 / 849 / 877 px, one 20 px segment, with **0 red** on the on phase.
- **RL18: yes.** Static p95 0.196 / 0.194 / 0.194; what is over the cap is live digit strokes.
- **RL15: yes, with one code condition.** The red 9–10 wedge and the red ticks are drawn from `LIM`. In code they must come from the live limiter_rpm, so that a car with a lower limiter gets its wedge where its own limiter is, not a printed 9–10.
- **D16 ruling (rs26 idle "2" at 2.4:1 on the mustard ring):** do not flip to light numerals: the real RS is dark print on yellow. First make the numerals pure #000 with a slightly heavier stroke. If the "2" still measures under 2.5:1 at the 0.20 ring, **D16 is accepted** as a 0.1 shortfall on static print, logged in RESEARCH.md under this ruling.
- my27 is labelled a concept until TJX's photo is on disk. The default version stays TJX's call.

## v10.1 (992.1 GT3 RS, the Manthey Kit car), board R0 (2026-12-15): PASS
TJX's direction moved from the 992.2 (v9.x, now history) to the 992.1 RS. Evidence: `real_vs_board_v10.png` (ref 02 evo, TJX photo 12), `sector_v10.png`, and my own `visual-review static` over seven states plus the 05/05b diff.
- **Recreation: yes.**
  - The v8.3 dial with the Racing Yellow numeral ring from photo 12: mustard at rest, lit by the revs (my v9 ruling), with black numerals.
  - The left screen is the speedometer with tyres inside and fuel under it; the right screen is G-Force. Both are skewed like the real curved screens.
  - The scale is 0–10 with 5 at 12 o'clock and the red 9–10 hatch, as in ref 02.
- **Golden rule / RL1: yes.** One device: the outer yellow tick track, as passed at v8.3.
- **RL4 / RL11 / RL12: yes.** Stage 1 yellow, stage 3 amber with the sector dim red; the shift turns the whole track white-hot with a red/ink sector; the limiter is a white-hot sector and arc; the off phase is red-dark. The shift is never darker than the build-up.
- **RL13: yes.** Re-measured: 507 px change in the sector, about 45x24 px, with **0 red** on the on phase. The other 377 px that change, at x 2792, are the live lap time on the right screen, not the strobe.
- **RL15: yes, with the v9.2 condition kept.** In code the red 9–10 hatch and sector come from the live limiter_rpm.
- **RL18: yes.** Static p95 0.196 (mine) / 0.194 (theirs); the areas over the cap are live digits.
- **Static print: yes.** Ring numerals 2.6–3.7:1 with pure #000 and a 2.5 px stroke, so **D16 is not needed**; drop it from RESEARCH.md or mark it withdrawn.
- **Live text: yes.** Lowest values: fuel 4.7, speed 6.6, gear 12.7.
- **Nit:** on the left screen, "Tyres °C" sits on the scale arc between 100 and 250 and crowds the numerals. Drop it about 20 px into the dial or shorten it to "°C". This is a code-time tweak.
