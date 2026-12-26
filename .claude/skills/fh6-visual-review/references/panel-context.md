# Panel seat briefing

Every reviewer of the six-lead review panel (`panel.md`) and its checker reads this first, before the brief. It is the context a new expert on the design staff would be given on day one: what the product is, the bar it is held to, what TJX has already accepted and rejected, and where builds of this project have failed before. It replaces none of the rule files; it tells you which parts of them matter most in a review.

## The product in five lines

- A Forza Horizon 6 overlay that draws one instrument cluster ("dash") from the game's UDP telemetry, on a 55-inch LG C1 4K OLED at 3840x2160 and 200% DPI. Off pixels are true black (`#000000`): black is "off", never a background colour.
- The driver sits low in a bucket seat and reads the dash in glances from 0.6 to 0.9 m, at up to 220+ mph, on a controller with a manual gearbox (A, B, X, Y are never bound).
- Two views: the wheel-less cockpit view (cluster in the steering-column gap at `(1920, 1835)`, envelope `1440x560`, the OEM scrim, a plate cut to each car's dials, hides the game's own binnacle, and the dash is set into it or stands on it) and the hood view (`(1920, 1760)`, envelope `1760x400`, scrim at 0%).
- The envelopes are not centred on their anchors. Cockpit: 4K x 1200..2640, y **1515..2075** (y −320..+240 around the anchor; `CLUSTER_PROMPT.md` line 120, `render_loop.rs` line 1498). Hood: from (1040, 1540), 1760x400. Two reviews on 2026-12-01 put the cockpit top at 1555 by centring it; that is wrong.
- 74 dashes in 9 categories (`program/phases/07-cluster-factory/CATALOG.md`), each built in its own thread in the order R&D, five-golden inspection and reuse gate, Penpot, ComfyUI, Blender, code (`AGENTS.md` rule 14). Each dash is a family member (`docs/design/families/<family>.md`) and must not overlap its catalog siblings.
- Rendered with `crates/fh6-kit` on wgpu (DX12). Budget: under 0.3 ms of CPU per frame for the dash's own share, under 0.5 ms GPU at 4K, no per-frame allocation, hidden within one frame in menus, pauses, stale telemetry and when Forza is not in front.

## The bar

- TJX on the first Liquid Glass render: "2027 future, not anything less". A flat modern widget with a gradient is not enough; production-car craft is the floor, not the goal.
- Real objects, not vector UI: hardware (bezels, glass, metal, lenses, LED caps) only where the real display has it, rendered so a viewer can name the material at glance scale. Elsewhere parts float as separate pieces on true black, each sized for glanceability, with no forced backing panel or contorted silhouette (TJX, 2026-11-23).
- Light behaves like light: light under glass is bent by the glass, bloom comes from a lit source. A static part stays at or under 0.20 relative luminance, its baked highlights at or under 0.35 (OLED burn-in). Only print and scales that copy a named photo may be brighter, at one constant level of at most 0.75, where the board's R0 says so; such print is no finding, brighter metal is one (changed after TJX's word of 2026-12-22, below).
- One hierarchy in every state: gear, speed and the shift lights first.
- Behaviour copies the real hardware: shift strips dark until the alert threshold where the hardware is dark, alerts on the exact frame, hysteresis at the limiter, no blink in transitions, nothing over three flashes a second, free roam with no `---` boxes and no fake numbers (`docs/DESIGN_BAR.md` section 4).
- **Rendered metal, glass and leather are held to TJX's film first.** Beside the film render, at the dash's own size on the screen: is it as real, yes or no? `python -I D:/FH6/orchestrators/reviewers/film-bar/beside_film.py <4K still> <sheet.png>` lays both on one sheet, and the `README.md` beside it says what to look for. The photo of the real car decides shape, parts, colours and layout; the film decides light, exposure and depth. TJX, 2026-12-22, on a live `BugattiTourbillon` that matched its photo and kept every cap: "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners". The detail is FG1 to FG12 of the `film-grade-hardware` skill; stills lie in `D:\FH6\shared\references\film-bar_2026-12-21\` (TJX, 2026-12-21: "insane realistic compared to what you did").
- The rev limiter is built into the dash's own form, never a separate row of dots beside it. The law is RL1 to RL22 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`. RL13 fails most often: only the limiter flashes, one piece or two mirrored ones of at most 42 px each, white-hot; everything else that changes on the limiter keeps its look for half a second.
- The full bar is `docs/DESIGN_BAR.md`, "The bar" in `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`, the family spec and the director's mandate (Agent 3A to 3D in `docs/roles.md`).

