# Supercar category: agents and rules

Written by `orch-supercar` on 2026-12-01 (TJX, Project manager chat: "Clusters need sub sections with there catagoreys ... install all agents.md needed , skills , mcps etc"). Read with the repo's `AGENTS.md` (17 global rules), `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md` ("Categories", "The five AMG dashes", "Tell it apart from its siblings"), `CLUSTER_PROMPT.md` and `docs/DESIGN_BAR.md` (§2 AMG MBUX rule, §4 behavioural fidelity). Where this file and those disagree, those win.

## The category rule
From `CATALOG.md`, "Categories": road-car driver displays. The AMG MBUX screens and the Lexus LFA are rebuilt as closely as the sources allow. Other dashes are inspired by the 911 GT3 RS, the Lamborghini Revuelto and the McLaren 765LT.

A render must show:
- a named car whose recognisable display parts are there: a production screen or dial, not a race logger;
- for a `recreation` (the four AMG dashes, `LfaV10Nurburgring`): the real screen's look, meaning its colours, glow, line shapes, type case and proportions, judged side by side with the real screen. A correct zone list drawn in the wrong visual language fails. TJX rejected AmgOneF1's first build as "nothing like the real life version";
- for an `inspired` dash (`Gt3RsApogee`, `RevueltoCorsa`, `MclarenSlimDisplay`): the parts an owner would recognise, kept and rebuilt into one idea of the dash's own, with every departure written down;
- the AMG MBUX dashes float on `#000000` OLED black with no forced panel. The default accent is red, except `AmgMbuxSupersport`, which defaults to electric blue (`CATALOG.md`, "The five AMG dashes"; `DESIGN_BAR.md` §2).

## The dashes, in shelf order
| Dash | Build | Target | Family | Design Council lead | State (2026-12-01) |
|---|---|---|---|---|---|
| `AmgMbuxSupersport` | #11 | recreation | Modern Digital 2027 | 3B | building; thread "Build AmgMbuxSupersport dash", PR #21 |
| `Gt3RsApogee` | #20 | inspired | Classic Analog | 3B | not started; the one dash prepared ahead (pace rule): step 1 done (`RESEARCH.md` §11), Penpot page `07 · Gt3RsApogee` |
| `AmgMbuxSuperscreen` | #8 | recreation | Modern Digital 2027 | 3B | merged (421334e3); the design sign-off board re-reviews it |
| `LfaV10Nurburgring` | #47 | recreation | Classic Analog | 3B | not started; pre-research of 2026-11-28 |
| `AmgMbuxClassic` | #38 | recreation | Modern Digital 2027 | 3B | not started; step 1 partial (`RESEARCH.md` §11) |
| `RevueltoCorsa` | #56 | inspired | Modern Digital 2027 | 3B | not started; pre-research |
| `AmgMbuxTrackPace` | #29 | recreation | Modern Digital 2027 | 3B | not started; step 1 partial (`RESEARCH.md` §11) |
| `MclarenSlimDisplay` | #65 | inspired | Modern Digital 2027 | 3B | not started; pre-research |

3B leads every Supercar dash, as the AMG threads already ran it (`hmi-design-director`, hat 3B): production displays, classic analog and road-car digital. It owns the Penpot page, the signature moments and the design section of the closing review. A Supercar dash with a glass part (none today) brings in 3A for that part only.

## Keeping the dashes apart (`CATALOG.md`, "Tell it apart from its siblings")
- The second-generation AMG display is one tunnel shared by three menus. `AmgMbuxSupersport` owns the tunnel with mirrored rev scales, fire walls and torque and power arcs. `AmgMbuxTrackPace` owns the G-Force panel, the telemetry rows, the delta box and the driven-line map; its step-1 note recommends replacing the tunnel with a reference-lap ribbon. `AmgMbuxClassic` owns the two see-through dials over the shared horizon. `AmgMbuxSuperscreen` owns the W214 sky tunnel with its red crescents.
- `Gt3RsApogee` against `PorscheAnalog`: both can turn the scale so the shift rpm stands at 12, so the turned scale is not Apogee's signature. Apogee is one hubless ring with a craft on the rim, a docking strip, an attitude ball and a transfer plot, drawn in the 992.1 RS tick colours.
- `LfaV10Nurburgring` against `Gt3RsApogee`: the LFA's ring moves, while Apogee's ring never moves and holds the gear at its centre.
- `AmgMbuxClassic` against the two-dial dashes of other categories: the AMG tubes, lit sectors and shared horizon make it this dash.

