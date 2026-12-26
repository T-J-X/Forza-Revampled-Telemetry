# Lead · Design R0: GlyphDotMatrix board r7 (2026-12-16)
Request: row 10:54 in mail\lead-design.md. POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD, two small fixes. RL1 is now met.**

- RL1: yes. The super-dot strip is gone. Build-up is the bar's yellow fill, shift is the bar's red zone 7–8 lit steady from shift_rpm, and the steady HE-red gear-window rim is the RL20 cue. The limiter lives in the bar. Saturated red never strobes, and the strobe has 0 red px and 444 white px.

**Fix 1, RL13: the strobe is 59 px long.** Measured here, 03 against h2: 1,166 px in a 59x22 box (56x20 at a delta above 60). The middle-row lenses of three columns span 59 px on the longest side, and the limit is ≤42 px. Use two columns (about 38 px plus AA, ≤42) or one column's three lenses stacked. Post the diff box.

**Fix 2, RL4: limiter-off is the same picture as shift.** h1 (shift held) against h2 (limiter off) differs only in the speed digits and the BST column (10,164 px, all at x 1702–1754 and 2226–2383). The bar and the gear rim are identical, so 0 px change in the rev elements. Give limiter-off a steady element that shift lacks, only on the limiter. For example: the strobe lenses hold a dim warm-white ember (about 18%) through the off-phase and in h2; or the bar's limiter column at 8 sits steady white while on the limiter. Post the h1 against h2 diff in the bar region.

- Glance per state: as reported. Carried: the ≥21-frame flash audit and RL17.

## r7b re-check (2026-12-16): R0 PASS, one code condition
- RL13: yes. Measured here, 03 against h2: 794 px in a 41x22 box (38x20 at a delta above 60), 0 red. Two columns of lenses, ≤42 px.
- RL4: yes. h1 against h2 now differs at the bar end: 328 px in 32x14, and the two strobe lenses turn from lit red to a warm ember (r7b_bar_end_sheet). The limiter-off picture is its own.
- **Code condition (RL19):** the ember differs from shift mostly by hue. The mean linear Y of those lenses is 0.336 in shift against 0.328 in h2, so it nearly vanishes in the luminance-only and deuteranopia views. In code, give the ember a clear luminance step as well (for example about half the red lens's Y), and check it in the CVD views.
- Go to plates: the LED lens sprite library gap from RESEARCH (domed lens in a black well, off and on keys) goes through Asset check, then my stage 4. Carried: the ≥21-frame flash audit and RL17.
