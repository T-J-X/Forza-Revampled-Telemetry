# Rework: every dash better, and lighter on the GPU

TJX, 2026-12-01: "everyone needs rework and everyone needs to be lighter on the gpu with no quality loss". Earlier that day, in the quality audit chat: "Seriously make sure all threads are correct alot of work looks like shit", and on the merged `PorscheAnalog`: "amater hour".

## What it means here

- **Every built dash is reworked:** the nine that are merged, and the nine being built before they merge. A merged dash is not an accepted one.
- **Every dash costs the GPU less than it does today, and looks the same or better.** Rule 7's limit (under 0.5 ms GPU per dash at 3840x2160) stays the ceiling. The aim is lower than each dash's own baseline.
- **No number yet.** TJX gave none. Until TJX or the master sets one, a rework must measure a lower p50 and a lower p99 than the same dash on `main` before it, in the same states. The master proposes one figure for all dashes after the first three reworks show what the kit can save, the way rule 7's 0.3 ms CPU share got its number.
- **No quality loss is shown, not claimed** (below).

## Who does what

| Who | Does |
|---|---|
| The design sign-off board | Reworks each merged dash on its own `claude/rework-*` branch, three at a time, with one GitHub issue per dash. It merges each by rule 16 and posts `MERGED <Name> · <sha>` to the queue orchestrator. |
| A dash thread that is still building | Applies this page to its own dash before its closing review. |
| The category orchestrator | Sends findings, and checks that the reworked dash still fits its category and stays apart from its siblings (`CATEGORY.md`, job 7). |
| `orch-reviewers` | Reviews each rework, and says when a dash is accepted. |
| A kit thread | A saving that sits in `fh6-kit` is made once there, in its own thread, not once per dash. The master names the thread. |
| The master | Keeps the order below and the numbers on the board. |

## The baseline

GPU p50 per dash at 3840x2160, from the quality audit's 4K review sets of `main` on the PC's card (2026-12-01), with the main defect it saw at 1:1:

| Dash | GPU p50, ms | Main defect at 1:1 |
|---|---|---|
| `RetroCyber` | 0.506, over the limit | unlit segments nearly invisible; a white gear breaks the VFD's colours |
| `VisionSpatialGlass` | 0.418 | two rpm sliders show one value, one reads backwards |
| `AmgMbuxSuperscreen` | 0.404 | a flat grey road wedge; the gear stranded at the bottom right |
| `PorscheAnalog` | 0.396 | plastic bezels, flat faces, dials stacked; rejected by TJX |
| `LiquidGlass` | 0.394 | the best of the glass set; unlit shift lights are dark dashes |
| `TeslaAdas` | 0.317 | the cars are untextured boxes; the road is lines on black |
| `BoschDdu` | 0.272 | the housing is a thin outline, with no carbon or depth |
| `ValkyrieLmp1` | 0.255 | the carbon reads as grey camouflage |
| `Gt7HoodPro` | 0.166 | the rev bar is dark until the limiter |

The nine dashes still being built have no baseline here. Each measures its own before its closing review.

## The order

1. What TJX rejected: `PorscheAnalog`.
2. What is over the limit: `RetroCyber`.
3. The rest, dearest first: `VisionSpatialGlass`, `AmgMbuxSuperscreen`, `LiquidGlass`, `TeslaAdas`, `BoschDdu`, `ValkyrieLmp1`, `Gt7HoodPro`.
4. The nine being built, each inside its own thread.

## Two steps, kept apart

A rework changes the look and the cost. Mixed in one commit, nobody can tell whether a saving cost quality. So each dash takes two steps, each with its own commits:

**Step 1: lighter, with the look untouched.** Only changes that should leave every pixel as it is.
- The proof is the dash's goldens: byte-identical on lavapipe in WSL, checked twice, with none rewritten (`docs/goldens.md`).
- Where a golden does change, the step is not lossless as it stands. Either take the change out, or show it with `visual-review diff` against the render before (crop pairs and the heat map at 1:1) and have `orch-reviewers` answer yes or no to "is anything worse". A no sends it back.
- Measure before and after with the same command, on the same card, in the same states: `preview-export --cluster <Name>` prints the GPU time per state, and the live bench (`--bench-seconds`) gives the CPU share.

**Step 2: better.** The design rework itself: the board first, then the code, the closing review with the six-lead panel, and new goldens. Its GPU time must still be under the figure step 1 reached, or the handover says in numbers what the new look costs and why it is worth it.

## Where the GPU time goes

Find the cost before changing anything. `Kit::set_gpu_timeline` gives the GPU time of every pass of a frame and of the gaps between them, and `bench-render` times the kit alone. The kit's own measurements (`docs/perf/render-kit.md`) point at these, none of which changes a pixel when done right:

1. **Glass drawn only where it shows.** A glass layer costs about 0.046 ms before any optics (the backdrop copy and a new segment), and the optics shader over a panel-sized lens about 0.083 ms more. Trimming a lens to its visible band saved 0.067 ms in the kit's test. Fewer layers, and each no larger than what it bends.
2. **Passes.** Each render pass adds about 10 µs of submit work on the CPU, and a new segment reloads its target on the GPU. Shapes that can share a pass should.
3. **Pixels shaded.** The `work px` column of `bench-render` is the area the frame really shades. A pass should cover what it changes, not the whole envelope.
4. **Bloom.** It cost 0.04 to 0.09 ms in the kit's two samples. Its input should hold only what glows, and its extent only where the glow reaches.
5. **Frames that need not be drawn.** A dash whose `animating()` stays true draws at the display's refresh rate instead of the packet rate, and takes that GPU time from the game. Check what each dash reports at a steady cruise and when parked. The parked, dimmed dash has its own limit in `optical-oled-physics-audit`.
6. **The kit, once.** A saving that every dash would repeat belongs in `fh6-kit`. Send it to the master instead of copying it into a dash.

A change that trades look for time (a smaller blur, fewer samples, bloom off) is not step 1. It goes to `orch-reviewers` as a design question, with the crop pairs.

## What goes on record

In the dash's `HANDOVER.md`, for each step: the GPU p50 and p99 per state before and after, the command and the commit they were measured at, the golden check's output, and for step 2 the review panel. The master puts the before and after on the board.
