# Rework: every dash better, and lighter on the GPU

TJX, 2026-12-01, in the cloud chat "Project pruning and orchestrator setup": "everyone needs rework and everyone needs to be lighter on the gpu with no quality loss". The same day, in the design sign-off board chat, on the merged `PorscheAnalog`: "i looked back at the porshe cluster and thats amater hour".

**Status, 2026-12-08:** the cloud chat's ask has not reached the chats on the PC yet. The sign-off board reworks the merged dashes one at a time, starting with `PorscheAnalog`, to its own GPU bar, "not slower than now". This page applies to a chat once the Project manager passes it on as a numbered update in `BRIEFING.md`; until then the table below says who would do what.

**Status, 2026-12-21:** the design sign-off board is closed ([README.md](README.md), the note at the top). A merged dash is reworked in its own chat, which its category orchestrator starts (CLUSTER_PROMPT.md, "The dash pipeline and the review loop"). The board's findings stay on issues #95 to #112, and its records are in `D:\FH6\orchestrators\signoff\`. Below, read the Project manager as the Project Lead, `orch-reviewers` as Lead · Design and `pm-tracker` as Lead · Tracking.

## What it means here

- **Every built dash is reworked:** the ten that are merged, and the eight being built before they merge. A merged dash is not an accepted one: on its first pass (2026-12-01) the design sign-off board said no to all eighteen (issues #95 to #112).
- **Every dash costs the GPU less than it does now, and looks the same or better.** Rule 7's limit (under 0.5 ms GPU per dash at 3840x2160) stays the ceiling. The aim is lower than each dash's own baseline: "not slower" is not enough.
- **No number yet.** TJX gave none. Until TJX sets one, a rework must measure a lower GPU p50 and a lower p99 than the same dash before it, on the same `main`, card, command and states.
- **No quality loss is shown, not claimed** (below).

## Who does what

| Who | Does |
|---|---|
| The dash's own chat (the design sign-off board until 2026-12-21) | Reworks its merged dash on a `claude/rework-<snake_name>` branch, from the findings on its issue; merges it by rule 16 and posts `MERGED <Name> · <sha>`. |
| A dash thread still building | Applies this page to its own dash before its closing review, and fixes the board's findings on its issue. |
| The category orchestrator | Checks that a reworked dash still fits its category and stays apart from its siblings. |
| `orch-reviewers` | Reviews a rework's board, and any change in pixels, on request. |
| A kit thread | Makes a saving that sits in `fh6-kit` once, there, in a thread of its own. |
| The coordinator | Does the chores after a rework's `MERGED` (catalog, asset ledger). |
| `pm-tracker` | Reports each dash's before and after to TJX. |

## The baseline

GPU time at 3840x2160 on the PC's card (RTX 3070 Ti Laptop, DX12) for the ten dashes merged on `main` at `0eaa43c1` (2026-12-08): the quality audit of 2026-12-01 (each dash's `TASK.md`), with the four mirroring-glass dashes measured again after PR #85 (`docs/perf/render-kit.md`, p50 only). It sets the order and shows the gap. Each rework still measures its own before and after on the `main` it merges, because `main` moves: PR #85's mirrored-plane filter raised those four dashes by 0.039 to 0.064 ms.