## What each of the six leads owes a Supercar dash
- **hmi-design-director (3B):** a recreation reads as its real display at thumbnail size, set beside the real screen (`visual-review sheet` with real, board and render). An inspired dash keeps the owner-recognisable parts and lists every departure.
- **hmi-ux-lead:** gear, speed and the shift cue read in under 150 ms at the cockpit anchor (1920, 1835) and, for cockpit+hood dashes (`AmgMbuxTrackPace`, `MclarenSlimDisplay`), at the hood anchor (1920, 1760). Small unit labels pass the glance gate (4.5:1); on 2026-12-01 Supersport's failed at 1.5 to 2.3:1.
- **research-scout-lead:** `RESEARCH.md` labels every fact Cited, Computed or Our reading. Reference photos of the real display lit are in `D:\FH6\dashes\<snake>\research\references\` with `SOURCES.md` and sha256. Owner-video frames count as real sources.
- **tech-artist-lead:** production materials read at 1:1: titanium, anodised and satin metal, piano black, leather and alcantara, light under glass. The flat-modern look is not enough (TJX: "2027 future, not anything less").
- **rust-systems-lead:** the shared AMG parts (scales, halftone, the tunnel) are lifted into `common/` before a second AMG dash copies them, through the coordinator. No per-frame allocation, and the dash's CPU share stays under 0.3 ms.
- **qa-release-lead:** goldens written and checked twice on lavapipe in WSL; `dash_gates`; the telemetry matrix row; the review panel section in `HANDOVER.md`.

## Who owns what
- **Coordinator** (`local_af54e728-ae15-415e-8ee2-55a235a1033d`): creates and resumes build threads, one per merge; post-merge chores; shared-code requests in `common/`.
- **Design sign-off board** (`local_38403eb1-f5fa-4834-93f9-9e871005c602`): reworks of merged dashes (`claude/rework-*`), here `AmgMbuxSuperscreen`.
- **orch-reviewers**: reviews on request through `D:\FH6\orchestrators\reviewers\requests\` (form `REQUEST.md`). Every cloud-returned build or rework goes there first (TJX, 2026-12-01).
- **orch-supercar**: the state table (`D:\FH6\orchestrators\orch-supercar\STATUS.md`), research and boards ahead, findings to building threads, and the category's asset plan (`D:\FH6\shared\orchestrators\supercar\PLAN.md`, handed over by the asset orchestrator on 2026-12-01). A board that fixes a part's size writes it in the dash's `RESEARCH.md`. It never edits a dash thread's branch and never starts or stops a thread.

## TJX's words about this category
- 2026-11-23: an MBUX cluster was rejected for looking nothing like MBUX. Clusters named after a real car must be recognisable as that car's real display (`CLUSTER_PROMPT.md` step 1).
- 2026-11-28, on `AmgMbuxSuperscreen` board v4: "It's so close to perfect"; "Just don't lose the clouds they look sick and will animate nice". Boards that copied the W214 part for part were rejected ("It looks nothing like how it should"). Bring original ideas built on the reference.
- 2026-11-28: "the gt3 rs inspired would look dope with an out of this world design" (`Gt3RsApogee`).
- 2026-11-28 (TJS): board first, then code, even for small moves.
- 2026-11-29, on `AmgMbuxSuperscreen`: "the temu version"; "speak to your orchestrator design review over and over until even beter than mercedes".
- 2026-11-29, on AmgOneF1: "this looks nothing like the real life version".
- 2026-12-01, quality audit chat: "Seriously make sure all threads are correct alot of work looks like shit".
- TJX drives a 2026 Mercedes and a manual gearbox on the controller (A, B, X and Y are locked; `AGENTS.md` rule 4).
