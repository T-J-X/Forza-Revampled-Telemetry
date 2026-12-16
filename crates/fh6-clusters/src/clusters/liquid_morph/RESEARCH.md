# Liquid Morph: research note

Build #24, catalog row 56, category Abstract, Target `concept`, family Liquid Glass, view cockpit. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read on 2026-11-28 in the source linked; **Computed** means worked out here from cited or brief values with `python3 -I`, numpy and scipy (inputs and numbers are given so they can be re-run); **Our reading** is a conclusion or idea for this dash, open to the direction check. Where a point could not be confirmed it says "unconfirmed" and what step 1 must check. The earlier web check (`/mnt/project-files/dash-research/webcheck/LiquidMorph.md`) has already been folded into the catalog brief; this note builds on that brief, not on the older copy in this folder's `spec.md`.

## 1. The benchmark

A `concept` dash names one real object. **Ours is the Liquid Glass morph of iOS 26 as Apple's own SwiftUI sample shows it: the Landmarks badges that flow out of a toolbar button inside one `GlassEffectContainer` and are "re-absorbed gracefully" into it** (WWDC25 session 323, chapter "Liquid Glass effects", 17:57 to 21:31; the morph itself is the chapter mark "Glass morphing with GlassEffectContainer" at 19:51, checked on Apple's video page 2026-12-01), with the eraser and pencil pair of Apple's article "Applying Liquid Glass to custom views" as its smallest case. `LiquidGlass` already takes Liquid Glass's lensing and travelling highlight as its reference; this dash takes only the morph, which is what tells the two apart. A physical second reference, for the thread moment only, is a liquid jet breaking into drops (Rayleigh's and Savart's plates, section 2).