| Dash | GPU, ms | Source | Sign-off issue |
|---|---|---|---|
| `RetroCyber` | p50 0.548, over the limit (0.506 before PR #85, p99 0.512) | `docs/perf/render-kit.md`; its `TASK.md` | #102 |
| `AmgMbuxSupersport` | 0.355 to 0.476 by state, sequence p99 0.482 | its `HANDOVER.md`, closing review | #110 |
| `VisionSpatialGlass` | p50 0.462 | `docs/perf/render-kit.md` | #98 |
| `PorscheAnalog` | p50 0.460 (0.396 before PR #85, p99 0.399) | `docs/perf/render-kit.md`; its `TASK.md` | #96 |
| `LiquidGlass` | p50 0.432 | `docs/perf/render-kit.md` | #97 |
| `AmgMbuxSuperscreen` | p50 0.404, p99 0.434 | its `TASK.md` | #99 |
| `TeslaAdas` | p50 0.317, p99 0.324 | its `TASK.md` | #103 |
| `BoschDdu` | p50 0.272, p99 0.275 | its `TASK.md` | #101 |
| `ValkyrieLmp1` | p50 0.255, p99 0.260 | its `TASK.md` | #95 |
| `Gt7HoodPro` | p50 0.166, p99 0.247 | its `TASK.md` | #100 |

The eight being built (`DriftGlass` #104, `SkylineR34Mfd` #105, `CymaticResonanceField` #106, `VernierLoupe` #107, `AmgOneF1` #108, `FaradayMandala` #109, `VisionPetals` #111, `KineticLiquidMetal` #112) each measure their own before their closing reviews.

`PorscheAnalog`'s rework branch started from `main` before PR #85, when the dash measured 0.396 ms p50 and 0.399 ms p99 (its `TASK.md`). Once it merges today's `main`, its baseline is the figure on that `main`, not the older one.

## The order

The design sign-off board set the order: `PorscheAnalog` first (TJX rejected it), then worst first by the board's findings. Since 2026-12-09 the Project Lead grants the build slots, by TJX's category order (root `AGENTS.md` rule 18). One case is the GPU's own: `RetroCyber` is over rule 7's limit on `main`, and its step 1 below (lighter, with the pixels unchanged) need not wait for its design rework.

## Two steps, kept apart

A rework changes both the look and the cost. Mixed in one commit, nobody can tell whether a saving cost quality. So each dash takes two steps, each with its own commits.

**Step 1: lighter, with the look untouched.** Only changes that should leave every pixel as it is.
- The proof is the dash's goldens: byte-identical on lavapipe with none rewritten, in GitHub's `goldens` run or in two runs in WSL (`docs/goldens.md`).
- Where a golden does change, the step is not lossless as it stands. Either take the change out, or show it with `visual-review diff` against the render before (the crop pairs and the heat map at 1:1) and have `orch-reviewers` answer yes or no to "is anything worse". A no sends it back.
- Measure before and after with the same command, on the same card, in the same states: `preview-export --cluster <Name>` prints the GPU time per state, and the live bench (`--bench-seconds`) gives the CPU share.

**Step 2: better.** This is the design rework itself: the board first, then the code, the closing review with the six-lead panel, and new goldens. Hardware is made with `film-grade-hardware` and held to the stills in `D:\FH6\shared\references\film-bar_2026-12-21\`; motion is designed and built with `instrument-motion`. Its GPU time must still be under the figure step 1 reached, or the handover says in numbers what the new look costs and why it is worth it.

## Where the GPU time goes

Find the cost before changing anything. `Kit::set_gpu_timeline` gives the GPU time of every pass of a frame and of the gaps between them, and `bench-render` times the kit alone. The kit's own measurements (`docs/perf/render-kit.md`) point at these, none of which changes a pixel when done right:

1. **Glass drawn only where it shows.** A glass layer costs about 0.046 ms before any optics (the backdrop copy and a new segment), and the optics shader over a panel-sized lens about 0.083 ms more. Trimming a lens to its visible band saved 0.067 ms in the kit's test. Since PR #85, each mirroring glass layer also builds five backdrop mips (about 0.033 ms on a cluster) and reads them (0.01 to 0.015 ms), so one mirroring layer fewer saves about 0.045 ms. Use fewer layers, and make none larger than what it bends.
2. **Passes.** Each render pass adds about 10 µs of submit work on the CPU, and a new segment reloads its target on the GPU. Shapes that can share a pass should.
3. **Pixels shaded.** The `work px` column of `bench-render` is the area the frame really shades. A pass should cover what it changes, not the whole envelope.
4. **Bloom.** It cost 0.04 to 0.09 ms in the kit's two samples. Its input should hold only what glows, and its extent only reach as far as the glow does.
5. **Frames that need not be drawn.** A dash whose `animating()` stays true draws at the display's refresh rate instead of the packet rate, and takes that GPU time from the game. Check what each dash reports at a steady cruise and when parked. The parked, dimmed dash has its own limit in `optical-oled-physics-audit`.
6. **The kit, once.** A saving that every dash would repeat belongs in `fh6-kit`. Send it to the coordinator as a request for shared code instead of copying it into a dash.

A change that trades look for time (a smaller blur, fewer samples, bloom off) is not step 1. It goes to `orch-reviewers` as a design question, with the crop pairs.

## What goes on record

In the dash's `HANDOVER.md` and `HISTORY.md`, for each step: the GPU p50 and p99 per state before and after, the command and the commit they were measured at, the golden check's output, and for step 2 the review panel. The dash's chat posts the before and after on the dash's sign-off issue.
