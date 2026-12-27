# VisionPetals: history

Append-only, dated, oldest first. From 2026-12-01 the dash's own thread ("Build VisionPetals dash") owns this file and adds an entry at every milestone: each board version, each render version, each review and panel, the merge, and TJX's words. Nobody rewrites an entry.

## Log

### 2026-11-28 · A new dash in the Abstract category
TJX added Abstract on 2026-11-28 as "eight brand-new dashes on top of these" (CATALOG.md). Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") adds `vision_petals` as a scaffold: catalog row 51, build #15, Liquid Glass family, cockpit, target `concept`.

### 2026-11-28 · Pre-research
Commit `aa656d74` by the thread "Research the upcoming dashes ahead": `RESEARCH.md` sections 1 to 10 (the Breathe benchmark through Apple's patent US 11,069,255, the maths, telemetry, edge cases, signature moments, library gaps, open questions) and the Drive `references\` folder with `SOURCES.md`. Commit `f21404ad` sweeps its corrections into the brief and `spec.md` (sapphire T about 0.852; the patent's 6 and 8 circles, darker overlaps; the upshift closes by 25 to 40%).

### 2026-11-29 · Thread "Build VisionPetals dash": step 1
Commit `00b3205a`: `RESEARCH.md` §11 to §14 (the photos settle 8 circles and lighter overlaps on the shipped Watch; departures D1 darker overlaps and D2 no cap at six; five-golden inspection; siblings; per-engine charts; the light through stacked petals; the board plan; the reuse gate) and "Stacked floating pieces" in `docs/specs/optics.md` on the branch. Draft PR #58 opened on `claude/dash-vision_petals` after a TLS timeout and a retry.

### 2026-11-29 · Board v1 and v1.1
Page `07 · VisionPetals` (`e49e5e49-ddfa-80ee-8009-04f6443b9d0d`): four state boards, a sheet of gears at the shift point, signature moments and notes. The Penpot export timed out on full boards; previews were pulled through `execute_code`. Commit `a43cd217`: v1.1 board IDs in `README.md`, board-to-code notes in `RESEARCH.md` (§13.1: the ghost petal dropped; gear lens r 98; the 1000 rpm rings as multiplies).

### 2026-11-29 · First build and assets
Commit `f7fe5aef`: the first module (petals, pool of light, beads, gear lens) and the asset recipe (a bespoke ComfyUI dusk panorama and a Blender studio environment). First render under the GPU lock: GPU 0.17 to 0.36 ms per state, sequence p99 0.34 ms. Expectations frozen at 20:10 UTC before the render was opened.

### 2026-11-29 · Cold review, once (seed 51291)
The cold reviewer noticed the gear first and read every gear, speed and rpm zone in the blind glances correctly. It did not name the benchmark ("don't know"), which stands as a no that cannot be fixed. Its findings: petals like glossy clip-art bubbles with nothing bent behind them; arc numerals 4 and 5 missing and no ×1000 unit; the red zone a short stub; the arc fill one blue to the limiter; petals the same blue as the arc; glare across the gear; a pale-lilac limiter hard to tell lit from off; unlit beads reading as grey dots; a G lens with no scale; labels small and grey; the rpm readout competing with the speed.

### 2026-11-29 · Board v2 and the fixes
Board v2 drawn (numerals 0 to 8 inside the ring, petals R 100, a smaller core), v1 kept below as superseded. The code fixes followed: domed petals, core 80, gear lens 86, numerals at r 228 with ×1000, the ring fill from idle on the backlashed rpm (fixing a 30 Hz flicker at the limiter), quieter bloom, no bloom on the edge light (fixing spill outside the envelope), less key light on the gear, a paler pool centre, the rpm readout's fixed zeros in static ink. Commit `cce9c3bb` (not yet compiled).

