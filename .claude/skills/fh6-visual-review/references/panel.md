# The six-lead review panel

TJS, 2026-11-28: "where is the 6 review panel gone for every dash so I don't need to babysit". Every dash runs this panel at its closing review (`CLUSTER_PROMPT.md` step 10), on the final build and after the handover draft, before it merges (`AGENTS.md` rule 16). TJX, 2026-11-29: "a review panel with all the skills it needs so i dont need to intervene, check past clusters for the quality i aexpect". Since 2026-12-22 a dash has one full panel (`D:\FH6\orchestrators\DASH-PIPELINE.md` section 5): first the two hardware seats, `tech-artist-lead` and `hmi-design-director`, look at the final pictures beside the named photo and their gaps are fixed; then all six seats and the checker run, once. The seat that raised a hardware point says yes to its fix. No merge while a gap against the photo is only reported (TJX, 2026-12-08). Between those two points the dash orchestra sends milestone reviews (see "Milestone reviews" below).

**Past clusters are the bar.** Every reviewer reads [tjx-verdicts.md](tjx-verdicts.md), TJX's own words on the renders TJX loved and rejected, and answers its lines TV1 to TV6 after the lines of its role.

## Who

Six fresh-context reviewers, one for each lead in `program/phases/07-cluster-factory/AGENTS.md`, and then one checker: seven agents in all, which root `SKILLS.md` section 6 pre-approves. Start the six at once, as six parallel Agent calls in one message, or as one Workflow where the session has the opt-in. Each one sees the dash's files and the rules: this is an expert panel, not the blind read (the `cold-reviewer` stays the one blind reviewer).

Every seat is a project agent in `.claude/agents/`, with the expert's background, mandate and working rules built in (TJX, 2026-11-28: a much better HMI expert, a software designer of 20 years at Apple, Mercedes and Tesla, and a senior Rust engineer, so that the design reviews happen; "you are a design staff of 6 or should be, better skills and context"). Start each seat with its `subagent_type` and the brief below:

| # | Seat | `subagent_type` |
|---|---|---|
| 1 | Design director | `hmi-design-director` |
| 2 | HMI/UX | `hmi-ux-lead` |
| 3 | Research scout | `research-scout-lead` |
| 4 | Technical artist | `tech-artist-lead` |
| 5 | Rust systems and graphics | `rust-systems-lead` |
| 6 | QA | `qa-release-lead` |
| — | Checker | `review-panel-checker` |

**One head for all seven.** The brief names the head under review. A seat reads code with `git show <sha>:<path>` or from a clean `git archive <sha>` copy, never from the dash chat's own folder, which moves, and the dash chat holds its commits until the checker is done. Its renders, goldens, bench and screenshots name that head too: a picture made from uncommitted code proves nothing.

Each agent reads `panel-context.md` (in this folder) first: the seat briefing with the product, the bar, TJX's past verdicts and the project's known failure modes. A session that started before those agents were added may not list them: then use `general-purpose` with the agent file's text and `panel-context.md` above the brief.

The panel is enforced in code: `cargo test -p fh6-clusters --test review_panel_gate` (part of `cargo test --workspace`, so of the merge gate in `AGENTS.md` rule 16 step 3) fails for every dash that is finished by the Done rule and whose `HANDOVER.md` has a "Closing review" section but, after its last one, no "Review panel" section naming the six reviewers (design director, HMI/UX, research scout, technical artist, Rust systems, QA) and the checker. Write each reviewer's full name in that section. Only the four dashes that merged before the panel existed are exempt, and that list only shrinks.

