# PorscheAnalog: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- ✅ on `main` since 2026-11-27, and rejected by TJX on 2026-12-01: "yes because i looked back at the porshe cluster and thats amater hour". A merged dash is not an accepted one.
- A rework is planned: the "Design sign-off board" thread re-reviews every built dash cold, and the rework runs on a `claude/rework-*` branch. The audit says "Rework first".
- Exists: [RESEARCH.md](RESEARCH.md) with reference photos on the FH6 drive, the Penpot page (4 states, redrawn after builds 5 and 6 on 2026-11-27), the recipe and 31 runtime sprites, the module, 4 goldens, [HANDOVER.md](HANDOVER.md).
- Missing: a six-lead review panel, the Retro rule's colour keys, board exports and masters on the FH6 drive.
- No rework branch or pull request exists yet.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at a 4K mid-cruise crop): items 1 to 6 below. GPU p50 0.396 ms, p99 0.399 ms, within the limit.

Design sign-off issue: [#96](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/96), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF PorscheAnalog: no`, 35 confirmed findings on the build of `main` 5fbe5a14.

## What is left, in order

### 1. Set the five dials into one binnacle
The audit: the dials overlap like stacked coasters, where the real 992 sets its dials into one binnacle. Measure the real arrangement from the reference photos (R1, R3 and the 992.2 Classic view) and rebuild the layout on the board first.
- Done when: a reference-vs-render sheet in both orders (`AHP`) shows the same binnacle arrangement, and a cold reader names the 992 cluster.
- Done: no

### 2. Machined bezels with real depth
The audit: dark glossy plastic bezels with one thin highlight, no depth between bezel, chapter ring and dial face. Rebuild them in Blender through the hero library with machined metal and stacked layers, keeping static parts at or under 0.20.
- Done when: at 100% in the cockpit composite the bezels read as machined metal with depth, and `visual-review static` passes.
- Done: no

### 3. Dial faces that read as printed stock under a crystal
The audit: flat dark grey discs, no texture, no printed-ink look, no crystal reflection. Give the faces their finish (the brief's sunburst at a low level) and the crystal a visible reflection by optics.md.
- Done when: at 100% the faces read as printed dials behind glass, and the 3× macro crop (`AHP12`) shows the ink, the face and the crystal as separate layers.
- Done: no

### 4. Move the gear off the scale
The audit: the gear lens is a black ball pasted over the tach's 3 o'clock side and covers the scale. The closing review also found the gear reads third (V4). Place the gear where it leads without covering numerals or ticks.
- Done when: no numeral or tick is covered in any state or on any of the 72 scales the tests cover, and a cold reader notices the gear first.
- Done: no

### 5. Show the speed once
The audit: the speed dial shows the speed twice (needle and a large figure that fills the face). Decide on the board which reading leads, following the real 992 tube.
- Done when: the speed tube shows one primary reading, and the glance gate holds the speed at 4.5:1 or more.
- Done: no

### 6. A G tube that reads as an instrument
The audit: concentric rings with a dot; BRK and THR are thin arcs that are hard to see. Rebuild it after the 992's Car & Info G-Force view.
- Done when: the pedal arcs pass 3:1 at the glance gate and a cold reader names the tube's purpose.
- Done: no

### 7. Add the Retro rule's OSD colour keys
DESIGN_BAR §3: needle colour, backlight colour and dial face colour, each physically believable, starting from the real car's colours. Today the needle follows the palette's primary and only `PorscheAnalogNumerals` (White or Heritage) exists. List every key in `spec.md`, `mod.rs` and HANDOVER.md, and show them in the OSD.
- Done when: the three keys exist, are in the OSD, are documented in the three files, and the gear, speed and shift ring stay readable in every choice.
- Done: no

### 8. Fix the open review lines
V6 (static unit labels under 4.5:1 in the blur gate, a rule question), V8 (the "+" cue at cap 24), V15 (the Track face against the 992.1 photo, deliberate), the needle edge pops in the sprite cross-fade (request 12), the limiter hold assuming a bounce within 200 rpm (needs a real-game capture), and `GEAR_SETTLE_STEPS` in place of `HeroGear::snap` (request 7).
- Done when: each is fixed or answered with evidence in HANDOVER.md.
- Done: no

### 9. Follow the order of work for the rework
Board first: redraw the Penpot page `07 · PorscheAnalog` for items 1 to 7 before any code, then ComfyUI, then Blender (closing line 30 was a no for the first build).
- Done when: the board's timestamps precede the asset builds and the first code commit of the rework.
- Done: no

### 10. Run the six-lead review panel
Run it once on the reworked build, write `## Review panel` in HANDOVER.md, and remove `porsche_analog` from `BEFORE_THE_PANEL` in `crates/fh6-clusters/tests/review_panel_gate.rs`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with `porsche_analog` off the list.
- Done: no

### 11. Boards and masters on the FH6 drive
Export the boards to `D:\FH6\dashes\porsche_analog\boards\` and copy the masters (the dial grain, the Blender job folders) to `masters\`.
- Done when: both folders hold the files, hash-checked against their sources.
- Done: no

### 12. Merge the rework and record the sign-off
Merge by AGENTS.md rule 16 after the closing review, and record the design sign-off board's answer and any words of TJX in HISTORY.md.
- Done when: the rework is on `main` and HISTORY.md holds the sign-off.
- Done: no

### 13. Fix the design sign-off board's findings (issue #96)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 35 findings. Each is a checklist item on [issue #96](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/96), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (HMI/UX lead, cold reviewer; C6) Unit labels, speed-scale numerals and the small readouts are under the 4.5:1 minimum at the blur gate.
- F2 (HMI/UX lead, cold reviewer; C7) The "+" upshift cue is about 17 px tall at 1:1 (`plus_cap` 24, `mod.rs:226`; `seat_checker\plus_03_3x.png`).
- F3 (HMI/UX lead, cold reviewer; C8, in part) The outer tubes' end values are cap 13 (`tubes.rs:71`), under 17.7 px.
- F4 (HMI/UX lead; C9, in part) The 1.5 g ring passes at the baseline of the G value, and its tick ends just below the "4".
- F5 (design director; C23, in part) At a squint the tach's numeral ring stays bright: the static ring does not fade first (`seat_checker\squint_02_tach_3x.png`).
- F6 (design director, cold reviewer; C20) At idle (900 rpm) the needle runs straight down through the logo zone and the "1/min × 1000" legend (`seat_checker\tach_01_idle.png`).
- F7 (cold reviewer; C40) The power tube shows 391 HP on a 0 to 300 scale.
- F8 (checker; C41) The power pointer and its digits disagree.
- F9 (cold reviewer; C39) In f12 the G value ("0.37 G") and the BRK/THR labels are dimmer than in f24 (`seat_checker\gtube_04_24_12.png`).
- F10 (cold reviewer; C35, in part) The speed tube has no long needle. A short pointer of about 30 px (`mod.rs:246`) sits on the scale ring beside the large digits. This is the sourced design (RESEARCH row 3).
- F11 (cold reviewer; C36, in part) The shift ring's first lenses sit about 65° from 12 o'clock, low on the rim.
- F12 (design director, research scout; C10) The shift stages go green, amber, red, then all white with "+" (`seat_scout\shift_stages_f19-44.png`, f21 to f27).
- F13 (design director, research scout; C17) The Retro rule's OSD keys for needle colour, backlight colour and dial-face colour are missing (`docs/DESIGN_BAR.md:38-42`).
- F14 (design director, tech artist; C29) Beside the goldens at 1:1 the dash does not hold on its family's axis (TV1, TV2).
- F15 (design director, HMI/UX lead, research scout, tech artist; C30) It reads as today's 992.2 Classic view, not beyond it.
- F16 (design director, tech artist, cold reviewer; C1) The dial faces are not black. The scale rings are lifted grey grain: probe of state 02 at 1436,1712, median #2E2E2E. The tach's "spun inner zone" is an even flat grey with no spun band: 1860,1700 60x40, p5 = median = p95, #131314, the same in state 01. The…
- F17 (tech artist; C2, in part) The tach's inner zone renders at #131314, but all three tach sprites hold #0B0B0D at the same place.
- F18 (design director, tech artist; C3) The needle reads as a flat orange blade at 1:1: an even fill with no facet contrast.
- F19 (tech artist, cold reviewer; C4) Unlit shift lenses read as outline slots. Lit lenses are flat pills, and in the strobe their glows merge into a grey haze band across the bezel (`seat_artist\x3_lenses_01.png`, `seat_artist\x3_lenses_03.png`). `mod.rs:1158-1160` draws a glow, then a flat fill.
- F20 (design director, research scout, cold reviewer; C5, in part) The G tube's plot is 1 to 2 px grey vector rings and crosshairs inside a rendered bezel (`seat_checker\gtube_04_24_12.png`).
- F21 (design director; C22, in part) An orange glow is drawn round the hub cap in every state: idle, cruise and limiter (`mod.rs:1201-1206`).
- F22 (cold reviewer; C32, in part) At glance size every rim shows its highlight spots in the same places.
- F23 (cold reviewer; C33, in part) The gear lens's upper-left crescent meets the top-left of the digit (`seat_checker\plus_03_3x.png`; `seat_director\seq_upshift.png`, f42 to f44).
- F24 (design director; C19) The shift ring blinks on, off, on across the upshift: f41 all lit, f42 all dark, f43 eight lit (`seat_director\seq_upshift.png`).
- F25 (design director; C21, in part) The hub ring never turns warning red from shift stage 3, as the family spec asks (`docs/design/families/classic-analog.md:26`).
- F26 (cold reviewer; C37, in part) In the limiter strobe's dark phase (f38) the three crest lenses are dark.
- F27 (research scout; C11) `RESEARCH.md` contradicts itself on the shift colour order.
- F28 (research scout; C13, in part) `RESEARCH.md:86` notes an owner's remark that the cover is clear plastic, but does not log the sapphire crystal as a deliberate change.
- F29 (design director, research scout; C14) `RESEARCH.md` has no five-golden inspection record and cites no reference folder.
- F30 (research scout; C15) `RESEARCH.md` has no sibling-uniqueness section.
- F31 (research scout; C16) `RESEARCH.md:76` (change H) states two behaviours with no source and no inference label: the needle's peak hold "as a damped needle does", and the 5 Hz refresh "like a car display".
- F32 (design director, research scout; C18) `spec.md:9-11` still describes the old brief: jewel visor, gear in a hollow hub, cap-200 gear, lap chrono sub-hands.
- F33 (tech artist; C24) The ledger's master names are ambiguous and do not match the handover.
- F34 (tech artist; C25) The Blender masters are 2x the display footprint, not 4K images: `MASTER_SCALE` 2.0 (`tools/asset-forge/src/recipes/porsche_analog.rs:51`).
- F35 (tech artist; C27) There is no `assets/clusters/porsche_analog/prebuild/` folder.

- Done when: every item is ticked on issue #96, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF PorscheAnalog: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
