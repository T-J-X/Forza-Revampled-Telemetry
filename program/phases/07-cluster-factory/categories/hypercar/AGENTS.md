# Hypercar category: agents and rules

The category kit for the eight Hypercar dashes, kept by `orch-hypercar` (TJX, 2026-12-01: "install all agents.md needed , skills , mcps etc"). It adds to the root `AGENTS.md`, `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md` and `CLUSTER_PROMPT.md`; where they differ, they win.

## The category rule
`CATALOG.md`, "Categories": hypercar instruments shown as machinery: watch movements, a gyro, exposed structure, a floodlit dial, Le Mans and Formula 1 hardware.
- A render must show a mechanism, movement or structure seen working: a gear train turning at its hand's ratio, a frame turning round a level core, light falling on a dial, a clamp biting a wheel, a strut carrying load.
- Every part looks machined, jewelled or raced. No flat grey slabs, studs or lozenges standing in for hardware (the quality audit of 2026-12-01 found that on AmgOneF1 and ValkyrieLmp1).
- A `recreation` copies the real display. Its board and its direction check put a reference photo beside the render (TJX, 2026-11-29, on AmgOneF1's first build: "nothing like the real life version").

## The dashes and the director who leads each
| Build # | Dash | Target | Family | View | Director (Design Council) |
|---|---|---|---|---|---|
| 9 | `ValkyrieLmp1` | recreation | Race Dash | cockpit+hood | 3B |
| 16 | `AmgOneF1` | recreation | Race Dash | cockpit | 3B |
| 25 | `BugattiTourbillon` | recreation | Classic Analog | cockpit | 3B |
| 34 | `PaganiHorologerie` | recreation | Classic Analog | cockpit | 3B |
| 43 | `T50Floodlit` | inspired | Classic Analog | cockpit | 3B |
| 52 | `KoenigseggGyro` | recreation | Classic Analog | cockpit | 3B |
| 61 | `RattrapanteSector` | concept | Classic Analog | cockpit+hood | 3B |
| 68 | `BionicSpaceframe` | inspired | Race Dash | cockpit | 3B |

All eight are classic analog, horology or motorsport, so 3B leads every one (`program/phases/07-cluster-factory/AGENTS.md`). A glass part, such as RattrapanteSector's gear lens, also follows the optics rules (`docs/specs/optics.md`).

## What each of the six leads owes a Hypercar dash
- **Research scout** (`research-scout-lead`): for a recreation or inspired dash, the real display's photos in `D:\FH6\dashes\<snake_name>\references\`, viewed and not only listed, and every open question in `RESEARCH.md` settled from them. The 5-golden inspection is in `RESEARCH.md` before the board.
- **HMI/UX** (`hmi-ux-lead`): the gear, speed and shift cue read at a glance even where the real car shows them small. Examples: Bugatti's gear sits in a 6 o'clock window; T50 shows no gear at all; KoenigseggGyro's real screen is 108 mm wide. Each departure made for glanceability is written on the board.
- **Design director** (`hmi-design-director`, hat 3B): the mechanism moves only as the data does, at true ratios. Only the shift element strobes. Static metal stays at 20% luminance or less, and red never becomes structure.
- **Technical artist** (`tech-artist-lead`): machined, jewelled or raced materials from the hero library (polished, brushed and anodised metal, sapphire, jewels, carbon, Alcantara). The board's flat gradients become Blender renders at the build.
- **Rust systems** (`rust-systems-lead`): every gear and wheel angle is tested as the hand angle times its ratio. Teeth fade before they alias. No per-frame allocation.
- **QA** (`qa-release-lead`): the closing checklist, goldens on WSL lavapipe, the live bench, and `dash_gates`.

## How a Hypercar dash moves
1. `orch-hypercar` prepares the next not-started dash: research, the 5-golden inspection and reuse gate, then the Penpot board `07 · <Theme>` (sources and renders in `D:\FH6\dashes\<snake_name>\boards\`). Under the pace rule of 2026-12-01 (BRIEFING Update 3), one dash ahead: `BugattiTourbillon`.
2. Boards go to `orch-reviewers` through `D:\FH6\orchestrators\reviewers\REQUEST.md`. Findings come back to `orch-hypercar` and to the dash thread.
3. Only the coordinator starts a dash thread, one per merge. Its chat sits in the sidebar section `Clusters · Hypercar`.
4. The thread builds by `CLUSTER_PROMPT.md`, runs its own closing review and six-lead panel, and merges itself by rule 16.
5. Reworks of merged dashes (`ValkyrieLmp1`) belong to the design sign-off board. `orch-hypercar` sends it findings and does not edit the branch.
6. A dash that comes back from a cloud session goes to `orch-reviewers` first (kind `cloud-return`). TJX, 2026-12-01: "every dash that comes back from the cloud will land here for you to recview to send back to its catagorey orchestrator".

## Who owns what
| Who | Owns |
|---|---|
| Coordinator (`Documents`) | starting and resuming dash threads, the chain ledger, post-merge chores |
| Design sign-off board | re-reviews and reworks of merged dashes (`claude/rework-*`) |
| `orch-reviewers` | the review queue: boards, direction checks, reworks, cloud returns |
| `orch-hypercar` | the category's state table, research and boards ahead, findings to building threads, keeping the dashes apart |
| Per-dash files chat | each dash's `AGENTS.md`, `SKILLS.md`, `HISTORY.md`, `TASK.md` |
| Asset orchestrator: Hypercar | the asset plan in `D:\FH6\shared\orchestrators\hypercar\PLAN.md` (stopped as a duplicate on 2026-12-01; its plan stands) |

## Keeping the eight apart (`CATALOG.md`, "Tell it apart from its siblings")
| Dash | Skeleton | What no sibling has |
|---|---|---|
| `BugattiTourbillon` | three round dials in one polished lobe housing | gear trains and a skeleton X bridge turning with the hands |
| `PaganiHorologerie` | two equal dials either side of a screen, in a fluted crescent | the porthole wheel at 6 o'clock and the gear drum in a capsule |
| `T50Floodlit` | one deep tube dial between two low panes | no light of its own: lit by hidden rim lamps, needle shadows |
| `KoenigseggGyro` | one 5:3 screen object | the frame turns with the wheel round a level core |
| `RattrapanteSector` | a 110° fan from an off-screen pivot | the split hand held by a clamp: a shift coach |
| `BionicSpaceframe` | an open spiral-strut truss, no panel | the frame carries every instrument in a node |
| `ValkyrieLmp1` | a carbon wheel face with a window | the endurance wheel's lights and encoders |
| `AmgOneF1` | a floating screen over the wheel's LED bar | the F1 wheel-rim shift lights |

## TJX's words about this category
- 2026-11-27, on the first Liquid Glass render (the bar for every dash): "2027 future, not anything less".
- 2026-11-28: "some hypercars and supercars inspiration clusters" (the inspired dashes T50Floodlit and BionicSpaceframe).
- 2026-11-29, on AmgOneF1's first build: "nothing like the real life version".
- 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit".
- 2026-12-01: "i want Research done to cut down even more time and start using more penpot tabs open more, refine the design."
