# LiquidGlass: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then the module's [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md).

## Catalog row

| Field | Value |
|---|---|
| Dash and snake name | `LiquidGlass` · `liquid_glass` (`ClusterTheme::LiquidGlass`, the default cockpit theme) |
| Build # and catalog row | build #1 · catalog row 1 |
| Category and shelf | Liquid Glass · shelf 1 (the category's lead dash) |
| Family | Liquid Glass, spec [docs/design/families/liquid-glass.md](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`: no real car. It names one benchmark in [RESEARCH.md](RESEARCH.md) §3.1: the CarPlay Ultra instrument cluster for what a cluster shows, and Apple's Liquid Glass material (iOS 26) for how the pieces look and move |
| Views | cockpit and hood |
| Pattern-setter | yes (★): the reference dash for code layout, order of work and handover format that [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Read first" points every thread to |
| Status on `main`, 2026-12-01 | ✅ merged |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3A** (Optical Glassmorphism and Apple CarPlay Ultra). Root AGENTS.md gives 3A an authentic iOS 26 / CarPlay Ultra / visionOS Liquid Glass cluster: separate drops of clear synthetic sapphire (n_d 1.768, no frost) over OLED black, the light under the glass, thin rims from one studio, liquid behaviour by smooth union, and never a frosted or tinted panel, a painted rim, a sheen or fresnel band, or a texture inside the glass.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: this dash is one of the five golden benchmarks every other thread inspects (`tests/golden/images/LiquidGlass_*.png`). A change to it moves the bar for all of them.
- DESIGN_BAR §4: the shift strip strobes from the shift point on its own clock, digits hold by `fh6_kit::Hysteresis` on the limiter, and static parts stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: lavapipe goldens only (written and checked in WSL, [docs/goldens.md](../../../../../docs/goldens.md)); measure the parked/dimmed GPU cost; cockpit ↔ hood switches must not re-upload its two 4096² textures.
- Family spec: one piece per instrument on true black, numerals where the lens tilts under 22°, the 44° dark cone in the studio, one glass layer, static parts dimmed by light (`Color::intensity`), not alpha.
- Target `concept`: the research names one benchmark and marks each of its features matched or changed (RESEARCH.md §3.1).
- Category line, "A render must show": clear glass that reads by how it bends and catches light. No frost, no flat tint, no painted rim.
- Real geometry and maths row: everything in [docs/specs/optics.md](../../../../../docs/specs/optics.md) (Fresnel, Snell per colour channel, Beer–Lambert, GGX, the smooth-union outline); its unit tests are the tests of optics.md section 13.
- The glass rule (CATALOG.md "Glass, and the two glass categories"): clear optical glass through `fh6_kit::OpticalGlass` only.
- Asset rule for the family: ComfyUI and Blender make environment, caustic and normal maps only; nothing textured inside the glass.
- Brief: it has no Risk line. Its "Performance and lessons" line sets the budget held so far: 0.32 to 0.46 ms GPU per state (0.33 to 0.49 ms since the compute bloom), +0.06 ms CPU over the scaffold.
- The Psychedelic and Abstract colour law does not apply (category Liquid Glass).

## TJX's words

On this dash:
- "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27 15:18Z, on the first render; recorded in [HANDOVER.md](HANDOVER.md), "Direction check", and in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).
- "yeah i mean as soon as you can and working with other chata go through it, you should have installed skills to be revieweing this yourself more so i can be hands off" (2026-11-27 16:00Z; HANDOVER.md).
- "good there is no rush, when fable runs out switch to opus max and ultracode if you wanna smash it out" (2026-11-27 16:01Z; HANDOVER.md).
- "i want fucking god tier on hoiw muh ive sprnt" (2026-11-27 18:27Z, relayed by the coordinator; HANDOVER.md).
- [spec.md](spec.md) records the rejection of the first pilot in these quoted words: "replace the dark slab with blobs by separate floating glass pieces that read as glass because of how they bend and catch light". The catalog brief records it as "a dark slab with blobs".

On its family and category (tjx-verdicts.md, "Rejected"): a murky single frosted, tinted slab: "liquid ass"; the first Liquid Glass render, flat-faced pills and a disc with thin rims: "2027 future not anything less". On procedural-only dashes in general (2026-11-23): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".

TJX has not commented on the departure that dropped the colour pools under the glass (HANDOVER.md, "Direction check").

## What it must never look like

- One slab with blobs stuck on it, or a frosted or tinted panel ("liquid ass", the first pilot; RESEARCH.md §4 lists why it failed).
- Flat glass pills that read as today's phone widgets ("2027 future not anything less").
- A painted rim, sheen or fresnel band, a caustic wallpaper, or colour splitting the glass thickness cannot make (family spec, "Is not").
- The shared skeleton the 2026-12-01 audit found repeated across concept dashes: a gear lens in the middle, bare speed text, a row of small beads, a wordmark below. `VernierLoupe`, `VisionPetals`, `FaradayMandala` and `KineticLiquidMetal` copy it; this dash is its source, so a rework must not deepen it.
- Its siblings in the category (`VernierLoupe`, `ShibuyaChromaticPrisma`, `SapphireMystery`, `DichroicLouvre`, `LumenEtch`, `ApertureNine`, `FibreOpticCorona`) must stay distinct from it; `SapphireMystery`'s note says it is never to be mistaken for `LiquidGlass`.
- Findings still open from its own review: faint "scratch-like streaks" from the studio plate in the gear lens and capsule rims; the cold reviewer read the glass as "glossy black plastic"; the blind reader could not name the benchmark (V13).
- From the audit: the unlit shift lights are small dark dashes, and the rpm figure and the logo float under the lenses with no drop of their own.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md` and `mod.rs` has no `Scaffold::new`. It holds today. A merge is not TJX's acceptance; the design sign-off board decides on a rework.
- This dash's own bar:
  - Signature moments live in `mockups/LiquidGlass/sequence/`: the 16 cabochons strobe from the shift point starting lit and fuse into one bar on the limiter while the bead turns white; the upshift ripple runs through the gear lens's rim while the numeral stays still; the side capsules reach for and fuse with the gear lens under hard braking; show grows thickness over 200 ms.
  - Both views, cockpit at (1920, 1835) and hood at (1920, 1760), inside their envelopes.
  - Maths asserted without a GPU: the optics.md §13 tests; the gear magnified about 1.15 times; numerals only where the surface tilts under 22°.
  - Recognisable parts: separate clear sapphire drops, the gear dome, the graduated rev rod with its meniscus bead, the G lens.
  - GPU under 0.5 ms per state with margin (the audit measured p99 0.461 ms).
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | exists (2026-11-27), sources in §6 |
| Sources | RESEARCH.md §6 (Apple WWDC25 219, 323, 356; HIG; Apple Newsroom; Auto Express; 9to5Mac) | exists |
| Reference photos | none kept: the references were viewed in the browser only (HANDOVER.md, W3 NOT ASSESSED) | none |
| Penpot page | `07 · LiquidGlass`, IDs in HANDOVER.md "What sibling dashes must know" | exists |
| 4K masters | Google Drive `FH6 WheelDash v2 - 4K Masters\liquid_glass\` (names in HANDOVER.md "Assets and masters") | not verified on 2026-12-01 (Drive not mounted) |
| Runtime assets | `assets/clusters/liquid_glass/` (`studio_env.png`, `liquid_light.png`) | exist |
| Ledger | [assets/clusters/liquid_glass/ASSETS.md](../../../../../assets/clusters/liquid_glass/ASSETS.md); rows in `assets/ASSETS.md` | exist |
| Telemetry matrix row | [docs/TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md), `LiquidGlass` | exists |
| Goldens | `tests/golden/images/LiquidGlass_*.png` (8: 4 cockpit, 4 hood) | exist |
| Handover shots | `docs/handover-shots/cluster-liquid_glass-*.png` (6) | exist |
| Renders | `mockups/LiquidGlass/` (gitignored) | copied to the FH6 drive |
| `D:\FH6\dashes\liquid_glass\research\` | copies of HANDOVER.md, README.md, RESEARCH.md, spec.md | exists |
| `D:\FH6\dashes\liquid_glass\boards\` | Penpot board exports | empty |
| `D:\FH6\dashes\liquid_glass\masters\` | 4K masters | empty |
| `D:\FH6\dashes\liquid_glass\renders\` | `LiquidGlass\` (states, crops, cockpit composites, the 60-frame sequence, `index.html`), `goldens-main\`, `handover-shots\`, `main-checkout\`, `fix-f\`, `exciting-napier-8fa678\` | exists |
| `D:\FH6\dashes\liquid_glass\review\` | review images | exists |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
