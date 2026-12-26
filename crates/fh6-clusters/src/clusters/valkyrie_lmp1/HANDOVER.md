# HANDOVER: Dash · ValkyrieLmp1 (catalog row 13)

Build #9, catalog row 13 · Hypercar · target `recreation` · Race Dash family · cockpit and hood. Thread "Build ValkyrieLmp1 dash", branch `claude/project-thread-rck9qi`, draft PR #19. **Result:** ✅ complete. **Goldens:** TJX ruled "Cloud lavapipe only" (29 Nov), then "Merge PR #76 now" (relayed by the coordinator, 30 Nov): since PR #76 (main 091386d) `golden_images` compares only on lavapipe and renders without comparing on the card, so this dash's goldens are written later, when a cloud run regenerates all of main's goldens on lavapipe. Until then `tests/golden/images/ValkyrieLmp1_*.png` are main's scaffold goldens, unchanged by this branch.

## Exit criteria
| Criterion (CLUSTER_PROMPT.md) | Met? | Evidence |
|---|---|---|
| Introduction posted, thread not archived | yes | the thread's first message, `DASH ValkyrieLmp1` (28 Nov and again on resume, 29 Nov) |
| `RESEARCH.md` with sources | yes | five passes, sources linked; pass 5 with the two reference photos |
| Penpot page `07 · ValkyrieLmp1` with 4 states per view, IDs in README and here | yes | board v3 (8 states + notes) and v3.1 (chin); IDs in `README.md` and under "Penpot" below |
| A bespoke ComfyUI and a bespoke Blender asset used, with `ASSETS.md` rows; before/after pair; masters on Drive | yes | `assets/clusters/valkyrie_lmp1/ASSETS.md`; "Assets and masters" below |
| Module complete, no TODOs, goldens pass | yes | module complete; `golden_images::valkyrie_lmp1` passes on the card under PR #76's rule (renders, no comparison); the dash's own goldens come with main's lavapipe regeneration (TJX: "Merge PR #76 now") |
| 4K renders, 60-frame sequence, product page in `mockups/ValkyrieLmp1/` | yes | rendered on the PC (RTX 3070 Ti) into `E:\fh6-scratch\valkyrie\final\` (C: was full; TJX "use disk e for all for now"), four sets: Brand, Name, Both, face off |
| Live bench report and GPU time < 0.5 ms | yes | "Performance" below |
| Direction check posted and self-reviewed to a go | yes | "Direction check" below (go with changes, all changes done) |
| Every closing-review line yes, or reported | yes | "Closing review" below; each no is a line that cannot be fixed afterwards or a reported finding (see "Review panel") |
| Visual review V1 to V26 | yes | "Visual review" below |
| Six-lead review panel before the merge | yes | "Review panel" below |
| Handover written, merged by this thread, MERGED posted | yes | merged by rule 16 after the gate in "Verification output" |
| Draft PR since the first push | yes | T-J-X/Forza-Revampled-Telemetry#19 |

## Penpot
Page `07 · ValkyrieLmp1` (`0642f537-df59-8061-8008-fdd5a2ae4179`) in the master file. Board v3 (current), y 15600: cockpit `01_idle` `c4ded198-68a6-8085-8009-03d1de23d93b`, `02_mid_cruise` `…03d1defd6ee5`, `03_redline_strobe` `…03d1dfa1eac6`, `04_drift_braking` `…03d1e0533a3d`; hood `…03d1e0f7fc04`, `…03d1e194511c`, `…03d1e2345532`, `…03d1e2e44c0d`; "what changed and why, and the build scope" `…03d1e38decd9` (every change of 29 Nov is a note there before its code). Board v3.1, the chin: `61d609ec-f984-8082-8009-04dc2f818399`. No board PNG was saved to disk (the local writers' `export_shape` shows a board in the chat only), so V16 is answered from that view beside the render.

## Frozen expectations (fh6-visual-review step 1)

Written on 2026-11-28 before the first build was rendered. Later answers never edit this section; a changed tolerance is logged under it with its reason.

### Rank order
1. Gear (inside the rev counter, `race` 800, cap 176) and the ten shift lights above the window.
2. Tabular speed left of the dial (cap 112, ghost 8s at 2 to 3%).
3. The round rev counter: the lit arc in `primary`, numbered 0 to 12 in thousands.
4. Power readout and the 4 s engineer trace on the right; the two shoulder encoders (pedals left, power share right).
5. The forged-carbon wheel face, the window rim, the partition, labels, the TC and ABS lamps when dark.

### Feature inventory of the real display, with tolerances (from RESEARCH.md)
| # | Feature | Reference | Tolerance |
|---|---|---|---|
| F1 | A carbon wheel face around a black screen | evo, the replica | the face reads as carbon at full frame without zoom; the window is true black inside |
| F2 | A round rev counter that dominates the screen | PistonHeads | the dial is the largest element in the window; its diameter is at least 40% of the window width |
| F3 | Numbered to 12 (thousands) | PistonHeads | numerals 0 to 12 on an 11,100 rpm car, each legible on a 1:1 crop |
| F4 | Blue rev counter | the replica | the lit arc's hue in the blue band (probe hue 190° to 215° with the factory palette) |
| F5 | Ten shift lights, 1 + 8 + 1, above the screen | the replica | exactly 10 lenses counted on the strip crop; eight in one partition, one on each shoulder |
| F6 | Blue shift lights | evo | lit pods below the shift point in `primary` (blue); the `shift` role at and above the shift point |
| F7 | First change-up light well short of the limiter | PistonHeads | the first pods light by about 8,600 rpm on an 11,100 rpm car |
| F8 | Gear at the screen's centre | the replica | the gear's centre within 10 px of the dial's centre line x = 0 |
| F9 | A digital speed | Car | tabular speed readable on every state |
| F10 | ABS and TC indicators | the replica | two lamps, dark unless their derived condition holds |
| F11 | Rotary dials beside the screen | Wikipedia, the replica | two knurled rings on the shoulders, read as machined metal at full frame |

### Key frames
- The limiter is reached at frame 29 or 30; the strobe runs over frames 30 to 41 (only the LED strip flashes, 10 Hz, equal on and off phases; the dial's red-zone rim holds a steady `shift`).
- The gear changes 3 to 4 at frame 42; the new gear shows on the first frame after the data changes.
- Idle frames 0 to 9 settle with no sweep the data does not drive.

### TJX's rejection patterns, to check against named crops
- (a) Looks nothing like the real car's display.
- (b) Faint textures on vector shapes; materials that show only at 2x zoom.
- (c) One slab with blobs stuck on, or a backing panel the real display does not have. Here the wheel face is the real display's own hardware (the Valkyrie's screen sits in its carbon wheel); it must read as that, not as a generic panel.
- (d) Flat modern widgets instead of the 2027 bar.
- (e) Glass dashes only: not applicable (no glass layer; the cover glass is part of the Blender render).

### Tolerance changes logged after freezing
- 2026-11-28, board v2 (TJX's rule in CLUSTER_PROMPT.md "The bar": replace what the game does not send): the rev tunnel and the friction circle were added, the window widened from ±440 to ±470, the dial went from r 204 to r 190 (diameter 380, still at least 40% of the 940 px window, F2), and speed went from cap 112 to cap 104 so that three tabular cells fit between the window edge and the dial.
- 2026-11-28, direction check: the gear went from cap 176 to cap 168 (centre y 12), so it clears the RPM x1000 label by 16 px. It is still the largest glyph.
- 2026-11-29, before the closing-review renders (board v3, build scope): the friction circle's full scale is 2.5 g with faint rings at 1 g and 2 g (the car pulls about 2 g, RESEARCH.md third pass). Board v3's tyre-temperature pips and lap delta are deferred until the real-game check (C) confirms those fields' units, so they are not expected in this build.
- 2026-11-29, the housing-off variant (TJX on resume: "remember we also have a version of this without the slab"): the closing review renders and checks both, with the wheel face on (default) and off (`"Housing": {"ValkyrieLmp1": false}`). Expected with the face off: every element except the face is in place; the encoder labels and unlit tracks read at the same on-screen brightness as with the face on (within 10/255 on a 1:1 probe; research pass 3 measured 46 against 117 before the `level_alpha` fix); nothing outside the window is a grey box; F1 and F11 do not apply (no carbon face; the knurled rings belong to the face render).
- 2026-11-29, F1 is held to the rule "reads as carbon at full frame without zoom": the build-1 Blender face failed it (flat grey: the computed chips at 1 to 5% under a mirror coat); the forged carbon is rebuilt (ComfyUI restyle, levels stretched, coat 0.3) before these renders.

## Direction check (2026-11-28, first build of board v2, procedural wheel face)
Renders: `mockups/ValkyrieLmp1/` (preview-export on lavapipe). Fresh-eyes reviewer packet: `mockups/blind/913/` (A.png and 8 glance frames, no logo zone, no reference photos).

Cold description (step 2), written before the board or notes were opened: the frame shows a dark angled wheel face with a row of 8 rectangular lenses in a partition and one more on each shoulder. In the middle is a black screen holding a blue 240° arc numbered 0 to 9, with the white gear "4" at its centre and faint concentric rings behind it. "118 MPH" sits to the left, and "POWER 104 HP" with a small three-line trace to the right. Under the speed is a small crosshair circle with a dot; under the gear are the TC and ABS pills. Two round encoders sit outside the screen, with a green arc on the left and a blue arc on the right. The eye goes gear, then speed, then arc, then power. The face reads as flat grey, not as a material.

Rejection patterns: (a) a real Valkyrie owner would see the 1+8+1 blue lights and the round counter, but no reference photo could be fetched, so this is NOT ASSESSED; (b) no faint textures (the face is flat until the renders arrive); (c) the wheel face is the real display's own hardware, but in procedural form it reads as a flat slab; this is a no until the Blender face lands; (d) the arc, tunnel and pods read as instrument hardware, not flat widgets; (e) not applicable.

Fresh-eyes reviewer (once, seed 913). Its findings and what was done:
- It noticed first the gear, then the speed, then the arc.
- It named the source as "don't know".
- Blind read: every gear right; every speed within 1. Zones were right on 5 of 8 frames; it missed high on frames 25, 53 and 23 (92%, 80% and 83% of the limiter), reading the boundary as mid. **Fixed:** a `caution` band now runs outside the arc from rev stage 2 to the shift point, so the approach to the limiter reads on the dial.
- The gear's glow washed over the RPM label (frame 11). **Fixed:** the gear bloom is cut to 50% and the gear is cap 168 with a 16 px gap (`review/window_1to1.png`).
- Ghost 8s read as a smudge, and the unit sits under the 3-cell field. **Not fixed:** this is the house TabularSpeed (ghost 3% on screen, fixed cells).
- The shift lights are blue only. **Not fixed:** deliberate; the real car's lights are blue (evo), and `shift` takes over at the shift point.
- Small labels. **Not fixed:** they are rank 5 at cap 16 and carry no dynamic value.
- The encoders have no ticks and muddy maroon rings, and the housing is flat. **Not fixed yet:** this is the procedural face; the Blender knurled rings and forged carbon replace it once the reworked texture lands.
- The TC/ABS pills are unclear when dark, and the trace is sparse at a steady state. **Not fixed:** they are dark by design, and the trace draws only the data.

Measured (step 4):
- `glance` gear 11.3 to 15.2:1 and speed 16.6 to 17.4:1 in all four cockpit states; hood gear 9.4 to 13.0:1 and speed 13.5 to 14.7:1: yes.
- `flash --frames 30-41`: only the 10 lenses flash, at 10 Hz with 3 on / 3 off. The worst field is 8274 of 21526 px². The tallest block is 34 px: yes. One 17×11 px area at (169, 77) local is the lit arc's head following the rpm bouncing off the limiter (data). The power digits flickered at first; **fixed** by feeding the readout the packet value through 5-unit hysteresis.
- `motion`: idle frames 1 to 9 at 0.00% change; frame 10 is the pull starting.
- `stretch`: 0 px lit outside the envelope plus 40 px.
- `probe`: the arc's lit colour is #04618B (HSV hue 199°, F4 blue band).

DC lines:
- V1 yes (expectations frozen above before the first render).
- V2 yes (cold description and rejection patterns above).
- V3 yes (one fresh-eyes reviewer; findings recorded above).
- V4 yes (gear first).
- V6 yes (glance figures above).
- V10 yes (squint and luminance view: the labels and the face fade first, then the gear).
- V13 **no** ("don't know"). The Valkyrie wheel OLED is obscure, and the reviewer had no reference. Logged as a line that cannot be fixed by the dash; the recognisable parts (1+8+1 blue lights, round counter numbered from the limiter, gear at the centre, encoders beside the screen) are all in.
- V14 yes for layout, geometry and colour: F2 dial 380 px against the 376 px minimum; F3 numerals 0 to ceil(limiter) (0 to 9 on the 8,700 rpm review car, 0 to 12 on 11,100); F4 hue 199°; F5 10 lenses counted by `flash` (8 in the partition, 2 on the shoulders); F8 gear x = dial x = 0; F9 speed in every state; F10 two lamps; F7 first pods at stage 1 (0.75 of the shift rpm: 8,076 rpm on an 11,100 rpm car, under the 8,600 tolerance).
- V15 NOT ASSESSED (no reference photo could be fetched; the proxy refused the replica review's images).
- V16 zones yes (`review/board_vs_render.png`: every board zone in place). "Clearly richer than the board": **no** until the Blender face replaces the procedural one.
- V17 **no**, for the same reason (the materials are flat).
- V19 not applicable (no glass layer).
- V20 yes.

Decision: **go with changes**. The concept holds. Changes: the Blender wheel face (forged carbon, knurled encoders, LED caps) once the reworked texture lands, then V16 and V17 are walked again at the closing review.

## Visual review (closing review, 29 Nov)
Renders: the PC's RTX 3070 Ti (DX12), `preview-export --cluster ValkyrieLmp1` into `E:\fh6-scratch\valkyrie\final\` as `f_brand` (default), `f_name` and `f_both` (`--logo-zone`) and `f_off` (the wheel face off, from a local uncommitted build: see "Shared places touched"). Review images under each set's `review/`; the crops kept are `docs/handover-shots/cluster-valkyrie_lmp1-*.png`.

Cold description (step 2), written from the 02 cockpit composite, its mirror and its luminance view before the notes: a marbled dark-grey forged-carbon face with angled shoulders holds a black screen; a row of ten smoked lenses runs along the top, eight in a raised partition and one on each shoulder. In the screen a blue 240° arc numbered 0 to 9 with "RPM x1000" wraps a white "4", with faint receding rings behind it. "118 MPH" sits left of the arc, a small dot in a circle with "G" under it; "POWER 104 HP" and a three-line trace captioned "THR BRK STR · 4 S" sit right; "TC" and "ABS" are dark pills under the gear. Gold knurled rings with a green and a blue arc sit on the shoulders, labelled PEDALS and POWER %. Under the screen the chin prints "TJX" and "PORSCHE". The eye goes gear, speed, arc, power, rings. The face, the rings and the lenses read as rendered objects; the screen's contents are flat light, as an OLED's are.

Failure first: the likeliest rejection was the face reading as a cheap surface (the cold reviewer's "crushed foil"); fixed (see V3). Patterns: (a) looks like the real display: partly, see V13 and V15; (b) materials only at 2x: no, the carbon and the gold knurl read at full frame (`cluster-valkyrie_lmp1-after_02_mid_cruise_cockpit.png`); (c) one slab with blobs: no, the face is the real wheel's own hardware and can be turned off (`cluster-valkyrie_lmp1-housing_off_03_redline_strobe.png`); (d) flat modern widgets: no for the hardware; the screen is deliberately flat light (race-dash rule, no ornamental glow); (e) glass: not applicable.

Cold reviewer (once, seed 2911, packet `E:\fh6-scratch\valkyrie\blind\2911\`, logo zone masked, R1 = the real car's press interior crop, R2 = the licensed replica's dashboard). In its words: first "the gear '4'", second "the speed '118'", third "the gold knobs at the sides"; source: "don't know". Findings and what was done:
- "THR BRK STR · 4 S" "touches or is cut by the border": **fixed**, the caption is right-aligned on the trace's edge (`mod.rs`, `g::TRACE_LABEL`).
- The face "reads as crushed foil or a plastic bag": **fixed**, the ComfyUI restyle runs at denoise 0.35 (was 0.5) so the chips keep cut edges, tiled at 2200 px for finer marbling (before/after posted in the thread).
- Unlit pods look like "flat, matte grey-blue plastic slabs": **fixed**, smoked near-black caps (`led_cap([0.0, 0.06, 0.11])`).
- Knobs carrying gauge arcs look odd: **not fixed**, deliberate (board v2: the encoders carry the pedal and power-share arcs that replaced the brief's TC/ABS and boost/fuel arcs).
- Ghost 8s read as a leftover digit: **not fixed**, the house `TabularSpeed` (as at the direction check).
- TC and ABS look like disabled buttons; small labels unreadable at glance size; the G meter small: **not fixed**, rank 4 and 5 by design; the lamps light on their conditions.
- The concentric rings behind the gear add clutter: **not fixed**, it is the rev tunnel, the board's replacement for the dropped lap-delta crown, dim at idle and lit by the revs.
- "118" close to the arc's start: **not fixed**, `speed_right < dial_left` is asserted in `layout_stays_inside_the_envelopes_and_clear`.
- Purple pods and a white arc at the limiter: the palette's `shift` role (house rule), not the real car's colour (not established in any source).

Blind read (seed 2911; key `E:\fh6-scratch\valkyrie\blind_key_2911.txt`), reader / key:
| Frame | Gear | Speed | Zone | Lights (reader / crop) |
|---|---|---|---|---|
| glance_01 | N / N | 0 / 0.0 | low / low | dark / dark |
| glance_02 | 3 / 3 | 92 / 92.5 | limiter / limiter | all lit / all lit |
| glance_03 | 3 / 3 | 79 / 79.2 | high / high | partly / partly |
| glance_04 | 4 / 4 | 93 / 93.0 | mid / mid | partly / partly |
| glance_05 | 4 / 4 | 118 / 118.0 | mid / mid | dark / dark |
| glance_06 | 3 / 3 | 55 / 54.6 | mid / mid | dark / dark |
| glance_07 | 3 / 3 | 92 / 92.5 | limiter / limiter | all lit / all lit |
| glance_08 | 4 / 4 | 93 / 93.1 | mid / mid | partly / partly |

Lines:
- V1 yes: the tolerance changes of 29 Nov were logged above before the closing renders were opened.
- V2 yes: the cold description and the patterns above.
- V3 yes: one cold reviewer, once; each finding recorded above.
- V4 yes: "the gear '4'" first.
- V5 yes: every gear and zone right, every speed within 1, the lights as each frame shows them (table above).
- V6 yes: `glance` on the cockpit composites, gear 13.8 / 19.0 / 16.1 / 16.8:1 and speed 16.9 / 17.6 / 17.6 / 17.3:1 (01 to 04); hood gear 13.4 / 18.3 / 15.4 / 15.6:1, speed 14.8 / 14.8 / 13.4 / 14.8:1; lit pods 5.8 and 6.3:1 (hood 5.3 and 6.0:1). The pods' "no" in 01 and 02 is the unlit strip, which carries no information.
- V7 yes: dark, partly lit (shoulders, then pairs) and all lit in `shift` are plainly different in the squint frames; the strobe's off phase shows the smoked caps.
- V8 yes: gear cap 168 (hood 118), speed cap 104 (73), power cap 56 (39), numerals cap 26 (18.2), labels cap 16 (11.2: rank 5, no dynamic value); pods 76 x 30.
- V9 yes: the flash map marks no digits; power held by 5-unit hysteresis, speed by `TabularSpeed`.
- V10 yes after the panel's fix: in the squint view the labels, the face and the rings go first, then the encoder arcs (now at 55% of their role's light, under the rev arc), then the arc, then speed and gear.
- V11 yes: `static` over the 4 states and frames 10 to 59 of the final re-render keeps p95 at or under 0.2 and dimmer than the data. Areas it lists over the cap, explained: the rev arc's base (p95 0.40, the live arc that idle rpm keeps lit in every frame), shared strokes of live speed and power digits (0.93), and three major ticks at 0.23 on 114 px each (`TICK_ALPHA` 0.40). The resting brake line and the boxed trace are gone. The face's median is #353535; the unlit lenses #2D3032 (0.029), under the face.
- V12 yes: red only for the limiter band, braking (the brake trace and arc) and alarms; the brake trace no longer rests on the baseline in red. `cvd`: the stages read by count, the lamps by text, the encoders by position; the trace's brake and steer differ by width and position, not luminance (reported). The product page's base-hue badges count the hardware plate (a shared-tool request; reported).
- V13 **no**: "don't know". It cannot be fixed afterwards and is reported; the recognisable parts are all in (V14).
- V14 yes: F1 the forged carbon reads at full frame (face median #353535 with visible chips; no on the build-1 plate, rebuilt); F2 dial 380 px against the 376 px minimum; F3 numerals 0 to 9 on the 8,700 rpm review car, 0 to 12 on an 11,100 rpm car (`scale_top_rounds_the_limiter_up`); F4 arc #00B4FF, OKLCH hue 237 (HSV 198°, in the 190 to 215° band); F5 10 lenses (`flash` areas 1 to 10: 8 in the partition, 2 on the shoulders); F6 blue below the shift point, `shift` at it (probe #BA8FFF on the limiter); F7 first pods at stage 1, 0.75 of the shift point (8,076 rpm on an 11,100 rpm car, under 8,600); F8 gear x = dial x = 0; F9 speed in every state; F10 two lamps, dark unless derived; F11 gold-knurled rings, rendered.
- V15 **no**: blurred, R1 (the real car) and the render share a gear inside a round arc at the centre of a dark textured face, gold accents and figures beside the dial, but the masses differ in both orders (portrait screen and a red C-arc against a landscape cluster with a blue 240° counter, R2's form). It is the deliberate change of step 1's rule (the parts, not the wheel's shape) and is reported as such.
- V16 yes: every board v3/v3.1 zone sits where the render has it (the `export_shape` views of v3 02 and v3.1 beside `cluster-valkyrie_lmp1-after_02_mid_cruise_cockpit.png`); the render is clearly richer than the board's flat face.
- V17 **no**: forged carbon, gold-anodised knurl, spun caps, anodised partition and smoked lenses can each be named at full frame, but the knurl aliases at 3x and the spun caps' streak runs across the key and doubles under G (panel; an asset follow-up). Reported.
- V18 **no**: the knurl (M6), the spun caps (M3, L2, L3) and the face's missing coat band (C1) fail; the lenses (E1) pass after the smoked filter. An asset follow-up; reported.
- V19 NOT ASSESSED: no glass layer.
- V20 yes: `stretch` 0 px outside the envelope plus 40 in all four cockpit states and the hood strobe; corners off; no banding in the face or the pods' glow.
- V21 yes: gear, stages and digits change on the data's frame; the arc follows rpm unsmoothed; `motion` 0 stalls.
- V22 yes on the final re-render: only the 10 pods flash, at 10 Hz, 3 on / 3 off; worst field 7,668 of 21,526 px²; tallest 30 px; no other flashing area (the arc's head now holds at the limiter). Slow rates and the one-second count: NOT ASSESSED (sequence too short; section 8).
- V23 yes: the new gear reads on the first frame after the data changes, with no blank or doubled glyph; the shared `HeroGear` entry (24 px slide, 1.12 scale, settled by frame 44) overlaps "RPM x1000" for two frames (reported; a per-dash entry size is a shared-code request).
- V24 yes: `motion` flags one spike, frame 10 (gear N to 3 as the pull starts, per `key`); every other change maps to data.
- V25 yes: the before (main's scaffold golden, `cluster-valkyrie_lmp1-before_02_mid_cruise_scaffold.png`) had no hardware and none of the real display's parts; that is gone, and nothing it did better is lost.
- V26 NOT ASSESSED: TJX ruled the goldens lavapipe-only ("Cloud lavapipe only", then "Merge PR #76 now"); this dash's goldens are written in main's lavapipe regeneration, not by this thread.

What the review set could not show (section 8): refraction (no glass); a fully blind recognition (the reviewer receives `AGENTS.md`); the board overlay from a saved PNG; hood legibility over a bright scene; slow flashing and the one-second count; reduced-flash mode (judged from the code: with `input.reduced_flash` the strip breathes at 2 Hz instead of strobing); the light swing (lateral G is 0.12 g in the sequence; the face crossfades its three keys between 02 and 04).

## Closing review (fixed checklist)
**A. Hard rules**
1. yes: no button mask in the module.
2. yes: no stub or hardcoded telemetry. Derived and named: the TC and ABS lamps (body slip, G and pedals, as BoschDdu derives them) and the power share (of the highest power seen in this car). Lap, tyre and slip-ratio fields are not used (not confirmed on a capture).
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` outside tests.
4. yes: `format!` only in `new()`, `Box::new` only in `make`, `collect` only in tests; the chin clones the logo strings only when the car or the zone changes; `warm_frames_do_not_allocate` passes (`dash_gates` 10 passed).
5. yes: GPU on the RTX 3070 Ti, final re-render, face on: 01 0.130, 02 0.196, 03 0.205, 04 0.201 ms, hood 0.100 / 0.157 / 0.160 / 0.159 ms, sequence p50 0.200 and p99 0.204 ms (`E:\fh6-scratch\valkyrie\pe_f2_brand.log`); face off: sequence p99 0.078 ms (`pe_f2_off.log`).
6. yes: live bench "CPU per frame" p50 0.686 ms (p99 0.938) with ValkyrieLmp1 against 0.718 ms (p99 0.984) with the scaffold Gt3RsApogee: the dash's own share is under 0.3 ms (it measures −0.03 ms, inside the noise). See "Performance".
7. yes: rpm, speed and gear are drawn from the packet values each frame; only the power share is smoothed (tau 0.10 s).
8. yes: the cluster draws only when the host draws it; it has no path of its own.
9. yes: Rust only; bpy lives in the hero library as Rust strings.
10. yes: commits by TJX with no trailer; no real name, user path or personal email in tracked files; the source links checked.
11. yes: nothing copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes: check, clippy, rustfmt, the unit tests and `dash_gates`, with their output in "Verification output"; `cargo test -p fh6-clusters valkyrie_lmp1` passes under PR #76's rule.

