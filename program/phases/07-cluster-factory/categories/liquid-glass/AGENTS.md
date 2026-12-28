# Liquid Glass category: agents and rules

Kept by `orch-liquid-glass`, the Liquid Glass category orchestrator (TJX, 2026-12-01: "i want you to make a new orchestrator for each catagorey of dashes"). Read with the root `AGENTS.md`, `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md` ("Categories" and "Glass, and the two glass categories"), `docs/design/families/liquid-glass.md` and `docs/specs/optics.md`.

## The category rule
Clear optical glass over OLED black. The glass itself is the instrument, the light lives under it, and every effect is a real optics equation (`fh6_kit::OpticalGlass`, `fh6_kit::optics`).

A render must show clear glass that reads by how it bends and catches light: no frost, no flat tint, no painted rim, no fresnel band, no texture inside the glass. The glass rule binds every dash of this category whatever its family. Colour comes only from three sources: the light under the glass, absorption, and dispersion or interference that a cited equation produces. The only colour a clear part may add is the studio it mirrors.

## The dashes and who leads them
Design Council director by family (`program/phases/07-cluster-factory/AGENTS.md`). 3A leads the glass of every dash here.


Open a dashboard name for its task. Follow the [cloud workflow](../../../../orchestrators/README.md#cloud-dashboard-qualification) and check the current source before acting on older instructions. The desktop assignments below are historical.

| Build # | Dash | Family | Lead director | Skeleton (one each; see "Kept apart") |
|---|---|---|---|---|
| 1 | [LiquidGlass](../../../../../crates/fh6-clusters/src/clusters/liquid_glass/TASK.md) | Liquid Glass | 3A | separate sapphire drops, one per instrument, over a rev rod |
| 17 | [VernierLoupe](../../../../../crates/fh6-clusters/src/clusters/vernier_loupe/TASK.md) | Liquid Glass | 3A | a straight rev rail read through a sliding contact loupe |
| 26 | [ShibuyaChromaticPrisma](../../../../../crates/fh6-clusters/src/clusters/shibuya_chromatic_prisma/TASK.md) | Sci-Fi | 3C, with 3A for the glass | asymmetric slit → beam → prism → fan, one line |
| 35 | [SapphireMystery](../../../../../crates/fh6-clusters/src/clusters/sapphire_mystery/TASK.md) | Classic Analog | 3B, with 3A for the glass | an invisible sapphire disc with one lance and lume indices; gear under a centre cabochon |
| 44 | [DichroicLouvre](../../../../../crates/fh6-clusters/src/clusters/dichroic_louvre/TASK.md) | Liquid Glass | 3A | two towers of thin-film slats closing bottom-up with rpm |
| 53 | [ApertureNine](../../../../../crates/fh6-clusters/src/clusters/aperture_nine/TASK.md) | Modern Digital 2027 | 3A (glass); family lead named at the direction check | a nine-blade iris that is the tach, readouts on its horizon line |
| 62 | [LumenEtch](../../../../../crates/fh6-clusters/src/clusters/lumen_etch/TASK.md) | Liquid Glass | 3A | edge-lit PMMA sheets: a lit sill below, numbers as lit sheets of stacks |
| 69 | [FibreOpticCorona](../../../../../crates/fh6-clusters/src/clusters/fibre_optic_corona/TASK.md) | Liquid Glass | 3A | the slit lamp: a chrome collar low feeding a fan of fibres into a straight tip bar |

**Kept apart.** The catalog briefs of DichroicLouvre, LumenEtch, ApertureNine and FibreOpticCorona all put an arc round a centred gear. Their research of 2026-12-01 (section 0 of each `RESEARCH.md`) replaced that with the skeletons above, each following from its own physics.

The reviewers' queue lists VernierLoupe's skeleton (centre lens, plain speed beside it, bead row above, wordmark below) as shared with VisionPetals, FaradayMandala and KineticLiquidMetal. The sign-off board (issue 107, F17) also found that its lower row repeats the LiquidGlass pilot's.

## The six leads, for a dash of this category
- **Design director (3A, plus the family director):** the Penpot page, the glass rule at 1:1, the signature moment, and the 2027 step (TV6).
- **HMI/UX lead:** gear and speed lead at the blur gate, and rpm readable at a glance from the instrument itself, not only from a figure. Only the shift strip strobes.
- **Research scout:** every optical constant **Cited** or **Computed** against `optics.md` and its sources. Reference photos are in `D:\FH6\dashes\<snake>\references\` (layout: `research\references\`).
- **Technical artist:** the one bespoke ComfyUI asset and the one bespoke Blender asset (on the local card since Runpod closed on 2026-12-08), vetted at 1:1. A pre-built map that fails the 1:1 check does not ship (ShibuyaChromaticPrisma's wet-asphalt tile has a hard seam).
- **Rust systems lead:** optics through the kit (`prism_deviation`, `quarter_wave_stack`, the fibre and light-guide functions, `Dispersion::*`). A new constant goes into `optics.md` first, with its source and a test.
- **QA lead:** goldens on WSL lavapipe, `dash_gates`, the live bench (a dash's share is under 0.3 ms), and the workspace gate.

## Who owns what
- **Coordinator** (`local_af54e728-ae15-415e-8ee2-55a235a1033d`): creates and resumes dash threads (one per merge, TJX 2026-12-01: "Resume 1 per merge") and does the post-merge chores.
- **Dash thread:** its branch, its code, its closing review and the six-lead panel, its merge (rules 12 and 16), and its `HISTORY.md` and `TASK.md`.
- **Design sign-off board** (`local_38403eb1-f5fa-4834-93f9-9e871005c602`): re-reviews and reworks merged dashes (LiquidGlass), one GitHub issue per dash.
- **orch-reviewers** (`local_f45e33f9-14da-420c-a00f-2cff2fd3017a`): every review before a merge. Send requests by the form in `D:\FH6\orchestrators\reviewers\REQUEST.md`. Every dash that comes back from the cloud goes there first (TJX, 2026-12-01).
- **orch-liquid-glass (this category):** keeps each dash's state current, does the research and Penpot boards ahead (one dash ahead while Update 3's pace holds), sends findings to building threads, and keeps the skeletons apart. It never edits a dash thread's branch.

## TJX's words about this category (dated, verbatim)
- 2026-11-27: the first LiquidGlass pilot's single capsule was rejected ("a dark slab with blobs", as CATALOG.md records it); on the first render: "2027 future, not anything less".
- 2026-11-28, on the VisionSpatialGlass boards (the Apple Vision sibling): "This is on path to being insane holy! Love this how it's going"; earlier, its flat outline sheet: "This is ass".
- 2026-11-28: board first, then code, for every change, even small moves.
- 2026-12-01: "i want Research done to cut down even more time and start using more penpot tabs open more, refine the design."
- 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit".
- 2026-12-01: "every dash that comes back from the cloud will land here for you to recview to send back to its catagorey orchestrator" (to orch-reviewers).
- 2026-12-01: "i auth you and all other chats to make folders and use the external drive. use runpod as much as possible" (the Runpod part is replaced by the next line).
- 2026-12-08: "okay so as project manager we are no longer using runpod. we will do all modelling through comfyu ui and blender the same process as before on my local gpu as my funds ran out".
- 2026-12-08: "all renders etrc and all cache chould dgo to d"; "yeah also move anything form this project from e to d let every chat know".