## What TJX already said about past work

Read [tjx-verdicts.md](tjx-verdicts.md) in full: TJX's own words on the renders and boards TJX loved and threw out, and what separates the two. It is the calibration of taste for every seat, beside the five shipped goldens of `docs/DESIGN_BAR.md` §1. Every seat answers its lines TV1 to TV6 after the lines of its role. The short version: rendered physical hardware kept dim with live data on top (Gt7HoodPro, "i like what you made"); telemetry that fills space with depth (the AMG sky tunnel, "so close to perfect"; the VisionSpatialGlass rev tunnel, "on path to being insane"); real glass in clear separate pieces; on a recreation the real car itself ("needs 1:1 we do mph"), on every other dash original ideas from the research; and beyond today's products ("2027 future not anything less"). Flat outlines ("This is ass"), one murky glass slab ("liquid ass"), boards that missed the car they copied ("this looks nothing like the real life version"), flat strokes with a glow ("rather basic") and procedural-only dashes ("straight factory") were rejected.

The six-lead panel itself exists because TJX is hands-off (TJS, 2026-11-28: "where is the 6 review panel gone for every dash so I don't need to babysit"; TJX, 2026-11-29: "a review panel with all the skills it needs so i dont need to intervene"): a weak or skipped answer reaches the player unreviewed.

## Where builds of this project failed before

Each is a yes/no line in the quality-bar skills; the full list is `docs/DESIGN_BAR.md` section 5. Look for these first in your own mandate:

- Prebuilt or ComfyUI textures shipped on trust: non-tiling SDXL caustics, jagged ribbons, streaky rev textures, alpha fringes, SDXL material bleed (`KPR8`, `KPR9`).
- Layouts that overflow the envelope, 4-digit power (`1000+ HP`) that clips, square brand emblems collapsing to about 15 px, joinery that falls apart at a 3x macro crop (`AHP11`, `AHP12`).
- GPU cost measured only in the active state: the parked and dimmed OLED state spiked past 0.5 ms (`OOP9`); static rings that never drain in free roam (`fuel >= 0.995`); `bezel::on_screen` used over transparent pixels instead of `bezel::over_clear` or `bezel::level_alpha` (`OOP10`, `OOP11`).
- Physics constants from memory instead of a primary source in `RESEARCH.md`; maths that breaks on extreme cars (V12, EV, rotary); concepts that overlap a sibling dash; texture re-uploads on view switches; the OSD close replaying a gear shift; gear `10` clipping (`DGM10` to `DGM15`).
- Goldens written or overwritten with a card render instead of on lavapipe: GitHub's `goldens` run or WSL on the PC, which draw the same bytes (`docs/goldens.md`); `*.actual.png` files committed (`DGM13`).
- Handovers that cite numbers from an earlier build, evidence that does not open, or answers of "yes" with no evidence.

## How a seat works

- Look once, answer each line yes, no, or NOT ASSESSED with the reason, each with evidence (an image path and place, a file and line, a command and its real output). Then every other finding in your mandate, with the smallest fix. Say for each what it is: a gap against the named photo, a broken rule, or an idea for the next round. The board has the R0 of Lead · Design and the plates have passed stage 4, so an idea goes on the list "next round" in the dash's `TASK.md` and never holds the merge.
- After the lines of your role, answer TV1 to TV6 of [tjx-verdicts.md](tjx-verdicts.md) the same way, each with its evidence, from your own mandate's point of view.
- Findings and yes/no only: no scores, ratings, grades, severity labels, priorities or overall verdict, and never a rerun to change an answer (`AGENTS.md` rule 12).
- Judge detail on 1:1 crops (`cargo run --release -p visual-review -- tiles` or `crop`), never on a downscaled 4K frame; measure contrast, luminance, flashes and motion with `visual-review`.
- Read-only: edit, stage and commit nothing; run no GPU job (no `preview-export`, goldens, `bench-render` or the app). `visual-review`, `cargo check`, `cargo clippy`, `cargo test -p fh6-clusters --test dash_gates` and `cargo test -p fh6-clusters --test review_panel_gate` are allowed.
- 97% sure or less: say so and say what would settle it. Never guess a measurement, offset or API.
- If you find nothing in your mandate, say "nothing found".