| # | Reviewer | Looks at | Answers | Loads |
|---|---|---|---|---|
| 1 | **Design director** (Agent 3: 3A for Liquid Glass and spatial glass, 3B for classic analog, motorsport and GT7, 3C for sci-fi, retro, synthwave, psychedelic and abstract, 3D for ADAS, HUD and AR) | the four states in each view, the cockpit composite, the product page, the sequence's signature moments, the Penpot page, the family spec, "The bar", `docs/DESIGN_BAR.md` | closing lines 22, 26 to 29, 31, 42, 43; V10, V15 to V19; `AHP1`–`AHP12`, `OOP1`–`OOP4`, `OOP11` | `design:design-critique`, `fh6-hmi-design-rules`, `automotive-hardware-parity`, `optical-oled-physics-audit` |
| 2 | **HMI/UX** (Agent 1) | the glance and squint views and their zones, the binnacle fit, the hood view, the logo zone, the blind read's answers, `docs/DESIGN_BAR.md` | closing lines 22, 23, 24, 43, 44; V4 to V12; `OOP5`, `OOP6`, `OOP10`, `DGM1`–`DGM3`, `DGM8`, `DGM14` | `design:accessibility-review`, `fh6-hmi-design-rules`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` |
| 3 | **Research scout** (Agent 0) | `RESEARCH.md` and its sources, the reference photos, the five golden benchmarks, the frozen feature inventory against the render | closing lines 25, 42, 44; V13 to V16; `AHP1`–`AHP3`, `AHP5`–`AHP9`, `AHP11`, `DGM10`, `DGM11`, `DGM15` | `automotive-hardware-parity`, `driver-glance-and-motion-audit`; web search only to check a cited source |
| 4 | **Technical artist** (Agent 5) | `assets/clusters/<snake_name>/` and its `ASSETS.md`, `prebuild/manifest.json`, the recipe, the Drive masters list, the materials at glance scale | closing lines 27, 30, 32, 33, 41, 43; V17, V18 (`references/materials.md`); `KPR1`, `KPR4`–`KPR9`, `AHP12`, `OOP3`, `OOP4`, `OOP7`, `OOP11` | `blender-hero-assets`, `comfyui-hero-textures`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `kit-and-prebuild-reuse-gate` |
| 5 | **Rust systems and graphics** (Agent 2) | the module (`mod.rs` and its submodules), `fh6-kit` / `common/` reuse, the recipe, the perf numbers, the `dash_gates` output | closing lines 1 to 21, 41, 43, 44; `KPR2`, `KPR3`, `KPR5`–`KPR9`, `OOP9`–`OOP11`, `DGM4`, `DGM6`, `DGM7`, `DGM10`–`DGM12`, `DGM14`, `DGM15` | `rust-review` with `rust-skills`, `kit-and-prebuild-reuse-gate`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit` |
| 6 | **QA** (Agent 4) | the handover's evidence: goldens, perf (active & parked/dimmed), live bench, workspace gate, the answers to every checklist line | closing lines 5, 6, 13, 34 to 44; V21 to V26; `OOP9`, `DGM4`–`DGM7`, `DGM9`, `DGM11`–`DGM15` | `optical-oled-physics-audit`, `driver-glance-and-motion-audit` |

## The brief

Give each reviewer this, with the brackets filled in and nothing else changed:

> You are the [reviewer] on a six-reviewer panel for the dash [Name] (catalog row [n], family [family]) in the FH6 WheelDash repo at [repo root]. Read `AGENTS.md`, `SKILLS.md`, `docs/DESIGN_BAR.md`, `program/phases/07-cluster-factory/CLUSTER_PROMPT.md` and `program/phases/07-cluster-factory/AGENTS.md`, and your lead's section of `AGENTS.md`. Load the skills listed for your role (`Loads`). Review only your lead's mandate: [mandate from the table above].
> Look at: the module `crates/fh6-clusters/src/clusters/[snake_name]/` (`RESEARCH.md`, `spec.md`, `README.md`, the `HANDOVER.md` draft), `mockups/[Name]/` (the states, the cockpit composites, the crops, `sequence/`, `review/`), `assets/clusters/[snake_name]/`, `tools/asset-forge/src/recipes/[snake_name].rs` and `docs/handover-shots/cluster-[snake_name]-*.png`.
> Hold it against the past clusters: the five shipped goldens of `docs/DESIGN_BAR.md` §1 and TJX's verdicts in `.claude/skills/fh6-visual-review/references/tjx-verdicts.md`.
> 1. Answer each of these lines yes, no, or NOT ASSESSED (with reason), with its evidence (a file and line, an image path and the place in it, or a command and its output): [closing lines, V lines, and skill checklist lines from the table], then TV1 to TV6 of `tjx-verdicts.md`.
> 2. Then list every other finding in your mandate: what is wrong, where, the evidence, and the smallest fix.
> Findings and yes/no answers only: no scores, ratings, grades, severity labels and no overall verdict. Look once; you will not be asked again. Judge detail on 1:1 crops (`cargo run --release -p visual-review -- tiles` or `crop`), never on a downscaled 4K frame. Read-only: edit, stage and commit nothing, and run no GPU job (no `preview-export`, goldens or app); `visual-review`, `cargo check`, `cargo clippy` and `cargo test -p fh6-clusters --test dash_gates` are allowed. If you find nothing, say "nothing found".

## The checker

When all six have answered, start one more fresh agent with every finding and answer, and the same paths. For each, it opens the evidence (the file, the image, or the command again) and says confirmed or not confirmed, with its reason. It adds a finding of its own only where a reviewer's evidence shows something else wrong.

## After the panel

- Fix every confirmed finding you accept, and write why for one you don't. Re-capture and re-check only what a fix touched, then walk the closing checklist again.
- Never run the panel again to get a different answer, and never reword a brief: that is the critic loop `AGENTS.md` rule 12 forbids. A redesign after a no-go is a new review point, with a new panel.
- Write `## Review panel` in the handover: for each reviewer, its yes/no answers and findings (short), the checker's answer to each, and what was done.
- Post `REVIEW PANEL <Name>` in your thread: how many findings, how many confirmed, and whether each was fixed or reported. Then merge (`AGENTS.md` rule 16).

## Milestone reviews

TJX, 2026-11-29: "create an orchestra for them so they never stop". The dash orchestra (a scheduled task on the PC, every 30 minutes; its ledger and notes are in `%USERPROFILE%\Documents\Dash_Tools\dash-chain\`) keeps every dash thread moving. When a dash has a new render, board export or sequence since its last review, at most once every 90 minutes per dash, it runs a two-reviewer milestone review:
- the `cold-reviewer` agent, with the neutral, logo-masked packet of `method.md`;
- one fresh **quality reviewer**. It loads `fh6-hmi-design-rules`, `fh6-visual-review`, `design:design-critique`, `automotive-hardware-parity`, `optical-oled-physics-audit` and `driver-glance-and-motion-audit`, compares the work at 1:1 with the five goldens and `tjx-verdicts.md`, and answers TV1 to TV6 with findings.

It sends the findings to the dash's thread as `ORCHESTRA REVIEW <Name>`. The thread fixes each finding it accepts, or writes why not, in its next update and in its handover. Each milestone is a new review point with the same fixed briefs, so this is not the critic loop `AGENTS.md` rule 12 forbids. It never replaces the dash's own direction check or the full panel at the direction check and the close.
