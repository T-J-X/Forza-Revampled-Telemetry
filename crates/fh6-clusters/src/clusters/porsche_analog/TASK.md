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

Design sign-off issue: not opened yet (2026-12-01)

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