### 2026-11-29 · Paused; cloud assets
Paused by the coordinator (relaying TJX's "Pace, 3 at once"). The cloud asset build had already made the ComfyUI dusk panorama and the six Blender cube faces; it was cancelled during the resample to octahedral. `cloud down` deleted the pod after 13 minutes, about $0.20. `studio_env.png` stays untracked.

### 2026-11-30 · Fixes compile; paused again
Resumed about 01:04 UTC. Commit `96b773bd` merges `origin/main` (the shared logo-zone fix); commit `9a963ab1`: the fixes compile and the 13 unit tests pass. Release builds of `preview-export`, `asset-forge` and `visual-review` made on `E:`. The asset rerun was stopped mid-resample when the coordinator relayed TJX's "Back to 3". Commit `feae249e`: the handover's work log. Commit `34fa3c4c` merges `origin/main`; branch head `34fa3c4c`.

### 2026-11-30 · TJX in the thread, on capacity
After that pause (the transcript gives no time for it, so the date is the pause's) TJX wrote in the thread: "i did say open 1 or two more gpu lanes and pods and maybe have penpot on there also with its assets and build on there with its huge storage". The thread started a separate session for it, which found the pool of five pods already on `main` and advised against builds and Penpot on a pod; it changed nothing on this branch.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` on the crop of 2026-11-29: the petals read as flat blue discs with scratch rings, not clear sapphire, and turn muddy where they overlap; the petals do not show the gear without reading the numeral; speed and rpm are bare text, and the G bead is small and far left. The audit also names VisionPetals among the concept dashes that share one skeleton (gear lens in the middle, plain speed on the right, small beads above, a wordmark below).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX (2026-12-01): "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Copied to `D:\FH6\dashes\vision_petals\`: `main`'s `README.md`, `RESEARCH.md` and `spec.md` (`research\`); the branch's `HANDOVER.md`, `README.md`, `RESEARCH.md` and `spec.md` (`research\branch-vision_petals\`); the asset-forge outputs (`masters\asset-forge-vision_petals\`), the untracked `studio_env.png` (`masters\runtime-branch-vision_petals\`) and a `prebuild-worktree\` folder (`masters\`); the first-build renders (`renders\VisionPetals\`); `main`'s four scaffold goldens (`renders\goldens-main\`); and `E:\fh6-scratch\vision_petals` (board exports into `boards\scratch-vision_petals\`, scratch scripts into `renders\scratch-vision_petals\`).

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\vision_petals\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\vision_petals\research\references\`, and everything else to `D:\FH6\dashes\vision_petals\masters\google-drive\`. On Drive the folder held: `comfyui`, `dusk_plate_master.png`, `hero_prebuild_vision_petals_anodised_petal_rail`, `prebuild`, `prebuild_vision_petals_studio_env`, `references`, `studio_nx.exr`, `studio_ny.exr`, `studio_nz.exr`, `studio_px.exr`, `studio_py.exr`, `studio_pz.exr`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Boards v3 and v3.1; R0 yes; the board in code
Resumed by Orchestrator · Abstract. Board v3 dropped the bead row and made the flower and the ring round it the rev instrument; R0 was no with seven findings. Board v3.1 answered them (one ring scale bent by every petal, the corolla, the speed under its own dome, a bubble level for G) and R0 was yes. Commit `e392a0c3` puts it in code: petals R 110, core 70, corolla r 234. Dusk plate v4 (seed 51203) and the studio were made on the local card; five rounds of a Cycles render of clear sapphire domes are the optics evidence.

### 2026-12-22 · First render of v3.1: black dashes where petals overlap
GPU 0.250, 0.333, 0.472 and 0.424 ms per state. At 1:1 the 1000 rpm rings broke into black dashes wherever petals overlapped: all pieces of one glass layer share the backdrop of the layer's start, so a thin line under k petals was taken away k times and given back beside itself. Commit `83cfb422` fixed the speed that showed one digit and the plate's caps.

### 2026-12-22 · Lead · Design's rulings 68 and 69; board v3.2
Ruling 68: the studio passes the look check once both light strips end softly. Ruling 69: the limiter's lit phase is white-hot, one crown piece of about 8 degrees and at most 42 px; the broken ring stays violet and steady; the gear's pulse goes. Board v3.2 draws ruling 69 (stage sheet and state 03) and centres the gears in their cores.

### 2026-12-22 · Rings bent in the dash, the crown piece, soft strip ends
Commit `3b630388`: `lines.rs` bends each ring once through the petal on top and draws it as light inside the glass layer, within 0.6 px of the traced sight line. The crown piece reads `on_limiter` and the driver's limiter style; everything else the limiter changes reads `limiter_held` (PR 183), so an engine bouncing 3 to 8% at 8 Hz flashes only the crown piece. The recipe fades both strips out over the last 45% of each half.

### 2026-12-22 · Asset check withdraws its PASS on the dusk plate
Line A12: the sky is mottled where the 1024 px base has a smooth gradient. The cause is asset-forge's masked seam pass (PR 194), not this recipe. The plate and the studio are made again once PR 194 is on `main`; until then the code goes on with the current map.

### 2026-12-27 · Speed pieces and signed cockpit controls

On `codex/qualify-vision-petals-7b2a3ed1` from `7b2a3ed1`, `cargo test --config profile.test.package.fh6-clusters.codegen-units=219 -p fh6-clusters --locked --offline --lib vision_petals` passed all 29. The independently reviewed test-only study (SHA-256 prefix `94447f6b`) compares speed pieces with literal glyphs for five readings in MPH and KM/H. It leaves the runtime and art intact.

The signed 4K CPU reference set (manifest `0e2fde98`, exporter `b15b87d8`) shows 118 mph in cruise and 152 at the limiter. The old 88 case remains a separate regression control. The two units MPH and G miss the glance threshold. The idle speed and G keys reach 1.0. Beyond the envelope plus 40 px, held shift has 13,632 nonzero RGB pixels and held limiter 10,816. The two supplied limiter crowns are both lit. No N7 claim follows from that pair.

The seven re-exported v3.2 sheets support a check of N5. N6 already has bounce coverage. Keep the original v3.1 flower and v3.2 limiter rulings, N1’s separate uncoated lenses, the A12 withdrawal, and the outstanding findings of closed issue 111 under issue 290. No new board, asset pass or visual acceptance.

### 2026-12-27 · N7 opposite phases on the signed control

The same `7b2a3ed1` exporter (`b15b87d8`) on CPU llvmpipe with the white pearl logo produced both 4K sets (manifest prefixes `0e2fde98` and `aa5a1e0b`). The second run added `--frames 63` to the cluster stills with layers. At 8,680 of 8,700 rpm in fifth the held crown switched from median Y 1.0 to 0.0183. The two first-run limiter views had both shown the bright phase.

The full-frame RGB difference above 12 of 255 spans 40 × 24 on black, with 17 pixels below the original probe. A second changed strip lies at the top of the petal. In the cockpit the strip spans 44 × 3 px and the entire change spans 44 × 26. Keep N7 open under issue 290. The rule is one changing piece at most 42 px including its glow. Do not crop away the second region. No source, art or threshold changed for this comparison.