**B. Rendering laws**
14. yes: kit colours, premultiplied; levels through `on_screen` and `level_alpha`.
15. yes: G5 hostile telemetry passes with no repairs; `scale_top` clamps 4 to 20; divisions guarded.
16. yes: the three plates per view load once in `new()`; without them `draw_face` draws a procedural face (`dashes_build_and_draw_without_assets` passes).
17. yes: MTSDF text, tabular speed and power, numerals follow `input.fonts.display`.
18. yes: off pixels transparent; the window is the screen's own black.
19. yes: no wall clock; state in `&mut self`. The goldens' twice-run belongs to the lavapipe session (V26).
20. yes after the panel: palette roles and tokens in `draw()` (the dial track and the unlit lamps no longer use literal colours); the procedural fallback face keeps its hardware greys, drawn only without the plates.
21. yes: no glass or spectral effect.

**C. Design**
22. yes: V4, V6, V10.
23. yes: V6, both views.
24. yes: drawn round the cockpit and hood anchors and inside both envelopes (unit test and `stretch`).
25. yes: `RESEARCH.md` names the Aston Martin Valkyrie's wheel OLED with sources and the two photos; every recognisable feature matched or listed as a deliberate change.
26. yes: each part a zone of `g`; the face is the real display's hardware and can be turned off.
27. yes: V17.
28. yes: the strobe (10 Hz, pods only, steady red band) and the gear change (on the data's frame) in the sequence.
29. yes: palette roles, `input.fonts` and `input.logo` (all three LogoZone modes, `cluster-valkyrie_lmp1-chin_logo_zone_modes.png`).

**D. Workflow and assets**
30. yes: research, Penpot, ComfyUI, Blender; every later change was a board note first, and every asset change was re-rendered.
31. yes: page and IDs above and in `README.md`.
32. yes: the ComfyUI-restyled forged carbon and the Blender wheel face, both visible, with rows in `ASSETS.md`.
33. yes: plates 1:1 at 4K (1440 x 560 and 1760 x 400) and the texture master at 4096²; masters on Drive (below).
34. yes: every GPU job through `gpu-lock` (cloud for asset-forge; local for preview-export and the benches); `cloud down` after each batch; this thread's cloud spend $0.579 ($0.069 on 28 Nov, $0.510 on 29 Nov, `Dash_Tools\cloud\spend.jsonl`).
35. yes: "Direction check" above.
36. yes: `index.html` in each set, written by `preview-export`.
37. yes: the 60 s live bench ran with `mock-udp` streaming and no error: 5,598 frames, receive-to-present p50 0.779 / p99 12.865 ms, CPU per frame p50 0.686 / p99 0.938 ms; the sequence shows no jitter or flicker. See "Performance".
38. yes: findings and yes/no only.
39. yes: "Visual review" above.
40. yes: "Review panel" below.
41. no: the five goldens and Drive references were not inspected before Penpot (they were benchmarked after: TV1), and the closing KPR walk (above) has KPR7 and KPR8 open: the pre-build's knurl sprites unused, and the knurl seam and seam-pass cross in the assets. The order cannot be fixed afterwards; the asset defects are a follow-up. Reported.
42. no: AHP1, AHP2, AHP4 and AHP12 are no ("Audit lines"); each is reported or a follow-up.
43. no: OOP3 is no (the knurl and spun-cap speculars), an asset follow-up; OOP4 and OOP6 NOT ASSESSED with their reasons.
44. no: DGM2 (rank-4 and rank-5 print at the blur gate, bounded by the static cap) and DGM8 (the trace's brake and steer by luminance) stay reported; DGM14's gear 10 is NOT ASSESSED.

## Performance
On the PC (RTX 3070 Ti Laptop, DX12), the code at the panel-fix commit:
- GPU, `preview-export` (sequence p50 / p99): face on 0.200 / 0.204 ms, every state 0.100 to 0.205 ms in both views; face off 0.074 / 0.078 ms.
- Live bench, 60 s with `mock-udp --scenario bmw_m4_cs` (`mockups/ValkyrieLmp1/live_bench_*.md`, kept outside git):

| Run | CPU per frame p50 / p99 (ms) | Receive to present p50 / p99 (ms) | Frames |
|---|---|---|---|
| ValkyrieLmp1 | 0.686 / 0.938 | 0.779 / 12.865 | 5,598 |
| Gt3RsApogee (scaffold baseline) | 0.718 / 0.984 | 0.815 / 12.134 | 5,810 |
| ValkyrieLmp1, `--scenario parked` (idle-dimmed frames) | 0.606 / 0.795 | 0.661 / 0.856 | 3,448 |

The dash's own CPU share is under 0.3 ms (it measures −0.03 ms against the scaffold). Receive-to-present p99 misses one display frame on the dash and the scaffold alike (12.9 and 12.1 ms) while other threads' builds load the PC, and meets it in the parked run (0.86 ms): a host matter, not this dash's. Parked (OOP9): CPU 0.606 ms on idle-dimmed frames; the GPU of the idle state is 0.130 ms in `preview-export`.

## Verification output
On the panel-fix head (before merging `main`; CARGO_TARGET_DIR on E:, CARGO_BUILD_JOBS 2):
```
cargo clippy -p fh6-clusters --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.38s
cargo test -p fh6-clusters --lib valkyrie_lmp1
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 317 filtered out; finished in 0.00s
cargo test -p fh6-clusters --test dash_gates
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 97.82s
rustfmt --edition 2021 --check <the dash's files>
(no output)
```
The rule 16 gate on the merged head aa517f6 (origin/main merged in; on the PC, `cargo test` under `gpu-lock`):
```
cargo check --workspace --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3m 52s
cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 46.74s
cargo fmt --all -- --check
(exit 0)
cargo test --workspace
passed 1332, failed 0 (every "test result: ok"; includes dash_gates, review_panel_gate and golden_images)
cargo test -p fh6-clusters --test golden_images valkyrie_lmp1   (twice)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out
git status --short tests/golden/images
(clean)
```
Under PR #76 `golden_images` renders on the card without comparing; this dash's goldens come with main's lavapipe regeneration (TJX: "Merge PR #76 now").

## Before and after pair
Before: main's scaffold golden for 02 (`docs/handover-shots/cluster-valkyrie_lmp1-before_02_mid_cruise_scaffold.png`; the thread's first build of 28 Nov rendered in a cloud container whose output is gone). After: `cluster-valkyrie_lmp1-after_02_mid_cruise_cockpit.png`, `…after_03_redline_strobe_cockpit.png` and `…after_hood_02_mid_cruise.png`, with the face off `…housing_off_03_redline_strobe.png` and the chin's modes `…chin_logo_zone_modes.png`.

## Assets and masters
Runtime (git): `assets/clusters/valkyrie_lmp1/wheel_{cockpit,hood}_k{0,1,2}.png` with `ASSETS.md` (recipe, seed, licence and master names). Masters on Drive `FH6 WheelDash v2 - 4K Masters\valkyrie_lmp1\`: `comfyui\valkyrie_forged_carbon_restyled.png` and `forged_carbon_restyled_levels.png` (4096², SHA-256 checked on copy), `hero_valkyrie_cockpit\beauty_{0,1,2}.png`, `hero_valkyrie_hood\beauty_{0,1,2}.png`, the computed source `build1\forged_carbon_marble_computed.png`, the boards `board_v1` to `board_v3`, and the pre-build kit under `prebuild\`.

## Changes from the real display and from the brief
- The wheel's portrait screen becomes a landscape cluster (step 1's rule: the parts, not the shape).
- The brief's predictive lap-delta crown, sector strip and delta readout are dropped (not decoded, and not on the real screen) and replaced by the rev tunnel, the friction circle (2.5 g, rings at 1 and 2 g) and the power readout (boards v2 and v3).
- 15 LEDs become the real 1 + 8 + 1; the perimeter tach becomes the real round counter numbered to the limiter.
- The encoders carry the pedals and the power share instead of TC/ABS and boost/fuel arcs; they are gold, as on the real wheel.
- Board v3's tyre-temperature pips and lap delta are deferred until real-game check C confirms the fields.
- The real screen's ghosted neighbour gear ("R" under "N"), its C–H gauges and its segmented bars are not taken (RESEARCH.md, fifth pass).
- No glow or bloom on the screen; the pods keep a 6 px lens glow (race-dash rule; an OLED pixel does not bloom).
- The chin (the car's logo and the custom name) is a house rule (TJX, 2026-11-29), placed where the real wheel carries its wings badge.
- The counter follows R2 and the production car's road test (blue, numbered to the limiter, 240° open downward); R1's red C-arc open to the right and its outlined digits are the alternatives not taken. A user can pick a red `primary` in the OSD.
- On the limiter only the strip changes state: the arc holds at the limiter in `primary`, the tunnel steady `primary`, the red band full `warning` (the brief's "perimeter tach holds steady in `shift`" becomes `warning`, so `shift` stays the strip's alone, as the family spec has it).
- The face's forged carbon is darker and coarser than R1's fine silver marble: the static cap (0.2) bounds its brightness, and a finer, brighter marble is an asset follow-up.
- The hood view is the cockpit layout at 0.7 inside the hood envelope; the brief's "shoulders spread to the 1760 x 400 envelope" is not done (a hood layout of its own is a redesign, a follow-up).

## What sibling dashes must know
- `hero::texture::restyle_texture` turns a computed seamless surface into a photographic one without losing its layout: keep the denoise near 0.35, and show SDXL the source at the material's own tones (a full-range grey source came back as silver foil).
- The forged carbon builder takes `coat` and `sparkle`; a full mirror coat veils dark chips in an orthographic studio render.
- RevueltoCorsa must not look like this forged carbon (its brief asks for larger, flatter chips).

## Review findings (step 10 skills)
- `kit-and-prebuild-reuse-gate`: KPR1 yes (manifest read; the computed `forged_carbon_marble` is the restyle's source); KPR2 yes (kit shapes, text, `ImagePaint`, `Hysteresis`, `Smoothed`); KPR3 yes (`ShiftLights`, `HeroGear`, `TabularSpeed`, `AlarmColumn`, `VirtualLight`, `bezel`, `label::logo_zone`, `housing`); KPR4 yes (hero `Scene`, `Part`, `mat`, `texture`; no hand-rolled bpy); KPR5 yes (the restyle and the forged keys are justified above); KPR6 yes (`dashes_build_and_draw_without_assets`); KPR7 yes for the code; the pre-build's `encoder_ring_knurled_184` sprites are not used, because the knurl is rendered inside the face plate in the same light rig; KPR8 yes (1:1 crops of the restyled tile, centre and corner; seam score 1.10); KPR9 yes (the prompt names only the material; no glyphs in the 1:1 crops).
- `automotive-hardware-parity`: answered by V13 to V16 and the feature inventory; 4-digit power fits (right-aligned, clamped to 9,999); the logo zone shows the brand at 28 px height.
- `optical-oled-physics-audit`: `level_alpha` for the encoder labels and the chin with the face off; `housing::shown` read in `update`; the static cap is V11; parked GPU: the idle state 0.167 ms with the face, 0.081 ms without.
- `driver-glance-and-motion-audit`: V4 to V10 and V21 to V24; gear 10 is NOT ASSESSED (no review state in gear 10); a view switch rebuilds the cluster and the kit's image cache returns the loaded plates.
- `design:design-critique`: the hierarchy reads gear, speed, arc, power; the forged face and gold knurl lift it past flat widgets; the trace caption overflow (fixed); the labels are small at glance size (rank 5, by design).
- `design:accessibility-review`: contrast and flash as V6 and V22; reduced flash honoured in code; the throttle and brake traces differ by colour (and by position under braking): reported, not changed.
- `rust-review`: no must-fix or should-fix; consider moving the chin's logo and name logic, shared with BoschDdu, into a `common::label` helper (a shared-code request).

## Audit lines (the four audit skills, line by line, after the panel's fixes)
**automotive-hardware-parity**
- AHP1 no: RESEARCH.md had no five-golden notes before Penpot and the Drive `references\` folder was never made (the photos could not be fetched until pass 5). It cannot be fixed afterwards; the goldens comparison is in TV1 below. Reported.
- AHP2 no: the cold reviewer said "don't know", and the masses differ from R1 in both orders (the deliberate change of shape). Reported.
- AHP3 yes: a 240° sweep from 150° (`unwrap02.png` by the research seat), r 190, 1+8+1 lenses, gear x = dial x; R1's C-arc open to the right and R2's sweep are logged as departures.
- AHP4 no: the face's chip scale and darkness against R1, the knurl's aliasing and the spun caps' streak are open (asset follow-up); the smoked lenses are now right in code.
- AHP5 yes: tabular figures and the user's font; R1's outlined digits are logged as an alternative not taken.
- AHP6 NOT ASSESSED: not an AMG MBUX dash.
- AHP7 NOT ASSESSED: not a Retro dash.
- AHP8 yes: the strip fills outside-in from 0.75 of the shift point, `shift` at it, and only the strip strobes; TC and ABS are labelled derived.
- AHP9 yes: no lap or race panels and no `---`; power reads 0 at rest; the share starts past 1 kW.
- AHP10 yes: the scaffold's failure is gone; nothing it did better is lost.
- AHP11 NOT ASSESSED for the 1000+ HP readout and the square emblem (the review harness has one car); the envelope holds (`stretch` 0 px, unit test).
- AHP12 no: the knurl aliases at 3x and has a seam at 9 o'clock in key 1 (asset follow-up); the pods' painted glint is gone.

**optical-oled-physics-audit**
- OOP1 yes: `on_screen` over the opaque window, `level_alpha` over the face or clear pixels.
- OOP2 yes: `stretch` 0 px outside the envelope plus 40 in every state.
- OOP3 no: the knurl glitters and the spun caps' streak runs across the key (asset follow-up).
- OOP4 NOT ASSESSED: no optical glass.
- OOP5 yes after the panel's fixes: ticks at `TICK_ALPHA` 0.40 and no resting brake line (`static` on the re-render below).
- OOP6 NOT ASSESSED: the renders are opaque, so `glance --over` cannot put the face-off variant over a white bonnet (shared-tool request).
- OOP7 yes: the plates' edges show no fringe at 4x (technical artist).
- OOP8 yes: no bloom anywhere; the pods' 6 px lens glow stays inside the envelope.
- OOP9 see "Performance" (the parked bench).
- OOP10 yes: no fuel or lap indicator; the pedal channels draw nothing at rest.
- OOP11 yes: `level_alpha` for the encoders and the chin, `housing::shown` read in `update`.

**driver-glance-and-motion-audit**
- DGM1 yes: V4, V10.
- DGM2 no for the rank-4 and rank-5 print at the blur gate (bounded by the static cap); yes for gear, speed and the lit lights, and for every size (V8). Reported.
- DGM3 yes: V5.
- DGM4 yes: stages and gear on the data's frame; the arc unsmoothed; the strobe starts lit.
- DGM5 yes: the new gear reads on the first frame; the entry is the shared `HeroGear` slide (it overlaps the RPM label for two frames; reported).
- DGM6 yes: no digit flashes; power and speed held.
- DGM7 yes: reduced flash breathes the strip at 2 Hz; the limiter state is latched, so nothing else flips in the 3 to 6 Hz band.
- DGM8 yes for the lights, lamps and encoders (count, position, text); the trace's brake and steer differ by width and position, not by luminance. Reported.
- DGM9 yes: the idle is still; every change maps to data.
- DGM10 yes: the limiter and power figures checked against Wikipedia and evo by the research seat; the 2.5 g scale rests on the road tests of pass 3; the lamp thresholds are labelled this thread's own.
- DGM11 yes after the panel: the sibling check in RESEARCH's sixth pass, and `numerals_never_crowd_at_any_scale_top` for 4 to 20.
- DGM12 yes: a view switch rebuilds the cluster and the kit's image cache returns the loaded plates.
- DGM13 yes for no `*.actual.png`; the goldens follow TJX's ruling (below).
- DGM14 yes for the OSD close and the view switch (snap on a fresh build, a race edge or a `dt` gap) and for the lights over a new gear; gear 10 NOT ASSESSED (no review state in gear 10). Reported.
- DGM15 NOT ASSESSED for the pre-flight charts (not a fluid dash); progress posts went out with renders through the work.

## Review panel (30 Nov, on head 3618ff4)
Six seats at once (project agents `hmi-design-director` with the 3B hat, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`), then `review-panel-checker` once over every finding (all findings in `E:\fh6-scratch\valkyrie\panel\findings.md`; the seats' crops under `E:\fh6-scratch\valkyrie\panel\`). Four seats stopped on the plan's usage limit mid-review and were resumed with the same brief once it reset; none was rerun or re-briefed. Findings and yes/no only.

**Seat answers, short.**
- Design director: 26, 27, 31 yes; 22, 28, 29, 42, 43 no; V10, V15, V17, V18 no; V16, V19 NOT ASSESSED; AHP3, 8, 9, 10 yes; AHP1, 2, 4, 5, 12 no; OOP1, 2, 11 yes, OOP3 no; TV2, TV3 yes; TV1, TV4, TV5, TV6 no.
- HMI/UX: 23, 24 yes; 22, 43, 44 no; V4, V5, V7, V8, V9, V10 yes; V6, V11, V12 no; OOP5, OOP6, OOP10, DGM2, DGM8 no; DGM1, DGM3 yes; DGM14 NOT ASSESSED; TV2, 3, 4, 5 yes; TV1 yes in the cockpit and no in the hood; TV6 no.
- Research scout: 25, 42, 44 no; V13, V14, V15 no; V16 NOT ASSESSED; AHP9 yes; AHP1, 2, 3, 5, 8, 11 no; DGM10, DGM11 no; TV1, 2, 3, 5 yes; TV4, TV6 no.
- Technical artist: 27, 30, 33 yes; 32, 41, 43 no; V17, V18 no; KPR1, 4, 5, 6, 9 yes; KPR7, KPR8 no; AHP12, OOP3 no; OOP7, OOP11 yes; TV2, TV3 yes; TV1, TV6 no.
- Rust systems: 1 to 5, 7 to 12, 16 to 18, 21 yes; 6, 13, 14, 15, 20, 41, 43, 44 no; 19 NOT ASSESSED; KPR6 to 9, OOP10, OOP11, DGM4, DGM6, DGM10, DGM12 yes; KPR2, 3, 5, OOP9, DGM7, DGM11, DGM14 no; TV2, 3, 4 yes.
- QA: 5, 35, 36, 38 yes; 6, 13, 34, 37, 39 to 44 no; V21, V22, V23 yes; V24, V25 no; V26 NOT ASSESSED; DGM4 to 7, 9, 12 yes; DGM11, DGM14, OOP9 no; TV2 to TV4 yes.

**Findings, the checker's answer, and what was done** (fixed in the working tree after 3618ff4 and rendered again on the PC's card unless the line says otherwise):
- Encoder arcs as strong as the tach in the squint view (DD-22, DD-9, HMI-F5): confirmed in part. **Fixed:** the arcs carry 55% of their role's light (`ENCODER_LIGHT`). Power stays full ink (rank 4 by size, not by level).
- On the limiter the arc turns ink and out-glows the strip (HMI-22): confirmed in part. **Fixed:** the arc keeps `primary` and holds at the limiter; only the strip changes state.
- Tunnel and red band take `shift` on the limiter (DD-8): confirmed in part. **Fixed:** the tunnel holds steady `primary` and the band full `warning`; the family's `shift` is the strip's alone.
- Static parts over the cap: ticks and the trace (DD-28, DD-7, HMI-V11): confirmed. **Fixed:** `TICK_ALPHA` 0.40; the trace's red brake line no longer rests on the baseline (below).
- Red brake baseline at brake 0, static red (DD-6, HMI-V12, HMI-OOP10): confirmed. **Fixed:** a pedal channel at rest draws nothing.
- Trace boxed (DD-6): confirmed. **Fixed:** a baseline instead of a box.
- Trace brake and steer the same grey in luminance-only (HMI-V12): confirmed in part. **Not fixed:** they differ by width (3 px and 2 px) and position; the brake now draws only while braking.
- Blur-gate misses on numerals, unit, labels, trace and friction circle (HMI-V6): confirmed. **Partly fixed:** labels raised to the print level (0.48, about 4.8:1 at 1:1). **Not fixed:** at the blur gate the rank-4 and rank-5 print stays under 4.5:1, because the static cap (0.2) bounds it; the gear, speed and lit lights pass, which is what the gate is for. Reported.
- Face-off parts on clear pixels without a keyline (HMI-OOP6): confirmed in part. **Not fixed:** not measurable with opaque renders (`glance --over` refuses them; a shared-tool request); the face-off mode is the user's choice for a dark scene.
- Arc head at 30 Hz on the limiter (HMI-F4, QA-F12): confirmed. **Fixed:** the arc holds at the limiter.
- `on_limiter` without hysteresis (HMI-F6, RU-DGM7): confirmed. **Fixed:** latched, enter 98.5%, leave 96%.
- Gear entry overlaps "RPM x1000"; "no morph" wrong (DD-10, QA-V23): confirmed. **Not fixed:** the entry is the shared `HeroGear` (24 px slide, 1.12 scale); the handover now says so, and a per-dash entry size is a shared-code request.
- Snap never called (RU-DGM14): confirmed at 3618ff4. **Fixed:** a fresh build, a race edge or a gap in `dt` snaps the gear (`race_on` added to the matrix row). The power peak still resets on a view-switch rebuild: reported (a peak kept per car across rebuilds is a host request).
- Power share reads full (HMI-F7): confirmed in part. **Not fixed:** the share is of the highest power seen in this car, labelled derived; it is truthful after the first full-throttle pull. Reported.
- Gear 10 untested (HMI-DGM14, RU-14b): confirmed. **Not fixed:** no render path for gear 10 in the review harness; reported as unverified (a review state in gear 10 is a shared-tool request).
- TC/ABS lamps (HMI-F8): confirmed in part. **Not fixed** in behaviour; RESEARCH and the handover now call the thresholds this thread's own inference, labelled derived until real-game check C.
- `animating()` misses the light spring and power smoothing (RU-8): confirmed in part. **Fixed.**
- Reduced-flash wording (QA-DGM7): confirmed. **Fixed** in the handover: the strip breathes at 2 Hz.
- View-switch reason (QA-DGM12): confirmed. **Fixed** in the handover: the kit's image cache.
- Literal colours in `draw()` (DD-29, RU-20): confirmed. **Fixed** for the dial track (`ink` at the tunnel's unlit level) and the unlit lamps (no pill); the procedural fallback face keeps its hardware greys (it draws only without the plates).
- Alpha applied twice in `draw_plate` (RU-14): confirmed. **Fixed:** `Color::linear(k, k, k, t)`.
- Hood strokes under 1 px (RU-15, RU-7): confirmed. **Fixed:** `hairline()`.
- Font revert (RU-4): confirmed. **Fixed:** `own_faces` restored.
- Friction-circle axes (RU-5): confirmed. **Fixed:** the felt force of `common::gball` (braking up, a right turn left).
- Misplaced doc comment, `yoke_bounds`, swallowed load errors (RU-10, RU-11, RU-12): confirmed. **Fixed.**
- Numerals crowd at top 20 (RU-13, RS-DGM11, RS-8): confirmed at 3618ff4. **Fixed:** `numeral_step` with `numerals_never_crowd_at_any_scale_top`. Above 20,000 rpm the arc saturates: reported (FH6's highest limiter is under that).
- Friction circle and comet re-implement `GBall`; chin copied from BoschDdu (RU-KPR3): confirmed. **Not fixed:** `GBall` has a fixed scale and no rings; a configurable `GBall` and a `common::label` chin helper are shared-code requests.
- `restyle_texture` connects before the cache check (RU-15b): confirmed in part. **Not fixed:** a tool behaviour with a printed warning; reported.
- Stale material docs (RU-16): confirmed. **Not fixed:** shared-library docs; reported.
- Recipe geometry duplicates `mod.rs` (RU-17): confirmed. **Not fixed:** asset-forge cannot depend on fh6-clusters; both carry the same numbers and comments.
- Real arc red and C-shaped, outlined digits, stale open points (DD-1, RS-25, DD-AHP5): confirmed. **Fixed** in RESEARCH (sixth pass) and the departures: the dash follows R2 and PistonHeads for the counter; R1's red C-arc and outlined digits are the alternatives not taken.
- Production screen and dating (RS-1): confirmed in part. **Fixed** in RESEARCH (sixth pass).
- No five-golden notes or KPR inventory in RESEARCH (DD-AHP1, RU-41, QA-41): confirmed. **Not fixed afterwards:** step 1's order is history; the golden comparison sits in this handover (TV1 answers) and the reuse inventory under "Review findings". Reported as a line that cannot be fixed afterwards.
- AHP/OOP/DGM not answered line by line (RS-42, RS-44, QA-42 to 44): confirmed. **Fixed:** "Audit lines" below.
- No sweep line, no unwrap at the close (RS-AHP3): confirmed. **Fixed** in the audit lines (240° from 150°, unwrap by the research seat, `unwrap02.png`).
- "As BoschDdu derives them" (RS-AHP8, RS-2): confirmed. **Fixed** in RESEARCH, `mod.rs` and here.
- Missing source URLs, 8,600 inference, attributions (RS-DGM10, RS-3, RS-4, RS-5): confirmed. **Fixed** in RESEARCH (sixth pass); the third-pass articles stay cited by publication.
- No sibling check (RS-DGM11, RS-6): confirmed. **Fixed:** RESEARCH sixth pass.
- Masses differ from R1 (DD-V15, RS-V15): confirmed in part. **Fixed** in V15: now no (the deliberate change of shape), reported.
- 0-12, 1000+ HP and a square emblem never rendered; hood logo zone 19.6 px (RS-V14, RS-9, RS-AHP11, DD-14): confirmed. **Not fixed:** the review harness has one car (8,700 rpm, about 400 hp, Porsche); a per-dash review car is a shared-tool request. The 0-12 scale is unit-tested; the 4-digit power readout is laid out right-aligned with room (by geometry).
- Board SVGs exist (RS-V16, RS-10): confirmed. **Not fixed:** `visual-review` reads no SVG; V16 stays on `export_shape`'s view.
- Signature moments repeat siblings; same vocabulary as the replica (RS-TV4, RS-TV6): confirmed in part. **Not fixed:** the strip strobe is the family's; the tunnel is a ring of depth inside the counter. Reported as TV4/TV6 no.
- Face finish coarse and dark against R1 (DD-3, RS-7, TA-5): confirmed. **Not fixed:** an asset round (finer, brighter marble under a coat band) would need another cloud batch and re-render, which the plan's usage limit does not allow before this merge; logged as a departure and a follow-up.
- Unlit pods mid-grey (DD-4, TA-4, TA-9): confirmed. **Fixed** in code: a smoked filter over each unlit rendered cap takes it under the face's level.
- Lit pods pastel with a painted glint (DD-5): confirmed. **Fixed:** the LED colour fills the lens, no glint.
- Knurl aliasing and seam, spun-cap streak across the key and doubled under G, SDXL marks on the left shoulder, no filaments (DD-V17/V18, DD-AHP12, DD-OOP3, TA-KPR8, TA-OOP3, TA-2, TA-3, DD-2, TA-6): confirmed. **Not fixed:** asset rounds (supersampled plates, an integer knurl count, the spun tangent, more swing keys, a re-seeded tile), same reason as the face finish; reported as V17, V18, AHP12 and OOP3 no and as a follow-up.
- ASSETS.md seeds and master paths (TA-32): confirmed. **Fixed** in the recipe and `ASSETS.md`.
- Unused pre-build sprites (TA-KPR7): confirmed. **Not fixed:** they are the pre-build thread's kit; RESEARCH now says the knurl is rendered in the plate.
- Hood a 0.7 copy (DD-13, HMI-F1): confirmed. **Not fixed:** a hood layout of its own is a redesign; logged as a departure.
- Custom name never in the hood (HMI-F2): confirmed. **Fixed:** the hood chin draws the logo zone with its name fallback.
- Brand wordmark small and faint (HMI-F3): confirmed. **Partly fixed:** the chin prints at the label level (0.48); the zone's size is unchanged (28 px tall; a width-limited wordmark comes out about 12 px). Reported.
- Unlit TC/ABS pills (DD-12): confirmed. **Fixed:** the dim legend alone.
- Base-hue badges red (DD-11): confirmed. **Not fixed:** the badge measures the hardware plate too; a hardware zone for the badge is a shared-tool request.
- Missing sections, the panel "yes" before it ran, V11's trim (DD-15, QA-6, 13, 37, 40, RU-18): confirmed. **Fixed:** "Performance", "Verification output" and this section; V11 rewritten.
- Form-feed in the work log (QA-F4): confirmed. **Fixed.**
- V24, V26, V12 citations; missing evidence files (QA-39, QA-F5, HMI-F10): confirmed. **Fixed** in the lines (V24 now cites the one flagged spike; V26 cites TJX's ruling).
- Spend (QA-34): confirmed. **Fixed:** $0.579.
- Motion spikes (QA-V24), before/after pair (QA-V25), parked figure (QA-OOP9), SHAs (QA-F2), matrix change (QA-F13): confirmed. **Fixed** in the handover (the parked bench ran; SHAs named; the matrix line named). The before stays main's scaffold golden (no full-frame scaffold render was kept): reported.
- Stale shared matrix paragraph (QA-F14): confirmed. **Reported** to the coordinator, not edited.
- Patched preview-export (QA-F15): not settled. The re-render rebuilt preview-export from the committed source first.
- CHK-1, brighter dots at the steer line's chunk joints: **fixed** (opaque dim ink).

## Work log
- Step 1 research: `RESEARCH.md` (bdf9817), passes 2 to 4 (28 Nov), pass 5 on 29 Nov with the two reference photos seen at last (the real car's press interior and the licensed replica's dashboard).
- Step 2 board: v1 and v2 in Penpot (page `07 · ValkyrieLmp1`), v3 (friction circle at 2.5 g, the build scope, gold encoders, the no-glow and static-print notes, the cold-review fixes), v3.1 (the chin with the car's logo and the custom name). IDs in `README.md`.
- Step 3 ComfyUI: the computed chip layout restyled by SDXL img2img with ControlNet canny (`hero::texture::restyle_texture`), seam pass, 4x-UltraSharp to 4096²; levels stretched before Blender.
- Step 4 Blender: the wheel face (forged-carbon yoke, cover glass, anodised partition, 10 smoked LED caps, two gold-knurled encoders), Cycles 256 samples on the cloud pod, three key azimuths per view.
- Steps 5 to 9: the direction check (above), then the closing renders on the PC's RTX 3070 Ti (`preview-export`, face on and face off), the measurements, the cold reviewer, and this handover.
- Resumed on 29 Nov from a detached worktree: the 28 Nov cloud plates had never been committed; they were carried onto the branch, found flat grey (F1 failed) and rebuilt.
- Paused 29 Nov 21:16 UTC for usage staggering; resumed 30 Nov 01:00 UTC: the panel was finished and checked, its findings fixed or reported, the dash re-rendered and benched on the PC, then merged.

- 30 Nov: the matrix row gains `race_on` (the snap on a race edge) in `docs/TELEMETRY_USAGE_MATRIX.md`.
## Shared places touched (allowed small changes)
- `tools/asset-forge/src/hero/mat.rs`: `mat::forged(texture, tile_px)`, and in `hero/bpy.rs` the carbon builder takes a `texture` for forged (chopped-fibre) carbon under a clear coat; without the file it keeps the procedural twill. On 29 Nov the forged builder also takes optional `coat` (clear-coat weight) and `sparkle` (the brightest chip's metallic) keys; their defaults keep the old look for any other caller.
- `tools/asset-forge/src/hero/texture.rs`: `restyle_texture(paths, src, recipe, denoise, size, dir)`, the ComfyUI img2img restyle of a seamless source tile under ControlNet canny, with the seam pass and the 4x upscale, cached by graph fingerprint. Any dash with a computed surface that needs a photographic finish can use it (KPR5: SDXL alone failed this material twice in the pre-build, coal chunks then liquid folds; the canny guide keeps the computed layout).
- `tools/preview-export/src/cluster.rs`: not changed in git. The housing-off review renders came from a local, uncommitted build with `housing::set(&mut cfg, theme, false)`; a `--housing off` flag is a request below.

## Requests for shared code (not done here)
- Lap, distance-travelled, tyre-temperature and slip-ratio fields confirmed on a real capture (real-game check C): then board v3's tyre-temperature pips and lap delta come back, and the TC and ABS lamps stop being derived.
- `preview-export --housing on|off`, so a dash with an optional housing renders both review sets without a local patch.

- A `common::label` chin helper (the car's logo zone plus the custom-name zone, LogoZone-aware), shared by ValkyrieLmp1 and BoschDdu.
- A configurable `common::gball::GBall` (full scale and reference rings), so this dash's friction circle can use it.
- A per-dash entry size for `common::hero_gear::HeroGear` (the 24 px slide and 1.12 scale overlap this dash's RPM label for two frames).
- `preview-export`: a per-dash review car (to render the 0-12 counter, a 1000+ HP readout and a square emblem), a review state in gear 10, renders that keep their alpha (for `glance --over`), and a hardware zone the base-hue badge leaves out.
- `visual-review`: SVG input, for the Penpot board exports on Drive.
- The host: keep a car's power peak across a view-switch rebuild.
- `docs/TELEMETRY_USAGE_MATRIX.md` line 116 ("Six dashes have their own code today") is stale: for the coordinator.
- `hero::texture::restyle_texture` checks the cache only after connecting to ComfyUI; `mat::forged` and `bpy::mat_forged` docs still say "mirror clear coat".

## Car-aware revs adoption (2026-12-15)

Branch `claude/revs-adopt-11` (the coordinator, relaying TJX's order: the shipped dashes adopt car-aware revs, merged at 8cf4f0a3). The dash's marks now follow `Signals::shift_rpm`, `limiter_rpm`, `on_limiter`, `top_gear` and `no_shift_cue` (the rev-limiter spec, `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`); the form is unchanged (the golden rule: no device the reference lacks).

- The shift pods use `ShiftLights::update_split` with the tokens' 120 rpm hysteresis: the steady shift lamp (`Palette::shift_lamp`) from `sig.shift_rpm`, the strobe only on `sig.on_limiter` (its own 0.985/0.975 latch is gone), nothing of the shift under `no_shift_cue`. The tunnel and the arc's hold key on `limiter_rpm`; the hero gear pulses on the limiter itself.
- Form unchanged. Goldens rewritten on lavapipe: `ValkyrieLmp1_03_redline_strobe`, `ValkyrieLmp1_hood_03_redline_strobe` (the pods' colour on the limiter is now the S5 shift lamp). Crop pairs: `D:\FH6\dashes\valkyrie_lmp1\review\revs-adopt\`.
- Shared code in the same pass (commit 374b7f35 and the fmt pass after it): a learned or limiter-only shift point is capped at `0.985 x limiter - 120 rpm` (`fh6_kit::auto_shift_cap`), so a steady shift state always comes before the limiter state; a profile or OSD Manual shift point keeps the driver's number (0.985 clamp only), and the 0.97 fallback is unchanged. `ShiftLights::update_split` shows no stage and no shift lamp under `Signals::no_shift_cue` (RL17) but still strobes on the limiter; `LimiterCue` is not gated by it (the limiter still shows).
- Owed, not done in this pass: the Penpot before/after board (step 2 of the Project Lead's order) and Lead · Design's R0 on the adopted dash; the six-lead review panel did not run on this change. PorscheAnalog's adoption belongs to its rework branch `claude/rework-porsche_analog`.
- The telemetry matrix row is unchanged: the gate probes packet inputs, and the dash reads the same ones (`limiter_rpm`, `shift_rpm` and `on_limiter` come from `max_rpm`, `rpm`, the car's profile and what was learned); `dash_gates` is green.

## Limiter style (2026-12-22)

Branch `claude/limiter-style` (the coordinator's order; Lead · Design's C1). The shift pods take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at the full shift-lamp level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished:** it can only be reached by editing `config.json` (the OSD offers Strobe and Breath), and in Steady the pods look the same at the shift point and on the limiter (only the tunnel and the dial bands change a little). The Project Lead split the work on 2026-12-22 (07:14 UTC): this part is the setting only; the limiter's new look comes in part 2, with its board, Lead · Design's R0 and this dash's change panel. This part goes without an R0 only if every held limiter frame in Strobe and Breath equals `main`'s.

## Limiter look (2026-12-22)

Branch `claude/limiter-look-strip` (PR 231), by the coordinator. Until now the shift and the limiter looked the same, and Lead · Design's R0 of the car-aware revs asked for a picture of its own for each. What changed in the code is the last entry of `HISTORY.md`.

- **Shift:** all ten pods in the shift lamp, steady, as before. **Limiter:** eight turn red and hold, and in the two over the gear a white core flashes, as the driver chose: strobe, breath or steady. The gear stands still.
- **What flashes:** the two white cores, 38 x 30 px each, light included. Lit against dark they read 10.0:1 at the glance gate, and 3.2:1 against the red beside them. The red is 0.70 of the alarm red and reads 3.1:1 on its ground at the glance (2.7:1 in the glance tool, whose zone also holds the lit frame round the lamps).
- **Flash audit, 192 frames at 60 Hz:** 1,664 px flash on the held limiter, against 31,211 before. In bounces of 3, 5 and 8% it is 3,675, 4,333 and 5,875 px, against 33,222, 33,880 and 35,422; the no that stays there comes from the dial's hand and the rolling digits, as before. In Breath and Steady only the head of the throttle trace moves on the held limiter (344 px).
- **Light of the whole frame:** rest 44.7k, build-up 52.3k, shift 58.9k, limiter 48.4k lit and 47.6k dark. The shift is the brightest.
- **Glance gate:** gear 16.3:1 at the shift and 15.4:1 on the limiter, speed 17.4:1.
- **GPU at 3840x2160**, release build, whole card, highest of three runs (on `ad94828e`; the fixes after it change only colours here): idle 0.181, cruise 0.278, redline 0.287, drift 0.284, held shift 0.288, held limiter 0.287 ms; hood at most 0.228; 60-frame sequence p50 0.284, p99 0.288 ms. Limit 0.5 ms.
- **R0:** the drawing passed on 2026-12-22 at 14:24 UTC, with five terms for the code, all met here. They are in `D:\FH6\orchestrators\reviewers\limiter-style\board\strip_review_lead-design\FINDINGS.md`.
- **Frames:** the final code in `D:\FH6\archive\limiter-look\_strips_b\ValkyrieLmp1\` (stills, `revs_motion`), audits beside it in `_audit\`; the reviewed ones, with `_breath`, `_steady` and `_frames.png` as one sheet, in `D:\FH6\archive\limiter-look\ValkyrieLmp1\`.
- **Goldens:** drawn again on lavapipe from `2649660e`, with Lead · Design's yes (22 December 2026, 22:55 UTC): `ValkyrieLmp1_03_redline_strobe` and `ValkyrieLmp1_hood_03_redline_strobe`, the other pictures unchanged.

## Change panel: limiter look

Change panel for PR 231 (limiter look) on ad94828e, 2026-12-22: three seats once for all five strips (hmi-design-director, hmi-ux-lead, rust-systems-lead), no separate checker (the Project Lead's rule for a change); orch-motorsport opened the evidence of each finding. A blind reader named 25 mixed pictures: on this dash the build-up and the dark half of the limiter were read as the shift (row 9). Answers and findings: `D:\FH6\orchestrators\reviewers\limiter-style\panel\strips\ANSWER.md`.

- **Fixed before the merge:** the ten lamps keep the family's blue and violet on a car of any brand (rows 1 and 8), because on a red brand the last lights before the shift were the limiter's picture; the red is 0.70 of the alarm red instead of 0.45 (row 7); in the top gear no stage lamp comes on for two frames after the limiter (row 2); the tests ask every lamp in every phase and over all brand palettes (row 5); `RESEARCH.md` tells the new look (row 6). Commit 1e5158a1.
- **Lead · Design on the three questions** (22:55 UTC): yes to a share of the red for each dash; yes to the Valkyrie's lamps in the family's colours on every car; the Valkyrie's weaker build-up and the steady sign at the gear come first on its next board.
- **Reported, for the next board:** rows 9, 10 and 15 to 17, now in `TASK.md`.