What makes the benchmark recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | Several glass shapes render as one: a container "combines multiple Liquid Glass shapes into a single shape that can morph individual shapes into one another". | **Cited**, [GlassEffectContainer](https://developer.apple.com/documentation/swiftui/glasseffectcontainer) |
| B2 | Merging depends on distance, not on contact: "As shapes near one another, their paths start to blend into one another. The higher the spacing, the sooner blending begins." | **Cited**, same page |
| B3 | The spacing is a length with a stated rule: in Apple's example the container spacing is 40 and the eraser morphs into the pencil "when the eraser's nearest edge is less than or equal to the container's spacing"; a container spacing larger than the layout spacing makes shapes "blend together at rest". | **Cited**, [Applying Liquid Glass to custom views](https://developer.apple.com/documentation/swiftui/applying-liquid-glass-to-custom-views) |
| B4 | Two kinds of appearance: shapes inside the spacing morph (`matchedGeometry`); shapes farther apart `materialize`, and "the system applies more than opacity changes". | **Cited**, same article |
| B5 | Objects "materialize in and out by gradually modulating the light bending and lensing" instead of fading. | **Cited**, [WWDC25 219 transcript](https://nonstrict.eu/wwdcindex/wwdc2025/219/) (Apple's video: https://developer.apple.com/videos/play/wwdc2025/219/) |
| B6 | Lensing, not scatter: the material "dynamically bends, shapes, and concentrates light", where earlier materials "scattered light". | **Cited**, WWDC25 219 |
| B7 | Motion "more like a lightweight liquid", with "an inherent gel-like flexibility"; controls "continually shape shift" between states on one floating plane. | **Cited**, WWDC25 219 |
| B8 | Highlights from lights in an environment "travel around the material, defining its silhouette", and "in some cases, the lighting responds to device motion". | **Cited**, WWDC25 219 |
| B9 | Larger glass reads as thicker: it gets "more pronounced lensing and refraction effects" when it morphs to a larger size. | **Cited**, WWDC25 219 |
| B10 | "Glass can not sample other glass", so nearby glass belongs in one container; avoid glass on glass. | **Cited**, [WWDC25 323 transcript](https://nonstrict.eu/wwdcindex/wwdc2025/323/); WWDC25 219 |
| B11 | Two variants that "should never be mixed": Regular (adaptive) and Clear, which "is permanently more transparent" and "needs a dimming layer" for legibility. | **Cited**, WWDC25 219 |
| B12 | Apple's public framing: "translucent and behaves like glass in the real world", controls "dynamically morph as users need more options". | **Cited**, [Apple Newsroom, 9 June 2025](https://www.apple.com/newsroom/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/) |

**Our reading.** Three things carry the recognition, and the visual review should check them on the `02_mid_cruise` render and the motion sequence: (1) separate rounded glass bodies that join through a smooth neck with no crease and part again, all on one plane, (2) joining starts before contact, at a stated distance (B2, B3), which is exactly what the kit's smooth union does (section 4), and (3) a new body arrives by its lensing growing, never by a fade (B5, and the family's materialise rule). Apple's spacing and our blend length play the same role; they are not the same number (section 4).

**Departures forced by the house rules (Our reading).** Apple's glass "blurs content behind it" (B1 article); the glass rule forbids frost, so this dash keeps Apple's morph and drops the blur. Apple's Regular variant adapts its tint and flips light and dark; the dash is Clear only (B11), and its "dimming layer" is the fixed black core under each numeral. Apple's drops are rounded rectangles and capsules on a phone; ours are drops on OLED black.

**Better target?** No. Nothing found shows clear glass bodies merging by distance more directly than Apple's container. The liquid jet stays the reference for the thread, not the benchmark.

## 2. Reference photos

No image bytes were saved (no tool here saves them); the PC fetches the URLs in `SOURCES.md`.

| # | What it shows | Direct image URL (where known) | Source page |
|---|---|---|---|
| 1 | Apple's Liquid Glass hero across devices | https://www.apple.com/newsroom/images/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/article/Apple-WWDC25-Liquid-Glass-hero-250609_big.jpg.large.jpg | Apple Newsroom, 9 Jun 2025 |
| 2 | macOS Tahoe desktop, the clear look (Clear variant over a picture) | https://www.apple.com/newsroom/images/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/article/Apple-WWDC25-Liquid-Glass-Home-Screen-clear-look-250609_big.jpg.large.jpg | same |
| 3 | The same desktop with a dark tint (what this dash does not do) | https://www.apple.com/newsroom/images/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/article/Apple-WWDC25-Liquid-Glass-Home-Screen-dark-tint-250609_big.jpg.large.jpg | same |
| 4 | Newsroom tile image | https://www.apple.com/newsroom/images/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/tile/Apple-WWDC25-Liquid-Glass-hero-250609-lp.jpg.og.jpg | same |
| 5 | Landmarks badges morphing out of the toolbar button and re-absorbed (the benchmark), frames from 17:57 to 21:31 | video frames; HD video linked on the page | https://developer.apple.com/videos/play/wwdc2025/323/ |
| 6 | Lensing, materialise and controls shape-shifting, Dynamics chapter 1:29 to 6:00 | video frames | https://developer.apple.com/videos/play/wwdc2025/219/ |
| 7 | Eraser morphing into the pencil, container spacing 40 (the article's second video) | embedded video | https://developer.apple.com/documentation/swiftui/applying-liquid-glass-to-custom-views |
| 8 | Savart's 1833 figure of a 6 mm jet breaking into main and satellite drops (Fig. 7) | PDF page 4 to 6 | Eggers and Villermaux 2008, https://people.maths.bris.ac.uk/~majge/rpp8_3_036601.pdf |
| 9 | A dripping drop of 1887 forming a satellite (Fig. 8) and Rayleigh's 1891 plate (Fig. 9) | PDF page 5 | same |
| 10 | Three liquids detaching from a nozzle (lead figure) and the jet's intermediate stage with radii of curvature | page figures | https://en.wikipedia.org/wiki/Plateau%E2%80%93Rayleigh_instability |
| 11 | Bottom view of a drop's neck opening into a bath, capillary waves ahead of the front (Fig. 3a) | HTML figure | Deblais et al. 2024, https://arxiv.org/html/2402.00500v2 |
| 12 | X-ray images of two water drops coalescing, the toroidal bulge in the bridge | page figures | https://www.aps.anl.gov/APS-Science-Highlight/2008-04-24/how-two-drops-become-one |
| 13 | A drop on a lotus leaf, and the plot of drop shape against radius over capillary length (micro and macro drops) | page figures | https://en.wikipedia.org/wiki/Capillary_length |

Drive `references` folder: https://drive.google.com/drive/folders/1esuFLdxQgqRhBxSaUaJvOjIXNLFpSC4l (inside `liquid_morph`, https://drive.google.com/drive/folders/1kcuwiJ8GnqtufCaFEGhfVKqLWcaoSFzp), holding `SOURCES.md`.

## 3. How the real thing behaves, with motion notes

Apple publishes no durations or springs for the glass morph; the timings below are the tokens' (`data/design_tokens.json`) unless marked.

| State | The benchmark | This dash (Our reading unless marked) |
|---|---|---|
| Start-up | Glass materialises by lensing (B5). | Every drop materialises over 200 ms (`durations.materialize`) by growing thickness and base from 0; the ten small drops first, then the three large ones, all in place. No ignition sweep through the thread: the thread is kept for the shift point. |
| Idle | Resting shapes stay apart unless the spacing exceeds the layout gap (B3). | Three large drops apart (blend length 30 px at zero G, visible gap 56.5 px, section 4); ten small drops dark and apart; still. |
| Cruise | Calm. | Same as idle; only the speed digits and the channel's light change. A light throttle does not join the row (it joins at +0.17 g). |
| Pull to the limiter | Controls shape-shift as content changes (B7). | The row joins under acceleration past +0.17 g; each shift stage lit makes the thread grow inwards from both ends by one drop (section 4). |
| Shift point and limiter | Interaction "illuminates from within" (WWDC25 219). | At the shift point the ten drops are one thread 18 px thick. On the limiter only the thread strobes (section 7). |
| Gear change | Badges re-absorbed into the button (B1). | The thread breaks back into ten drops along the Rayleigh–Plateau wavelength; the numeral changes behind a still core (section 7). |
| Braking | None. | Blend length falls to 20 px at −0.5 g: the row is three drops with the widest gaps (63.4 px). This is the opposite of the family's braking moment (section 9, item 3). |
| Drift and lateral G | Highlights travel round the silhouette with device motion (B8). | The family light swing (25° at 1.5 g); the two outer drops' glass leans sideways 8 px per g, clamped at 12 px; the cores and numerals stay still. |
| Reverse and neutral | None. | Neutral: the gear drop carries "N" and the row stays as G sets it. Reverse: "R"; the row behaves the same (G under reversing is small). |
| Shut-down | Materialise out. | The host hides the dash in 1 frame (family rule); no farewell. |

**Real-liquid timing, for the springs (Cited and Computed).** Two drops joining open their bridge as R(τ) = A (γR₀/ρ)^(1/4) τ^(1/2), A between 1 and 1.25 measured and 1.62 simulated ([Deblais et al. 2024](https://arxiv.org/html/2402.00500v2), eq. 1): fast at first, then slowing. A thread pinching off thins as h_min = 0.7 (γ(t₀ − t)²/ρ)^(1/3) ([Eggers and Villermaux 2008](https://people.maths.bris.ac.uk/~majge/rpp8_3_036601.pdf), §1.2): slow at first, then a snap. **Our reading:** joining eases out (a square-root ramp) and parting eases in (a two-thirds-power snap), so the glass reads as liquid rather than as a cross-fade. Neither is a spring in the tokens; both are short curves the thread can bake into the tokens' 256-entry easing LUTs.

## 4. The maths

**Smooth union (optics.md §2, kit `shape.rs`).** smin_k(a, b) = −k ln(e^(−a/k) + e^(−b/k)), natural logarithm, k a length. Two outlines a gap g apart touch when the field midway is zero: g/2 − k ln 2 = 0, so k = g ÷ (2 ln 2) = 0.7213 g (**Cited**, optics.md; **Computed** below). Quilez writes the same function with log₂ and exp₂ and k as a sharpness ([iquilezles.org/articles/smin](https://iquilezles.org/articles/smin)); optics.md [S25] already notes the rescale. In the kit a `Shape::Blob` holds up to 64 pieces (`MAX_BLOB_PIECES`, `shape.rs`), so the brief's worry about thirteen pieces is answered. Its cross-section (thickness, bevel, base) is blended between pieces by the same softmax weights as the distance (`blob_field` in `shape.wgsl`), so a thin thread and a fat drop in one group meet without a step (**Our reading from the code**).

**The three large drops (Computed, on the axis y = −30, gear disc r 125 at the origin, a 280 × 150 stadium centred at +330).**

| Blend length k (px) | Low-passed g_long | Visible gap on the axis (px) | Neck height midway (px) |
|---|---|---|---|
| 20 | −0.5 g | 63.35 | apart |
| 30 | 0 g (cruise) | 56.50 | apart |
| 40 | +0.10 g | 39.83 | apart |
| 45 | +0.15 g | 21.63 | apart |
| 46.80 | +0.168 g (corrected 2026-12-01; +0.166 g gives k 46.6 and a gap of 8.02 px) | 3.50 | apart |
| 46.888 | +0.1689 g | 0 (touch) | 0 |
| 50 | +0.20 g | joined | 47.7 |
| 60 | +0.30 g | joined | 99.4 |

The brief's map (20 px at −0.5 g, 30 px at 0, 60 px at +0.3 g, linear between) puts the touch at +0.1689 g, as it says. Two findings: (1) the gap closes as a snap, from 40 px at k 40 to nothing at k 46.9, so a car hovering near +0.17 g would flicker between one body and three, and the low-pass alone does not stop it; (2) at k 60 the gear drop's top rises 3.2 px (−155 to −158.2) because the union swells every outline a little, so the gear core must clear that. **Our reading, recommended:** a joined/apart state with hysteresis: join when the low-passed g passes +0.19 g, part only below +0.12 g; while joined the blend length is held at least 47.5 px, and on parting the neck pinches over about 120 ms on the two-thirds curve before the gap opens. Low-pass g_long on the tokens' `slow` spring (T 0.363 s, ζ 0.9) over `Signals::g_long`, which is already smoothed.

**Why the thread cannot be made by blend length (Computed, ten discs Ø34 at 81 px pitch, gap 47 px).** Two drops alone touch at k = 47 ÷ (2 ln 2) = 33.90 px; in the row of ten the outer drops add to the field, so the middle pair touches earlier, at k = 30.64 px (re-computed 2026-12-01, all ten pieces summed). Raising k on the drops alone swells the whole row first: at k 30 the row is 49.3 px tall at a middle drop, at the row's true touch 50.5 px (42.0 px at the end drops), at k 33.90 57.3 px with a neck of 34.3 px, never passing 18. That breaks the family's 42 px cap for the strobing strip in both directions. **Recommended (Our reading):** the thread is its own piece, a capsule of radius 9 (`Outline::Capsule` exists in the kit), in the same blob as the ten drops with a small blend length. Corrected 2026-12-01: with a drop and the capsule apart the strip stays 34.0 px tall at k 3 to 8, but where a full-size drop sits on the full thread the strip is 34.4 px at k 3, 35.8 at k 5 and 39.0 at k 8, so a drop must shrink as the capsule covers it, and k stays at or below 5 to keep 6 px of margin under the 42 px cap. As each stage lights, a lit drop is absorbed into the capsule growing from its end, and since the shift lights fill outside in, two threads grow from both ends and meet in the middle at the shift point.

**Rayleigh–Plateau (Cited, then Computed).** The growth rate of a ripple of wavenumber k on an inviscid thread of radius R is ω² = (σ ÷ ρR³) · kR · I₁(kR) ÷ I₀(kR) · (1 − k²R²), unstable only for kR < 1 ([MIT 18.357 lecture 11](https://ocw.mit.edu/courses/18-357-interfacial-phenomena-fall-2010/d77da8d5f1bb8b69a62682bc0dbc5845_MIT18_357F10_Lecture11.pdf), eqs. 11.30 to 11.33; [Wikipedia](https://en.wikipedia.org/wiki/Plateau%E2%80%93Rayleigh_instability)). The lecture gives kR = 0.697, λ ≈ 9.02 R and a break-up time of about 2.91 √(ρR³/σ); Eggers and Villermaux give 9.01 R and k_m R ≈ 0.7. **Computed** (scipy, bounded minimiser): the maximum is at kR = 0.697019, λ = 9.0144 R, ω_max² = 0.117881 σ/(ρR³), so the e-folding time is 2.9126 √(ρR³/σ). The catalog's 9.015 R rounds 9.0146 (from 0.697); 9.014 is the exact figure and 9.01 the safe one to print.

| Test value (R = 9 px) | Computed |
|---|---|
| Wavelength λ | 81.13 px (catalog 81.1) |
| Drop radius from one wavelength of thread, (¾ R² λ)^(1/3) | 1.8909 R = 17.02 px (catalog 17.0) |
| Ten wavelengths against the drops' centre span plus one pitch (729 + 81) | 811.3 px against 810 px: the drops re-form within 1.3 px of where they sat |
| Thread length holding ten drops of r 17.02 (cylinder plus two hemispherical ends) | 799.3 px of cylinder, 817.3 px overall (catalog "about 817"); 814.7 px for drops of exactly 17 |
| One drop's volume against one pitch of thread, as half-bodies (the kit's hemispherical profile, H = w = r) | 10,322.7 against 10,322.4 px³: the 3D law carries to the domed glass because both halves are halves |
| Thread radius that keeps the span at 763 px with the same volume | 9.32 px (18.64 px thick), whose wavelength would be 84.0 px, not 81 (corrected 2026-12-01 from 9.30, 18.6 and 83.9, for drops of r 17.02) |
| Linear growth from a 5% ripple to pinch | ln 20 ÷ 0.34334 = 8.73 e-folding units; a 200 ms break-up sets the MODEL time unit at 22.9 ms |

**Satellite drops.** A real thread also leaves a smaller drop between two main drops (Savart's figure; Eggers and Villermaux §1.2) and main drops come out larger than the wavelength predicts because the thread does not break everywhere at once ([Carnevale et al. 2023](https://arxiv.org/abs/2307.07033)). Neither paper read here gives a size ratio (**unconfirmed**; step 1 can look in Eggers and Villermaux §3.3). The dash leaves satellites out and labels the break-up MODEL.

**Drop shapes (Cited and Our reading).** Drops smaller than the capillary length are spherical caps; larger ones are "flattened by gravity" ([Wikipedia, Capillary length](https://en.wikipedia.org/wiki/Capillary_length)). That is what the numerals need: the ten small drops stay round domes, and the three large ones are puddles with flat tops. **Computed** from the brief's sizes: a gear numeral of cap 160 (width about 80, half-diagonal about 89 px) needs a flat top of radius 89 on the Ø250 drop, so a bevel of at most 35.6 px (125 − 89.44; at most 56.9 px if only the family's 22° rule is applied, since a circular bevel tilts under 22° once 1 − sin 22° = 0.6254 of the bevel in; corrected 2026-12-01 from 36 and 57.6, which round the wrong way). The speed drop (half height 75) with numerals of cap 90 that the glass may lean 12 px across needs a bevel of at most 18 px (28.8 px under the 22° rule). A puddle's height of about 2 l_c sin(θ/2) is the textbook form (de Gennes, Brochard-Wyart and Quéré, *Capillarity and Wetting Phenomena*, chapter 2: **unconfirmed**, not opened); the kit's superellipse edge stands in for it, labelled MODEL.

**Catalog check.** The maths row's numbers hold: 46.89 px, 81.1 px, 17.0 px. Two corrections the lead may want: "a wavelength of 9.015 R" is 9.014 R (or "9.01 R"); and the row's tests should add "the ten drops never pass 42 px tall, joined or apart", because the blend-length route breaks it (above).

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Ten drops and the thread | `shift_fraction` (rpm ÷ shift rpm), shift stages from `revStages` | verified | stage n lights drops n from the ends inward; a lit drop is absorbed into the end capsule on the `snap` spring (T 0.102 s) |
| Channel light | `rpm_fraction` | verified | light runs from the left under the 1100 × 36 channel on the `ribbon` spring with feed-forward; ticks from the car's max rpm |
| Limiter strobe | rpm ≥ shift rpm | verified | thread only, 10 Hz, 50% duty, starting lit; 2 Hz breath when `reduced_flash` |
| Blend length of the three large drops | `g_long` | verified (smoothed) | low-pass on `slow`, map 20, 30, 60 px at −0.5, 0, +0.3 g, hysteresis state (section 4) |
| Gear numeral | `gear` | verified | `Gear::label`; incoming glyph on `fast` |
| Speed | `speed`, `unit` | verified | tabular Saira 300, `Hysteresis` 0.6 |
| Power and its peak | `power` (W), `power_unit` | verified | kW or hp by `power_unit`; peak held until the next pull begins (throttle rises past 0.9 after falling below 0.3, or a gear change) |
| Outer drops' lean | `g_lat` | verified (smoothed) | 8 px per g, clamped to 12 px, on `parallax` (ω 12 rad/s) |
| Studio light swing | `g_lat` | verified | family rule, 25° at 1.5 g |
| Materialise | `race_on` | verified | 200 ms thickness ramp |
| Optional: torque in the power drop | `torque` | **unverified** under AGENTS.md rule 1 (not one of the 20 synthetic packets' fields; re-labelled 2026-12-01) | use the replacement only: torque = power × 60 ÷ (2π rpm), shown only when rpm > idle, labelled computed |

**What the game cannot send** (parts of the benchmark with no telemetry), each with a replacement:

1. **Touch: glass that "illuminates from within" under the finger and spreads to nearby glass.** (a) **Recommended:** the throttle is the touch: a throttle stab past 0.3 in 200 ms lights the inside of the speed and power drops from the side nearest the gear, spreading in 150 ms (`crossfade`), never over a numeral's core. (b) The brake lights the gear drop's lower rim in `warning`, steady.
2. **Content scrolling under the glass (the reason Apple's glass lenses anything).** (a) **Recommended:** the channel's rev light is the content: as it passes under the gear drop's base the drop really bends it, so the glass is seen working. (b) The speed drop bends a faint tick scale that moves with distance travelled (`distance_traveled` is **unverified** under rule 1: use the integral of speed over the packet timestamp, both verified).
3. **Menus popping open out of a button.** (a) **Recommended:** at a standstill (speed 0, idle) the power drop shows the last pull's peak and, when that pull ran from rest, its 0 to 100 km/h (0 to 60 mph) time from speed and the timestamp, then re-absorbs it into one figure when the car moves. (b) On a gear change the outgoing gear's numeral is drawn, small, in the thread's middle drop for 300 ms.
4. **Adaptive tint and the light/dark flip of the Regular variant.** (a) **Recommended:** none: Clear only (B11), with the black cores as Apple's dimming layer. (b) The light rig's lean to the palette's primary rises with throttle by at most 10%.
5. **Device-motion highlights (B8).** (a) **Recommended:** the car's G does it: the family light swing and the 6° per g tilt. (b) Yaw rate turns the environment by up to 10°: `Signals::yaw_rate` comes from angular velocity, which is **unverified** under rule 1, so use a_lat ÷ V from acceleration and velocity (verified), with V floored at 3 m/s, labelled MODEL.
6. **Badges appearing as the user earns them.** (a) Race position and (b) lap number are both **unverified** under rule 1 (corrected 2026-12-01; they were the recommendation). **Recommended replacement:** a new peak power for the current pull (verified `power`) appears as a small drop that materialises out of the power drop and is re-absorbed 2 s later.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| Max rpm 0 or tiny, shift ≤ idle | no stage lights, the thread never forms, the channel is dark; no NaN in `shift_fraction` |
| Idle near max | stages light on a blip; the thread forms and breaks fast, which is correct |
| 12,000+ rpm and 4,500 rpm diesels | the scale is the car's; stages follow `shift_fraction`, so nothing changes |
| EV (one gear, idle 0) | no gear-change break-up: when rpm falls below the first stage the thread breaks the same way, so the moment survives |
| Reverse | "R"; the row follows G as usual |
| Neutral | "N"; a blip in neutral still forms the thread (the engine is at the shift point) |
| Gear above 10 | `Gear::from_raw` gives Neutral above 10 |
| mph and km/h, hp and kW | `unit` and `power_unit` from `Signals`, tabular digits |
| Limiter bounce of about 50 rpm a frame | the thread holds once formed; it breaks only below 0.95 of the shift rpm or on a gear change, so it never chatters; digits use `Hysteresis` |
| Crash spike or airborne landing | g_long clamped to [−1.5, +1.5] g before the low-pass; the join state's hysteresis stops a one-frame join; lean clamps at 12 px |
| Hovering near +0.17 g | the join/part hysteresis (section 4) |
| Stale or paused stream | the app hides the dash; on return, no materialise unless `race_on` rose |
| Palette extremes and random palettes | rims come from the studio, so glass reads on any palette; the thread's `shift` colour is the only hue that changes |
| Font swap | cores are fixed sizes; flat tops sized for the widest default glyph plus 10% |
| Cockpit only | no hood variant |
| Reduced flash | breath at 2 Hz; the throttle glow (5.1a) and the break-up's travelling highlight are left out; Apple's Reduce Motion "disables any elastic properties", so the break-up becomes a 150 ms cross of thickness |
| Colour-only cues | the shift point is a shape (one thread), not only a colour |

## 7. Signature moments

**Limiter.** (A) **Recommended:** the thread alone strobes, 10 Hz at 50% duty from a clock starting lit at the shift point, 2 Hz breath in gentle mode; between flashes it keeps its glass and only its light below goes dark, so its shape stays visible. (B) The thread's light strobes while its surface carries a standing ripple at the Rayleigh wavelength, held below the 5° slope limit, so it looks about to break.

**Gear change.** (A) **Recommended:** the thread breaks: a ripple of wavelength 81.13 px grows on it, the troughs pinch on the two-thirds curve, and ten drops of radius 17 re-form over the ten seats in about 200 ms (MODEL time unit 22.9 ms), left to right if the car's upshift is fast or all at once otherwise; the gear core stays still. (B) The break-up starts from the middle and runs to both ends, the reverse of how it filled. (C) On a downshift the large row jolts: blend length steps by +8 px for 150 ms, so the three drops reach for each other once.

## 8. What it needs from the 4K library

The pre-build (PR #18, `PREBUILD.md`) made **no kit** for this dash: it reuses "the existing `liquid_glass` studio plate (seed 77203)", and "LiquidMorph's drops ... are optical glass, which the kit computes from the outline". Reusable now: `assets/clusters/liquid_glass/studio_env.png` (Blender studio, octahedral 4096², black within 44° of the viewer) and its ComfyUI panorama master, and the kit's analytic studio as the fallback. Do not reuse `liquid_light.png` under the channel: the liquid-light caustic under a rod is `LiquidGlass`'s mark (section 9, item 6). Fonts Saira, Saira Condensed and Titillium Web are in `assets/fonts`.

LIBRARY GAP: a bespoke ComfyUI studio panorama, 4096 × 2048, seamless left to right, darker and with fewer practicals than the pilot's, so the drops' rims stay thin lines on black; ComfyUI SDXL plus 4x-UltraSharp, as the pilot's `studio_plate`.
LIBRARY GAP: a bespoke Blender studio environment, octahedral 4096², the family's horizon ring, key and far strips carrying that panorama, cleared within 44° of the viewer; Blender Cycles through the pilot's recipe.
LIBRARY GAP: a ray-traced caustic tile for the light a drop throws on the black beneath it: a unit sapphire drop (n 1.768) as a dome and as a flat-topped puddle, lit by the key light at rest and at ±25°, 4096² master each; Rust in asset-forge on the CPU (Snell's law, as `liquid_glass::caustic`), scaled per drop at run time from a single-channel irradiance tile.
LIBRARY GAP (optional, needs an optics.md addition first): a 4096 × 1 table of a sessile macrodrop's edge (height against distance in from the rim, from the Young–Laplace equation) to replace the superellipse edge on the three large drops; computed on the CPU in asset-forge. The brief's Blender normal and thickness pair is not recommended: a baked map cannot follow an outline that merges.

## 9. Departures and open questions for the board

1. **The thread is a capsule, not a blend.** Raising blend length on ten drops breaks the 42 px cap (49 to 57 px) and jumps the neck past 18 px (section 4).
2. **The thread is 817 px wide, the drops 763 px.** Keeping volume with an 18 px thread needs 817 px; keeping 763 px needs an 18.6 px thread and moves the wavelength to 83.9 px. Recommended: 817, as the brief's Risk line already allows.
3. **Braking parts the row; the family joins it.** `liquid-glass.md` says "the side pieces reach for the centre piece and fuse" under braking. This brief does the opposite (one body under power), which helps tell it from `LiquidGlass`; the brief outranks the family on the instrument idea, and the handover must say so.
4. **At cruise the drops sit 2.2 blend lengths apart, not 3** (family layout rule). They are one blob group, so the rule's reason (separate drawing would show) does not apply; the swelling is 4.25 px per side and is the "blending begins" of B2.
5. **Join hysteresis** at +0.19 g up and +0.12 g down, with a pinch on parting; the brief has a low-pass only.
6. **Telling it apart.** From `LiquidGlass`: no cabochons over a rod, no caustic ribbon, no G lens; the shift strip becomes a thread by Rayleigh–Plateau, which `LiquidGlass`'s fused bar is not. From `VisionPetals`: its petals never share a blob group and overlap as separate lenses, ours always merge. From `KineticLiquidMetal`: chrome with an oil film versus clear glass with no colour inside; its drops spill from a ribbon tip on the limiter, ours are the shift lights. The thumbnail must read as a row of three clear drops over a line of ten.
7. **Flat tops.** The large drops are puddles with bevels of at most 36 px (gear) and 18 px (speed and power) if numerals stay unbent.
8. **No frost and no adaptive tint**, though Apple's glass has both (section 1).
9. **Satellite drops left out**, and the break-up timing is MODEL.

## 10. Sources

**Apple**
- Apple Newsroom, "Apple introduces a delightful and elegant new software design", 9 Jun 2025: https://www.apple.com/newsroom/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/
- WWDC25 session 219, "Meet Liquid Glass": https://developer.apple.com/videos/play/wwdc2025/219/ ; transcript read at https://nonstrict.eu/wwdcindex/wwdc2025/219/
- WWDC25 session 323, "Build a SwiftUI app with the new design": https://developer.apple.com/videos/play/wwdc2025/323/ ; transcript read at https://nonstrict.eu/wwdcindex/wwdc2025/323/
- SwiftUI, GlassEffectContainer: https://developer.apple.com/documentation/swiftui/glasseffectcontainer
- SwiftUI, "Applying Liquid Glass to custom views": https://developer.apple.com/documentation/swiftui/applying-liquid-glass-to-custom-views

**Liquids**
- MIT 18.357 Interfacial Phenomena, lecture 11 (Rayleigh–Plateau): https://ocw.mit.edu/courses/18-357-interfacial-phenomena-fall-2010/d77da8d5f1bb8b69a62682bc0dbc5845_MIT18_357F10_Lecture11.pdf
- J. Eggers and E. Villermaux, "Physics of liquid jets", Rep. Prog. Phys. 71, 036601 (2008): https://people.maths.bris.ac.uk/~majge/rpp8_3_036601.pdf
- Wikipedia, "Plateau–Rayleigh instability": https://en.wikipedia.org/wiki/Plateau%E2%80%93Rayleigh_instability
- L. H. Carnevale, P. Deuar, Z. Che and P. E. Theodorakis, "Liquid thread breakup and the formation of satellite droplets", Phys. Fluids 35, 074108 (2023): https://arxiv.org/abs/2307.07033
- J. Eggers, J. R. Lister and H. A. Stone, "Coalescence of liquid drops" (1999): https://ar5iv.labs.arxiv.org/html/physics/9903017
- A. Deblais et al., "Early stages of drop coalescence" (2024), eq. 1: https://arxiv.org/html/2402.00500v2
- K. Fezzaa and Y. Wang, Phys. Rev. Lett. 100, 104501 (2008), as reported by Argonne APS: https://www.aps.anl.gov/APS-Science-Highlight/2008-04-24/how-two-drops-become-one
- Wikipedia, "Capillary length" (micro and macro drops): https://en.wikipedia.org/wiki/Capillary_length
- P.-G. de Gennes, F. Brochard-Wyart and D. Quéré, *Capillarity and Wetting Phenomena* (Springer, 2004), chapter 2 (not opened)

**Maths and the kit**
- I. Quilez, "Smooth minimum": https://iquilezles.org/articles/smin
- `docs/specs/optics.md` §2 (smooth union, materialise, ripple slope limit), §4 (contact model), §7 (studio, 44° dark cone); `crates/fh6-kit/src/shape.rs` (`smooth_union`, `MAX_BLOB_PIECES`, `Outline::Capsule`); `crates/fh6-kit/src/shaders/shape.wgsl` (`blob_field`); `docs/design/families/liquid-glass.md`; `data/design_tokens.json` (springs, durations)

## Research-ahead check (orch-abstract, 2026-12-01)

Done by the orch-abstract research-ahead agent before the dash thread starts, read-only on code (no cargo, no GPU, no Penpot). The arithmetic was re-run with a standard-library Python script in the session's scratch folder (exponential smooth minimum summed over every piece, bisection for the outline; Bessel I0 and I1 by series; golden-section search for the Rayleigh–Plateau maximum). Labels as above: **Cited** (source read on 2026-12-01), **Computed**, **Our reading**.

### What changed and why

| Point | Before | Now | Label and source |
|---|---|---|---|
| GlassEffectContainer wording (B1, B2) | quoted | confirmed word for word | **Cited**, Apple's documentation JSON for `glasseffectcontainer` |
| Spacing rule, eraser and pencil, spacing 40 (B3, B4) | quoted | confirmed; the article's sample also sets the HStack spacing to 40 and each image 80 × 80, and says SwiftUI uses the container's spacing "along with the geometry of the shapes" to choose what morphs. The article also says the material "blurs content behind it" (the departure in section 1 stands) | **Cited**, Apple's documentation JSON for "Applying Liquid Glass to custom views" |
| WWDC25 219 phrases (B5 to B9, B11, "illuminates from within", Reduce Motion "disables any elastic properties") | quoted from a transcript | all confirmed in the transcript; chapter Dynamics is 1:29 to 6:00 (Apple's page) | **Cited**, nonstrict.eu transcript and developer.apple.com chapter list |
| B10 "Glass can not sample other glass" | given for 323 and 219 | in 323 only (chapter "Liquid Glass effects"); 219 says "avoid glass on glass" | **Cited** |
| The benchmark's time | 17:57 | chapter 17:57 to 21:31; the morph is the chapter mark at 19:51 ("Glass morphing with GlassEffectContainer"); the badges are "re-absorbed gracefully" in that chapter | **Cited**, Apple's video page for session 323 |
| Rayleigh–Plateau numbers | kR 0.697, 9.02 R, 2.91 √(ρR³/σ) | confirmed in the lecture (eqs 11.30 to 11.33); Eggers and Villermaux give λ_opt = 9.01 h₀ and k_m h₀ ≈ 0.7 (their eq. 58) | **Cited** |
| Pinch-off law h_min = 0.7 (γ(t₀ − t)²/ρ)^(1/3) | §1.2 | confirmed (introduction, before §2.1; developed in §4) | **Cited**, Eggers and Villermaux 2008 |
| Savart's figure | Fig. 7, 6 mm jet | confirmed; Fig. 8 is the 1887 pipette drop, Fig. 9 Rayleigh's Plate I | **Cited** |
| Satellite drop size ratio | unconfirmed, "look in §3.3" | still none: §3.3 only says one paper ([159]) estimated main and satellite sizes by third-order perturbation theory, and §4.7.1 says satellites form at every break-up (bimodal sizes) without a ratio; Carnevale et al. give only a power law for the satellite count. Satellites stay out | **Cited** (absence) |
| Coalescence bridge eq. 1, A 1 to 1.25 measured, 1.62 simulated | quoted | confirmed; Fig. 3a is the bottom view through the bath, a water drop of R₀ 0.9 mm, rings ahead of the bridge read as interfacial waves | **Cited**, Deblais et al. 2024 |
| Capillary length | drops below it spherical caps, above it flattened | confirmed; water about 2.7 to 3 mm; the page gives no puddle-height formula (2 l_c sin(θ/2) stays unconfirmed, de Gennes et al. not opened) | **Cited** |
| Quilez smooth minimum | log2 form | confirmed: the current article's exponential form is −k log₂(2^(−a/k) + 2^(−b/k)) with k unscaled; optics.md [S25] rescale note holds | **Cited** |
| Touch of the three large drops | 46.888 px at +0.1689 g | 46.888 px for two outlines (g ÷ 2 ln 2, 65 × 0.72135); 46.85 px with the third drop's pull included, +0.1685 g. Difference 0.04 px: the catalog's 46.89 stands | **Computed** |
| Table row "46.80 px" | +0.166 g | +0.168 g (k = 30 + 100 g) | **Computed**, fixed in section 4 |
| Gear drop swell at k 60 | 3.2 px | 3.18 px (top at 128.18 for r 125) | **Computed** |
| Row of ten, touch | 33.90 px | 30.64 px with all ten drops summed (33.90 is two drops alone); height 49.3 px at k 30, 50.5 px at the true touch | **Computed**, fixed in section 4 |
| Thread capsule in the drops' group | "k 3 to 8 keeps 33.8 to 34.0 px" | true only while a drop and the capsule are apart; a full drop on the full thread gives 34.4 (k 3), 35.8 (k 5), 39.0 (k 8). Absorbed drops must shrink; k ≤ 5 | **Computed**, fixed in section 4 |
| Rayleigh–Plateau optimum | kR 0.697019, λ 9.0144 R, ω² 0.117881, e-fold 2.9126 | reproduced to every digit; λ(R 9) 81.129 px, drop r 17.018 px (1.8909 R), ten wavelengths 811.29 px, thread 799.29 px cylinder and 817.29 px overall (814.72 for r 17), half-body volumes 10,322.45 against 10,322.45 px³, ln 20 ÷ 0.34334 = 8.7253 so a 200 ms break-up is 22.92 ms a unit | **Computed** |
| Thread radius for a 763 px span | 9.30, 18.6, 83.9 | 9.32, 18.64, 84.0 | **Computed**, fixed in section 4 |
| Flat-top bevels | 36 px (57.6 under the 22° rule) | 35.6 px (56.9); speed and power 18 px (28.8) confirmed | **Computed**, fixed in section 4 |
| Catalog row "9.015 R" | 9.014 R | stands: 2π ÷ 0.697 = 9.0146, the exact optimum gives 9.0144 | **Computed** |
| Torque, distance, yaw rate, race position, lap | "decoded, offset confirmed at check C" | **unverified** under AGENTS.md rule 1 (outside the 20 synthetic packets' fields); each now has a replacement from verified fields in section 5 (power ÷ ω, ∫speed dt over the timestamp, a_lat ÷ V, peak power) | rule 1 |
| `Signals` has no power field | not said | power is read from the packet (`power_watts`, verified), as `liquid_glass` and `bosch_ddu` do; `g_long` and `g_lat` are already low-passed at 60 ms in `SignalSmoother` | **Cited**, `crates/fh6-kit/src/cluster.rs` |
| Smooth-union trap | not said | `common::liquid::smooth_union` and `neck_half_width` are Quilez's **polynomial** smin (touch at k = 2g, 130 px for g 65), not the kit's exponential one. This dash's maths row is the exponential form: use `fh6_kit` `Shape::Blob` / `shape::smooth_union`, never the `common::liquid` helpers | **Cited**, `crates/fh6-clusters/src/common/liquid.rs` lines 195 to 235 |
| One blend length per group | implied | `Shape::Blob { pieces, smooth }` has one `smooth` for the whole group, so the thread and the ten drops share one k and the three large drops another | **Cited**, `crates/fh6-kit/src/shape.rs` |

Everything else in sections 1 to 9 was checked and stands.

### Reference images

Twelve files in `D:\FH6\dashes\liquid_morph\research\references\` (new; recorded with URL, licence and what each shows in that folder's `SOURCES.md`): the four Apple Newsroom images (same bytes as the Drive copies, SHA-256 checked), the Commons Rayleigh–Plateau photograph (a drip breaking into main and satellite drops, CC BY-SA 4.0), the Commons wavy-jet diagram (public domain), the Commons sessile-drop diagram (CC BY-SA 4.0) and lotus-leaf drops (CC BY-SA 3.0), Deblais et al. Figs 3 and 2 from arXiv, and the Eggers–Villermaux and MIT 18.357 PDFs (Figs 7 to 9 are on pages 4 and 5 of the first). Not fetched: the Argonne APS page (HTTP 403), and the WWDC videos (frames need a player; take them at 19:51 of session 323 and in 1:29 to 6:00 of session 219).

### 5-golden benchmark inspection

Read at 1:1 from `tests/golden/images/` on 2026-12-01 (`LiquidGlass_03_redline_strobe`, `PorscheAnalog_02_mid_cruise`, `BoschDdu_03_redline_strobe`, `Gt7HoodPro_hood_02_mid_cruise`, `RetroCyber_02_mid_cruise`).

- **LiquidGlass:** must beat its glass by being nothing but glass: no capsule plates round the figures, no lens over a rod, rims thin and lit by the studio, the gear lens no less legible than its gear 5 at redline; the shift lights must stay a clear strip that reads at a glance, as its 16-pod bar does, while being drops.
- **PorscheAnalog:** match its glance hierarchy (one gear and one speed each read in one fixation, nothing competing at the same weight) and its true-black gaps between bodies; it carries depth by hardware, this dash must carry it by refraction alone.
- **BoschDdu:** match its tabular discipline: speed and power digits tabular and steady on fixed cores, the shift strip's stages discrete and countable (ten drops, outside in), and the limiter strobe confined to the strip as its LED row is.
- **Gt7HoodPro:** match its dark-until-alert shift strip (the ten drops unlit and still at cruise) and its no-box legibility (numerals on black cores, no panel behind them).
- **RetroCyber:** match its black separation (lit things on true #000 with nothing grey between) and its honest light source (the light is under the glass and bent by it, as the phosphor is behind its filter).

### Kit & Prebuild Reuse Gate (pre-Penpot, read-only)

- `KPR1`: yes — `assets/clusters/liquid_morph/` does not exist on `main`; `PREBUILD.md` says LiquidMorph reuses the `liquid_glass` studio plate (seed 77203) and that its drops are optical glass computed from the outline. Finding: the unmerged WIP branch `claude/prebuild-followup-batch-a` (36df44d6, "prebuild: WIP follow-up batch A") holds `assets/clusters/liquid_morph/prebuild/computed/` with `sapphire_caustic_dome_0`, `_m25`, `_p25`, `sapphire_caustic_puddle_0`, `young_laplace_profile`, `ferrofluid_matcap` and `mercury_fresnel_lut`, with no `manifest.json` for this dash; masters are copied to `D:\FH6\dashes\liquid_morph\masters\prebuild-worktree\computed\`. The caustic tiles (Snell + Fresnel, n 1.768, `prebuild::luts::sapphire_drop_caustic`) and the Young–Laplace table (Bo 1.0, 90°, `fh6_kit::optics::young_laplace_bond`) answer three of section 8's four LIBRARY GAPs once merged.
- `KPR2`: yes — mapping: drops and thread `Shape::Blob` with `Outline::Circle`/`Outline::Capsule`/stadium pieces (`shape.rs`, `MAX_BLOB_PIECES` 64, `blob_field` in `shape.wgsl`); glass `OpticalGlass` with `materialize` (`paint.rs`) and `optic_glass`, `fresnel3`, `studio` in `shape.wgsl`; the break-up ripple `Ripple` (`paint.rs`); studio `Environment` (`paint.rs`) on the `liquid_glass` `studio_env.png`, analytic `studio` as fallback; springs `Spring`, `Hysteresis` (digits and the join state), `Strobe`/`StrobeClock` (limiter) in `anim.rs`; legibility `Pool` (`pool.rs`) for the numeral cores; `Dome` (`shape.rs`) for the drop profile; bloom pyramid for the light under the glass; `CarLogo`/`LogoIndex` for the logo zone. Missing in the kit: nothing required; the Young–Laplace edge is on the WIP branch only.
- `KPR3`: yes — reuse `common::hero_gear::HeroGear` (gear timing, `was_upshift` for the break-up), `common::speed::TabularSpeed`, `common::label` (`micro_label`, `logo_zone`, `metric`), `housing.rs` (no housing: `Some(false)` style default, this dash has no frame), `review.rs` (`STATES`, `sequence_frame` for the 60-frame break-up check). Do not reuse `common::liquid::smooth_union`/`neck_half_width` (polynomial, wrong maths for this row), `common::glass_plate` (`GlassPlate` is a plate; only `dimming_pad` may serve a core), or `common::shift::draw_pod` (pods are not drops). `RACE_PAGE`/`LapTracker` are not on `main` and not needed.
- `KPR4`: NOT ASSESSED — pre-cloud item; `tools/asset-forge/src/recipes/liquid_morph.rs` is the empty registered stub. Finding: the hero library (`hero/rig.rs`, `sdxl.rs`, `texture.rs`) and the pilot's `recipes/liquid_glass.rs` studio-plate recipe are what the bespoke dark panorama and Blender environment should call.
- `KPR5`: yes — the only departures from inventory are the bespoke darker studio panorama and environment (section 8), justified there (rims must stay thin lines on black); the Young–Laplace edge needs its optics.md addition first, as section 8 says.
- `KPR8`: NOT ASSESSED — the WIP caustic tiles were not opened at 1:1 here (masters are 4096²); the dash thread checks seams and the wrap-around splat before shipping.
- `KPR9`: NOT ASSESSED — no SDXL prompt exists yet; the panorama prompt must describe only the studio (softboxes, strip lights, black cyclorama), never a gauge or dial.
- Finding: `ferrofluid_matcap` and `mercury_fresnel_lut` in the WIP liquid_morph prebuild are metal looks; the glass rule bars them from this dash (they belong to `KineticLiquidMetal`'s family).

### Layout that is not the shared skeleton

The brief's starting layout (gear drop in the middle, speed and power drops either side on one line, a bead row above, a channel below) is the skeleton the audit found. **Our reading, proposed for the Penpot board:** one liquid figure that hangs, a drip seen in Rayleigh's 1887 sequence (Fig. 8) and in the Commons drip photograph, where every body is an instrument.

Coordinates are local (4K px from the cockpit anchor, y down) with the 3840 × 2160 frame position after the arrow (anchor 1920, 1835; envelope x 1200 to 2640, y 1515 to 2075).

| Part | Local | Frame 3840 × 2160 | What it reads |
|---|---|---|---|
| The strand: ten drops Ø34 at 81 px pitch, becoming the 18 px thread | y −240, centres x −364.5 to +364.5 (thread −408.6 to +408.6) | y 1595, centres x 1555.5 to 2284.5 (thread 1511 to 2329) | **the tach and the shift lights in one body**: the rev light runs under the strand from the left (rpm_fraction, `ribbon` spring), the drops light by stage outside in and run into the thread; the brief's separate channel at y +170 is dropped |
| Etched rpm numerals | above the strand, y −290, cap 28 | y 1545 | the car's scale, on black, outside every drop |
| Gear drop Ø250, numeral on a still core | (0, −40) | (1920, 1795), y 1670 to 1920 | the gear; hangs 58 px under the strand |
| Speed drop 280 × 150 | (+306, +70) | (2226, 1905), x 2086 to 2366, y 1830 to 1980 | speed, tabular |
| Power drop 280 × 150 | (−306, +70) | (1614, 1905), x 1474 to 1754 | power and the pull's peak |
| Labels etched on black | y +170 | y 2005 | Titillium Web, under each drop |
| Logo zone | (0, +205) | (1920, 2040) | brand or name |

The side drops move down and in so that their gap to the gear drop is still 65 px along the line between the nearest points: centre distance from the gear centre to the stadium's end circle is 125 + 75 + 65 = 265 = √(241.1² + 110²) (**Computed**), so section 4's join maths (touch at 46.89 px, +0.169 g) holds unchanged. Under power the three join into one hanging body, a "Λ" of glass under the strand; at cruise and under braking they are three drops. At the shift point the strand is one thread; on the upshift it breaks into ten drops and the gear numeral changes in the drop that hangs from it, so the figure reads as a drip and the shift moment is the drop releasing.

How it differs from each sibling at thumbnail size: **VisionPetals** — a centred flower of overlapping petals with a bead row above and bare speed at the side; here nothing overlaps, everything merges, and there is no separate bead row (the strand is the tach). **LorenzButterfly** — two trails in the x–z plane on a ticked parabola; here no trails, only bodies. **SuminagashiMarble** — a wide tray with ink rings round a centre stone and a lamp row above; here no tray, rings or stones. **KaleidoscopeMirror** — a centred Ø380 eyepiece of mirrored chips, arc and lamp row; here no circle frame and no symmetry beyond the mirror of the two side drops. **GoldenAngle** — a field of 275 seeds in an ellipse with pads either side on one line; here five bodies at most, the side drops lower than the gear. **HopfFibration** — gear and speed on one line at the top, rings below; here the readings hang down from the top. **HyperbolicTiles** — two discs either side, gear and speed stacked in the middle; here one central drop. **FaradayMandala** — one Ø760 dish with a rim tach and a lamp row; here no dish and the tach is the strand. Still shared with the skeleton: gear central and speed to the right, which glance rules keep.

### Open questions (97% rule: listed, not guessed)

1. The drip moment (strand reaching down to the gear drop at the shift point) needs the strand and the gear drop in one group, but the kit has one blend length per group (k ≤ 5 for the strand, 20 to 60 for the large drops). Options for the board: a neck capsule piece in the strand's group growing down to the gear drop's top, or no physical join (the light only). Not decided here.
2. Moving the shift lights into the tach strand and dropping the y +170 channel departs from the brief's Rank 3 channel; the direction check decides (the brief outranks this note).
3. Is the WIP prebuild on `claude/prebuild-followup-batch-a` going to merge, and with a `manifest.json` for this dash? Until it does, section 8's caustic and Young–Laplace gaps stay open on `main`.
4. The Young–Laplace table on that branch is for Bond number 1.0 at 90°; the dash's drops at 4K px have no physical Bond number. Which Bo and contact angle the puddle edge uses is a board choice (and the optics.md addition section 8 asks for).
5. Satellite size ratio: no source read gives one; a paper on third-order perturbation (Eggers–Villermaux ref. [159]) was not opened.
6. Puddle height 2 l_c sin(θ/2) remains unconfirmed (de Gennes et al., chapter 2, not opened).
7. Braking: the brief parts the row, the family spec fuses it (section 9, item 3); unchanged and still for the handover.

### What the build thread can skip

- Re-checking the Apple quotes B1 to B12 and the session 323 and 219 chapter times (done above).
- Re-reading the MIT lecture, Eggers–Villermaux, Deblais et al., Carnevale et al., the capillary-length page and Quilez for the numbers in sections 3 and 4 (done; the satellite ratio and the puddle formula stay open).
- Re-computing section 4 and the catalog maths row (done; corrections applied in place).
- Labelling every telemetry input against rule 1 (done in section 5).
- Fetching the reference images listed by URL (done; `D:\FH6\dashes\liquid_morph\research\references\`).
- The 5-golden benchmark inspection (lines above).
- The pre-Penpot reuse gate `KPR1` to `KPR3` and `KPR5` (above); `KPR4`, `KPR8` and `KPR9` remain for the pre-cloud step.
- Proposing a layout that is not the shared skeleton (above; the board still decides it).
