# ZNismoSport: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `ZNismoSport`, `z_nismo_sport` |
| Build # and catalog row | build #57, catalog row 68 |
| Category and shelf | Retro, shelf 8 of 8 (`catalog.rs`) |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired`: keep the named parts of the 2024 Nissan Z NISMO (RZ34) display, its 12.3-inch TFT meter in Sport mode and the three dash-top pod gauges, measured from the real car, and list each departure with its reason |
| Views | cockpit only |
| Pattern-setter | no (the family's is `Gt7HoodPro`; the Retro category's lead is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3B** by the phase 7 mapping of the Modern Digital family. Root AGENTS.md gives 3B `Gt7HoodPro` and `PorscheAnalog` (dial ticks, an illuminated needle hub); this dash needs both halves: the screen as a 2020s TFT and the pods as physical gauges. 3B owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`PorscheAnalog` for physical gauges, `RetroCyber` for period display hardware) and the Nissan references before Penpot, and run the reuse gate.
- DESIGN_BAR §3, the Retro rule: the pods are built as real hardware of their period through `docs/specs/optics.md`, Blender and ComfyUI, never flat UI; OSD keys in `config.extra` for the needle colour, the backlight or display colour and the dial face colour, starting from the real car's colours, listed in `spec.md`, `mod.rs` and `HANDOVER.md`; gear, speed and shift lights readable in every choice.
- DESIGN_BAR §4: the shift strip fills in hardware order on the exact threshold frame; the tach outline, pod cowls and bezels stay at or under 0.20 relative luminance when static.
- DESIGN_BAR §5: `1000+ HP` on the power pod's face and a square emblem (`AHP11`); a 3× macro of the pod hub caps and lenses (`AHP12`); gear `10` fits (`DGM14`); goldens on lavapipe in WSL only.
- Family spec: frameless screen part; the scale belongs to the car; red not for structure (the NISMO red outline counts against the red budget, as the brief says).
- Target rule (`inspired`): keep the named parts (RESEARCH.md §1: the Sport-mode tach with the redline at 12 o'clock, the shift-light row, the red outline, the three cowled pods with black faces, white print and orange-red needles) and list each departure (power and G pods for turbo speed and volt, the dropped Normal and Enhanced modes and side gauges).
- Category line ("A render must show"): one named instrument or display technology of its era, drawn as that technology really looks; realistic old-school meters, never stylised UI.
- Retro wish (CATALOG "Retro"): real faces, printed scales and typefaces, real needles with hubs and shadows, glass in front with its reflections; the concept stays a twist, but each era is drawn as its real technology.
- Maths: no row in "Real geometry and maths"; RESEARCH.md §4 gives the tach angle, boost units, turbo face and torque fallback as test values.
- Brief Risk line: the pods stay at rank 4 luminance with no glow and never crowd the shift strip; the pod needle lag is the kit's `needle` spring, nothing slower; nothing red flashes.
- Pre-research corrections that win over the brief: the redline (the start of the red zone) sits at 12 o'clock, not its end; idle sits lower right, not lower left; the pods are the RZ34's modern period-style gauges, not 1969 hardware; the dash top and pods are fine-grain matte, not crackle paint; the 2024 NISMO is 9-speed automatic only.

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit).

On this dash's idea, recorded in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) (the brief):
- 2026-11-28, on Skyline and Nismo twists: "some retro and some modern".

On the Retro category, recorded in CATALOG.md ("Retro wish"):
- 2026-11-28 10:53, on the `SkylineR34Mfd` research: "Yes these old school ones that look realistic is what I'm looking for", "Retro".
- 2026-11-28 10:55: "Yes and you can change for example needle color etc".
- 2026-12-01, on the merged `PorscheAnalog`, the Retro category's lead dash: "amater hour" (`D:\FH6\audit\2026-12-01\findings.md`; rework first).

On the Modern Digital family, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- 2026-11-28, on the rebuilt `Gt7HoodPro` plate: "i like what you made"; on the lit LED run: "nrautiful"; where lit LEDs meet unlit lenses: "amazing".

On every dash, recorded in tjx-verdicts.md and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- `PorscheAnalog` as the audit found it: dials stacked like coasters, dark glossy plastic bezels with one thin highlight, flat grey faces with no print or crystal (`D:\FH6\audit\2026-12-01\findings.md`). The pods must read as cowled hardware with printed faces and glass.
- Flat or stylised UI posing as retro (Retro rule).
- Chrome rims, lamp tints, italic type or LCD segments: those belong to the siblings (RESEARCH.md, "How it differs").
- Crackle-paint pods or dash top (pre-research: wrong for this car).
- A grey TFT slab: the real TFT's backlight glow must not become an opaque panel on the OLED (RESEARCH.md §1.4).
- A logo collage: no Nissan or NISMO mark is drawn; the logo zone follows the driven car's logo or the custom name.
- A sibling: `HakosukaS20` (six chrome-rimmed cowls, green-lit faces, no screen), `GtrNismoMfd` (the R35's mesh-gear ring, blue LCDs), `SkylineR34Mfd` (white italic numerals, silver panel, navy MFD). Tell: two eras at once, a screen tach with the redline at noon under a shift row, three visor-topped pods above it.
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: redline at noon. The screen needle climbs clockwise through the bottom and left to 12 o'clock; at the shift rpm the strip is full red and the outline holds a steady `shift`; only the strip strobes on the limiter; the pod needles answer on the `needle` spring with a small overshoot while the screen is instant.
- Retro OSD keys exist for pod needle colour, pod face and pod print lighting (RESEARCH.md §1.5 proposes `ZNismoPodNeedle`, `ZNismoPodFace`, `ZNismoPodLamp`, plus bezel, outline, emblem and shift-ramp keys; name them after the dash as CLUSTER_PROMPT "Lessons" asks), each a believable object.
- Unit tests assert, without a GPU: θ(redline) = 0° at 12 o'clock and the rotation from `shift_rpm`; 14.7 psi = 101.4 kPa = 1.01 on the ×100 kPa face, face ends −14.5 and +21.8 psi; the turbo face full scale 250,000 rpm (if kept); torque 467 N·m at 313 kW and 6,400 rpm, and 0 for P = 0 or rpm < idle ÷ 2.
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied by the code re-cut |
| Sources list | Google Drive `z_nismo_sport\references\SOURCES.md` | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | `D:\FH6\dashes\z_nismo_sport\research\` | none yet (only copies of `README.md`, `RESEARCH.md`, `spec.md`) |
| Pre-build kit | `assets/clusters/z_nismo_sport/prebuild/` (`manifest.json`, `sheet.png`, sprites `hooded_pod_170_{0,1,2}.png` and `pod_crystal_170_{0,1,2}.png`); `crackle_black_paint` and `dash_top_leatherette` are 4096² masters | on `main` |
| Penpot page | `07 · ZNismoSport` | none yet |
| Board exports | `D:\FH6\dashes\z_nismo_sport\boards\` | empty |
| 4K masters | `D:\FH6\dashes\z_nismo_sport\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/z_nismo_sport/` | only `prebuild/` |
| Recipe | [z_nismo_sport.rs](../../../../../tools/asset-forge/src/recipes/z_nismo_sport.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | nine rows, all for `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/ZNismoSport_0{1..4}_*.png` | 4 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\z_nismo_sport\renders\goldens-main\` | the same 4 scaffold goldens |
| Review renders | `mockups/ZNismoSport/`, then `D:\FH6\dashes\z_nismo_sport\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Retro follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
