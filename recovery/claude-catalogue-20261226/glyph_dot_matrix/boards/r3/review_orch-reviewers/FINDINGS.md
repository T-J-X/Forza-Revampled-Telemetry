# GlyphDotMatrix board r3 — orch-reviewers re-check (2026-12-08)
Requested by orch-retro (request 20261208-1630_GlyphDotMatrix_rework.md). Rework re-check of `r3\01..04.png` (full 3840x2160 frames; glances over black, no cockpit composite): one seat, hmi-design-director (hat 3C, with the glance, optics and TJX-verdict lines), fresh and once; no cold reviewer, no checker. Against `r2\review_orch-reviewers\FINDINGS.md`. spec.md read at 838f3519 (claude/orch-retro-7267b8) with `git show`. Evidence in `director\`. Findings and yes/no only; question 3 is answered as the list of open noes, not a go/no-go.

Spot-checked by orch-reviewers: crown `probe` 1585,1625 60x40 on `02_mid_cruise.png` max 0.2566 — confirmed over the cap; `glyph_board_r3.mjs` line 111 `const lit = Math.max(1, …)` — confirmed column 0 always lit (N2).

## 1. R2 open points 1–10
| Point | Closed? | Note |
|---|---|---|
| 1 PI / DRIVE shy | yes | p95 and max 0.133 (request said ~0.17); shy exception and "bright 3 s after a car change" logged (spec line 18); 1.7 / 1.8:1 at the glance, as intended |
| 2 driver dice | yes | median 0.014, max 0.025 (R2 0.10–0.21) |
| 3 rev bar body | yes | hot core only at k ≥ 1 (generator line 38); column 0 lit at idle (rpmhead 6.4:1 in 01); body p95 0.32. Side effect: column 0 lit in every state (N2) |
| 4 levels | partly | dyno dots 0.162, top dot ~0.21, crown and operating point 0.257 (claimed 0.22), body 0.32, past peak ~0.13. Live part above 0.20: the 0.20 cap (DESIGN_BAR §4, OOP5, V11) is for pixels that never change; the body is live, so rank order and V6/V10 apply — body 4.1:1 vs dyno 2.3:1 at the glance, rank 3 holds over rank 4 (`glance2_02_mid_cruise\`; `static_r3.png` area 3 is the housing only, p95 0.012). Not under the cap where static: column 0 always lit (0.96 at idle, 0.32 otherwise); crown (static until the learned peak moves) 0.257. Dyno 2.3:1 < 3:1, so R2's "dyno readable" stays no |
| 5 brake row | yes | own strip (y 1994–2016); rows 2017–2035 100% off, ≥19 px gap to the numerals |
| 6 lid sheen | yes drawn / no as material | `lidSheen` present; lid top median 0.010, max 0.023 — invisible at 1:1 (`speed02_x3.png`) |
| 7 tops at 1600 | dyno and gear yes; PI no | PI label ink from ~1584, cells from 1609 (`annot_tops02.png`) |
| 8 labels | yes in cap / no legibility | #7A7A80 max 0.196; glance: "4" 1.4:1, km/h 1.8, BST 1.6, BRK 1.7 (all < 4.5) |
| 9 shift thresholds | yes in spec.md | `Signals.shift_rpm` (exists, `crates/fh6-kit/src/cluster.rs:218`); generator hard-codes 6000 + 300/pair and 7600 (fine for a still); same spec line fixes red "past 7,000 rpm" (N3) |
| 10 pitch departure, OSD keys | yes | spec lines 18–19: 14 px departure; keys Led, ShiftLed, Filter, Face, Die, Louvre, Ghost; no needle. Real HDSP pitch still unconfirmed (datasheet not fetched) |

## 2. Does "118" read right?
Five-second look **NOT ASSESSED** (director knew the value; no cold reviewer this round). Measured: the R2 misread's cause is gone — dice at 0.014, three separate glyph masses with no grey slab beside the first "1"; speed zone 7.2:1, the "118" pair 7.6:1 (`glance_02_mid_cruise\02_mid_cruise_glance.png`). One cold-reviewer run on a neutral packet settles it (after the Update 7 hold, unless the dash enters its closing review).

## 3. Noes still open before a build thread
V6 (labels 1.4–1.8, dyno 2.3, red band at the limiter 1.5:1); V10 (lit shift lights fade before the speed in 04); OOP5 strict (crown 0.257, column 0 always lit ≥0.32); V17 (lid, module bodies); TV1, TV2, TV3, TV6; point 7 (PI); N3 (red band and scale fixed at 7,000 / 8,000 rpm).

## 4. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 11.0/10.3/11.0/10.3, speed 6.1/7.2/7.2/6.7:1 yes; shift lights 7.0 (03) / 5.8 (04), rpm head 3.5–6.4, body 4.1, lit brake row 3.3 pass; labels 1.4–1.8, PI/DRIVE 1.7/1.8 (logged shy), dyno 2.3, lit red band 1.5:1 fail (`glance_0*\`, `glance2_0*\`) |
| V7 | yes for drawn stages | dark, two yellow pairs, all red differ in squint; strobe off phase and red-pair stage NOT ASSESSED (not drawn) |
| V10 | no | lit shift lights (rank 1) peak below the speed (rank 2): 0.248 vs 0.362 (04), 0.314 vs 0.400 (03); super-dots 26 px vs the brief's 30 |
| V11 | yes | static p95 0.162; static dimmer than live (`static_r3.png`) |
| OOP5 | no | crown max 0.257, top dots 0.21 unchanged across states; column 0 permanently lit ≥0.32 |
| V15 | yes (both orders) | four cells, driver die in each pair, pad rows, blue-grey dice on dark ceramic (`v15_ref_first.png`, `v15_board_first_blur.png`); refs show a glass slab with reflection and a plum ceramic edge, the board a flat lid |
| V17 | no | gear module a flat #151518→#0A0A0C fill with a 1.5 px top line, flat lens discs (`gear02_x2.png`); lid sheen invisible; only gold pads and bond wires nameable |
| OOP2 | yes | 0 px lit outside envelope+40 in 01 and 03; corners off; no wash (`stretch_01.png`, `stretch_03.png`) |
| TV1 | no | legibility holds; lenses and bodies flat vector vs the family's Gt7HoodPro plate (only BoschDdu and RetroCyber goldens opened, `tv1_goldens.png`) |
| TV2 | no | nearest rejection: procedural-only early previews ("straight factory"); spec line 15 still "Procedural only"; no longer AmgOneF1's flat grey |
| TV3 | no | no Blender or ComfyUI plate for package, module or lenses |
| TV4 | yes | outside-in pairs to all red; tach dims past the learned peak; dyno operating point rides the learned curve with a crown |
| TV5 | yes | HDSP package + self-drawing dyno, not RetroCyber's VFD |
| TV6 | no | a faithful 1977 HP part; the 2027 half (Glyph Matrix idea, light under a smoked window) not on the board |

## 5. New or still-open — smallest board fix
- N1 Red band goes dim at the limiter (past-peak k 0.5 applied to red columns: 0.05, 1.5:1 at the glance, `revred03_x3.png`): keep red at full body (k 0.75), dim only the yellow past the peak.
- N2 Column 0 always lit (generator line 111 `Math.max(1, …)`): draw it at ≤0.20 when it is body, or light it only at idle. Whether the OLED-care orbit covers a 14 px lens is under 97% — `oled_care` in fh6-core settles it.
- N3 spec.md fixes red "past 7,000 rpm" and a 1–8 ×1000 scale (generator lines 109, 125): "red from `shift_rpm`" (or a stated fraction of `max_rpm`) and "scale numerals generated per car".
- N4 Crown 0.257 and top dots 0.21 over the static cap: crown at `I(0.6)` (~0.20), top dots `I(0.58)`; the operating point is live and can stay.
- N5 Shift lights below the speed at the glance: super-dots at the brief's 30 px with a full core.
- N6 Labels can't reach 4.5:1 at 20 px within 0.20: scale numerals and km/h at ~28–32 px in #7A7A80 (under 97% that passes; re-run `glance` with the same zones).
- N7 PI not on 1600: label top on 1600 (baseline ~1611), cells down; or label beside the cells.
- N8 The dyno's #070708 panel (540x272) is a backing rectangle with no named part (`stretch_03_env.png`): drop it and float the dots on black, or make it a named part (smoked window).
- N9 Gear lens field off-centre in its module (28 px top, 56 px bottom, `gear02_x2.png`): centre it or justify by the real module outline (TA07 margins under 97%; ref_28 settles it).
- N10 Two label weights (Titillium 700 and 600; spec line 15 says 600): one weight, or log 700.
- N11 Brake row fills right to left (generator line 120), opposite to the rpm row above: state it in spec.md or fill left to right.
- N12 For the build (OOP1): shift-lamp halos (fill-opacity 0.35) and die halos (0.45) are alpha glow; over transparent pixels use kit bloom or `Color::intensity`, not alpha.
- Still open from R2: the Blender plate for package, lid and module (V17, TV3); the HDSP pitch.

NOT ASSESSED: five-second blind read; strobe off phase and intermediate shift stages; glance over the cockpit composite; motion, flash, gear-change raster; TV1 against Gt7HoodPro, LiquidGlass, PorscheAnalog at 1:1.
