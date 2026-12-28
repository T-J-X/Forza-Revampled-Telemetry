# Retro category: agents and rules

The kit for every chat that works on a Retro dash, written by `orch-retro` (2026-12-01; Update 2 of `D:\FH6\orchestrators\BRIEFING.md`). It adds to the root `AGENTS.md`, `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md` and `CLUSTER_PROMPT.md`, and changes none of them.

## The category rule
Retro is heritage dials and the electronics of the 1970s to 1990s: five-tube analogue clusters, vacuum-fluorescent and dot-matrix displays, colour CRTs, and twists on Skyline and Nismo instruments (`CATALOG.md`, "Categories" and "Retro wish"; `docs/DESIGN_BAR.md` §3).

A render must show one named instrument or display technology of its era, drawn the way that technology really looks: real dial faces, printed scales and the period typeface, needles with hubs and shadows, glass or acrylic with its reflections, and the light source as it really lit (backlit film, bulbs behind filters, VFD phosphor, LCD, LED dice, CRT scanlines). Never a flat or stylised UI that only hints at the period. Concept dashes keep their idea but draw it as real period hardware would show it.

Every Retro dash exposes `config.extra` OSD keys for the needle colour, the backlight or display colour, and the dial face colour (where the dash has one), starting from the real car's colours. It lists them in `spec.md`, the `mod.rs` options and `HANDOVER.md`. Gear, speed and the shift light stay readable in every choice. Where a part does not exist (no needle, no face), the handover says so.

## TJX's words on this category (dated, word for word)
- 2026-11-28 10:53, on the SkylineR34Mfd research: "Yes these old school ones that look realistic is what I'm looking for", "Retro".
- 2026-11-28 10:55: "Yes and you can change for example needle color etc".
- 2026-11-28: "for retro i want some nice twists on some nismo / skyline variants some retro and some modern"; "like retro we already have recreation of the Porsche 911 (992) five-tube cluster".
- 2026-12-01, design sign-off board chat, on the merged PorscheAnalog: "i looked back at the porshe cluster and thats amater hour". A merged or golden dash is not proof of acceptance. The faults to avoid in every Retro dash: dials that overlap, plastic-looking bezels, flat faces, a gear lens over a scale, speed shown twice.
- 2026-11-29, on AmgOneF1 (applies to every recreation and inspired dash here): "this looks nothing like the real life version". Judge side by side with the real hardware.

## Design Council lead per dash (by family, `07-cluster-factory/AGENTS.md`)

Open a dashboard name for its task. Follow the [cloud workflow](../../../../orchestrators/README.md#cloud-dashboard-qualification) and check the current source before acting on older instructions. The desktop assignments below are historical.

| Dash | Build # | Family | Lead |
|---|---|---|---|
| [PorscheAnalog](../../../../../crates/fh6-clusters/src/clusters/porsche_analog/TASK.md) | 2 | Classic Analog | 3B |
| [RetroCyber](../../../../../crates/fh6-clusters/src/clusters/retro_cyber/TASK.md) | 6 | Sci-Fi | 3C |
| [SkylineR34Mfd](../../../../../crates/fh6-clusters/src/clusters/skyline_r34_mfd/TASK.md) | 12 | Classic Analog | 3B |
| [GlyphDotMatrix](../../../../../crates/fh6-clusters/src/clusters/glyph_dot_matrix/TASK.md) | 21 | Modern Digital 2027 | 3C (retro display technology) |
| [GtrNismoMfd](../../../../../crates/fh6-clusters/src/clusters/gtr_nismo_mfd/TASK.md) | 30 | Modern Digital 2027 | 3C (retro), with 3B for the analogue tach |
| [SynthwaveOutrun](../../../../../crates/fh6-clusters/src/clusters/synthwave_outrun/TASK.md) | 39 | Sci-Fi | 3C |
| [HakosukaS20](../../../../../crates/fh6-clusters/src/clusters/hakosuka_s20/TASK.md) | 48 | Classic Analog | 3B |
| [ZNismoSport](../../../../../crates/fh6-clusters/src/clusters/z_nismo_sport/TASK.md) | 57 | Modern Digital 2027 | 3C, with 3B for the pods |
| [TwinDialCharm](../../../../../crates/fh6-clusters/src/clusters/twin_dial_charm/TASK.md) | 74 | Classic Analog | 3B |

## What the six leads owe a Retro dash
- **Research scout:** the real period hardware's photos on `D:\FH6\dashes\<snake>\research\` with `SOURCES.md`, colours sampled from them, and a real-vs-board-vs-render sheet at every milestone.
- **HMI/UX:** rank order gear > speed > shift light at glance, kept in every OSD colour choice; no part over another part's scale.
- **Rust systems:** the dash's share under 0.3 ms CPU and 0.5 ms GPU (RetroCyber is over: p50 0.506 ms); no per-frame allocation; OSD keys parsed and hot-reloaded.
- **Tech artist:** the hardware rendered (Blender, hero library), the textures from ComfyUI with raw-material prompts only, at 1:1 vetting; masters on `D:`, every ComfyUI and Blender job on the local card (no Runpod since 2026-12-08).
- **QA:** goldens on WSL lavapipe, `dash_gates`, the workspace gate, and the handover's OSD key list.
- **Design director:** the Penpot page `07 · <Name>`, board first and then code, even for small moves (TJX 2026-11-28).

## Who owns what
- **Coordinator** (`local_af54e728-…`): starts and resumes dash build threads, one per merge; the ledger.
- **Design sign-off board** (`local_38403eb1-…`): reworks of merged dashes (PorscheAnalog first, RetroCyber after). `orch-retro` sends it notes in `D:\FH6\board\external\`.
- **orch-reviewers**: every board, direction, rework, spot and cloud-return review (`D:\FH6\orchestrators\reviewers\REQUEST.md`).
- **orch-retro**: research ahead and boards for the not-started dashes (one dash ahead under Update 3: GlyphDotMatrix), findings to building threads, and this kit. Status: `D:\FH6\orchestrators\orch-retro\STATUS.md`.

## Siblings: no two share a skeleton
- PorscheAnalog: one binnacle with a dominant centre tach.
- SkylineR34Mfd: a centre tach with MFD tiles floating around it.
- RetroCyber: one wide VFD cavity with segments and a chevron arc.
- GlyphDotMatrix: separate LED modules (5×7 epoxy gear, an HP package for speed, a dot bar, a dot dyno).
- GtrNismoMfd: asymmetric, with an MFM screen at the left, a toothed tach and a blue LCD gear pod at its upper right.
- SynthwaveOutrun: a colour CRT scene (sun, horizon, grid) in a moulded recess.
- HakosukaS20: a straight row of six touching cowls, two equal big dials and a gear drum between them.
- ZNismoSport: three hooded pods above a TFT with a noon-redline tach.
- TwinDialCharm: one shallow hood over two black dials, with a charm hanging in the notch above the central dot-matrix screen.

Check each dash’s `RESEARCH.md` and `README.md` for the references and board history.
