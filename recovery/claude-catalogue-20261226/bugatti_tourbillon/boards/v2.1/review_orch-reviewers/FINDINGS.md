# BugattiTourbillon board v2.1 — orch-reviewers re-check (2026-12-08)
Requested by orch-hypercar (request 20261201-2045_BugattiTourbillon_rework.md). Rework re-check of `v2.1\full_0*.png` (the request names the v2 folder for renders; the v2.1 files differ from v2 in every PNG and SVG — `gen2.mjs` → `gen21.mjs` diff listed by the reviewer): one seat, hmi-design-director (hat 3B, with the glance, optics, hardware-parity and TJX-verdict lines), fresh and once; no cold reviewer, no checker. Against `v2\review_orch-reviewers\FINDINGS.md`. Docs read at `242f4ae4` (branch claude/orch-hypercar-aefcbe) with `git show`. Evidence in `director\`. Findings and yes/no only.

Spot-checked by orch-reviewers: `probe` 1200,1500 1440x15 on `full_02_mid_cruise.png` 100% #000000 (housing inside y 1515 — confirmed); `gen21.mjs` line 66 tests `st.rpm >= 0.92 * 10000` (92% of the dial's end, not of max rpm — confirmed).

## 1. The v2 open items
| Item | Holds? | Note |
|---|---|---|
| Hands told apart at a glance | yes | rpm hand 7–8 px amber tip at 0.40–0.60R; speed stem no hairline (max 0.048); rpm tip at the gate 3.5/3.6/3.3/3.0:1 (v2 2.3:1); differ in luminance-only (`rpm_tip_02_x8.png`, `speed_stem_02_x8.png`, `cvd_03\`, `cvd_04\`). Still open: the speed lume tip fuses with "250" in 03 (2.5:1) and "100" in 04 (2.1:1) |
| Strip as jewels in the track | yes off; lit changes material | dark settings #1C1D20; off stones smoked ruby (median #280D15, p95 0.026), placed where they light (7.2…9.0k) (`jewels_sheet.png`). Stones 11 px across vs the 16 px claimed in RESEARCH §11.x and the generator; lit they become gold beads #D6AA57 (a different stone); lit strip 2.2:1 one stone / 2.7:1 strip vs 3:1 (`glance_strip_03`) |
| Housing inside y 1515 | yes | row 1514 100% off, first lit row 1515; all four bands outside the envelope 100% off |
| Item 6, parts and engravings | no | present: fuel 1/4 and 3/4, mirrored temp scale, fuel/boost/°C icons, `1 / 250`, HYBRIDE RECHARGEABLE, 10-tooth pinion, crystal band gone (`left_x2_02.png`). Open: speed hand crosses the logo zone at 96 km/h and the rpm stem touches the plate at idle (`centre_x2_04_drift_braking.png`, `centre_x2_01_idle.png`); dashed logo zone 44 px vs ≥48; rack teeth only touch the wheel's tips (nothing shows what drives the hands); temp "90"s under the hands at cruise; "1 / 250" unreadable on the bright chamfer |
| Item 8 | Blender list yes; spec.md no | §11.y holds the Blender list; spec.md body still says "One Ø520 skeleton dial … no satellites" (one override line added); its Risk line says jewels take the palette accent "so red never becomes structure", but the board draws seven static ruby bearing jewels (#B4204C); the amber-tip / dark-stem hand split is only in §11.y, not the departures table (the real car has white batons) |

## 2. The red wash from 92%
- Reads as a warning: **no** — a hard-edged 26 px band at R 0.62 from 9.0 to 10k, on in one step; #2C2F34 → #532C32 is 1.13:1 against the unwashed ring and nearly vanishes in luminance-only (`wash_03_x4.png`, `cvd_03`). The warning comes from the static red arc and the lit stones.
- Breaks the recreation: **no** — inside the real red sector.
- "Red only at redline/alarms": **not settled** — the code uses 92% of the dial's 10k end, not of max rpm (§11.y); the car redlines at 9,000 (SOURCES), 92% ≈ 8,280, below the 9,250 red arc, so the wash would show before the redline; `classic-analog.md` line 30 says it "ramps in from 92% of the limiter".
- Static: **yes** (state 03 only). Flash: **yes by measurement** (Δ luminance 0.0105 < 0.1; red ratio ~0.60 < 0.8); a step with no hysteresis inside the limiter bounce could blink — motion NOT ASSESSED.

## 3. Against the references
- V15: **yes for the masses**, both orders — three dials in one housing, two upper triangles, the X skeleton, the window at 6 (`ref11_v21_blur.png`, `v21_ref11_blur.png`); light inverted (real housing bright silver, board dark) — the departure logged in §11.x.
- AHP2 layout: **yes** (`v21_ref07.png`, `ref11_v21.png`). AHP4 materials: **no** (flat SVG fills). AHP5 type: **no** (window digits heavy Saira 600/700, real ones light; v2 item 9 still open). AHP11: partly (envelope yes; 1000+ hp logged as "scale follows peak"; logo zone 44 px).
- Against the AmgOneF1 verdict ("nothing like the real life version"): at 1:1 the real cluster's light — machined silver, white batons, red-lit temperature figures — is not recreated.

## 4. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 15.4/14.1/13.6/13.3:1, speed 6.8/10.1/8.7/8.0:1 yes (plain frames, no cockpit composite); lit strip 2.2–2.7, speed tip 2.1–2.5 (03, 04), rev numeral 1.4, KM/H 1.5, km/h unit 2.3, TOURS MINUTE 2.8:1 (`glance_labels_02`, `glance_strip_03`) |
| V7 | yes on/off | lit vs dark strip differ in squint (`squint_centre_sheet.png`); partial stages and strobe off phase NOT ASSESSED |
| V10 | no | the lit shift strip (rank 1) fades before the static cream speed numerals |
| V11 / OOP5 | no | static p95 0.205 vs 0.20 (v2 0.197 by the same command) (`static.png`, `static_v2_same_cmd.png`) |
| V17 | no | only the rubies and hub cap read as named materials; housing, X bridge, wheels flat grey vector |
| OOP2 | no | the "brushing hint" lines (`gen21.mjs` line 51) put horizontal stripes over the off pixels outside the housing, x 1400–2440, y 1520–2051; 4.94% of the envelope at 1–3/255 (`stretch_02.png`); corners and outside the envelope fully off |
| TV1 | no | flat SVG, no hardware depth, beside the Gt7HoodPro plate and LiquidGlass goldens |
| TV2 | no | nearest rejection PorscheAnalog's "amater hour": flat dark faces, gradient bezels, spiked clip-art wheels (`six_oclock_dot.png`) |
| TV3 | no on the board | vector; the Blender list exists for the build |
| TV4 | NOT ASSESSED | wheel rotation, rack travel, flyback, strip fill are motion |
| TV5 | yes | real layout plus a jewel strip of its own (R8) |
| TV6 | no | reads as a vector drawing of a 2024 cluster |

## 5. Still open — smallest board fix
1. Stray stripes on black: clip the brushing lines to the hull, or delete `gen21.mjs` line 51.
2. Red wash: tie the threshold to max rpm or the limiter (§11.y); ramp opacity over 92–100% or add hysteresis; a soft light under the face, not a hard band; decide and log whether red may start below the 9,250 arc.
3. Strip: stones Ø16 as claimed; smoked citrine/amber when off so lit is the same stone lit from below — or keep ruby, light it red-pink, and log that.
4. Speed lume tip: end the lume at ~0.80R so it never fuses with the numerals.
5. Logo: log the family-rule departure (the real EB is crossed by the hands too), or a ≥48 px dashed zone under the hands — say which.
6. Labels: rev numerals cap ~9 px (font 13) vs the family's centre-tach cap 32 — enlarge or log as the real car's; KM/H, km/h unit, TOURS MINUTE to 4.5:1.
7. Static p95 back to ≤0.20 (dim the housing's top highlight or the new labels; mask each in `static` to find which).
8. Six o'clock wheel: move TOURS MINUTE X1000 to ~0.50R; short involute teeth, not 18 long spikes.
9. Hub plate: round, not a square 32 px plate behind the round hub.
10. Rack: overlap the teeth 2–3 px with the wheel; show one link from the train to the hub.
11. Ruby structure: log it as a departure, or change spec.md's Risk line.
12. spec.md: rewrite the body to the three-dial recreation.
13. Hand split: log it in the §11.x table.
14. Window digits: a lighter weight, as on the real car.
15. Board export: greyscale antialiasing (RGB fringes on small text, `six_oclock_dot.png`, `jewels_sheet.png`).

NOT ASSESSED: V7 partial stages and strobe off phase; red-wash flash timing, all motion, TV4; cockpit-composite glance; materials at build, OOP1, OOP3, OOP4, OOP11; V4, V13 (no cold reviewer).
