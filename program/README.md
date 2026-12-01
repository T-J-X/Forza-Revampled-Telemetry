# FH6 WheelDash v2: build program

Every phase runs in its own chat and git worktree, started from `program/phases/<phase>/MASTER_PROMPT.md`. Since 2026-12-01 orchestrator chats run the program, and [`orchestrators/README.md`](orchestrators/README.md) says who owns what (AGENTS.md rule 18):
1. The master orchestrator starts a phase once its dependencies are merged, and checks its handover.
2. The queue orchestrator starts and resumes the dash threads.
3. Every thread merges its own finished work into `main` and pushes to `origin` as TJX (AGENTS.md rule 16).
4. The master starts whatever is unblocked.

## Roadmap

| Phase | Name | Depends on | Runs alongside | Effort | Status |
|---|---|---|---|---|---|
| 1 | Clean Rust repo | none | none | n/a | ✅ done |
| 2 | Program kit (this folder) | 1 | none | n/a | ✅ done |
| 3 | Design system & art direction | 2 | 4 | xhigh | ✅ merged 2026-11-22 |
| 4 | Engine: a working exe | 2 | 3 | xhigh | ✅ merged 2026-11-21 |
| 5 | GPU render kit (wgpu) | 4 | 3, 6 | xhigh | ✅ merged 2026-11-22 |
| 6 | Assets, logos & fonts | 3 | 5 | high | ✅ merged 2026-11-22 |
| 7 | Cluster factory: setup chat, then one chat per cluster | 3, 5, 6 | 8, 9 | setup high; pattern-setters (★) high; every cluster high (Opus 5.5 only; TJX raised the others from medium on 2026-11-23) | ◐ setup merged 2026-11-23; cluster chats running |
| 8 | Cockpit fit: dash blocker, camera, seat, FOV | 4, 5 | 7, 9 | high | ✅ merged 2026-11-22 |
| 9 | Liquid Glass OSD | 5, 3 | 7, 8 | high | ✅ merged 2026-11-23 |
| 10 | Configurator (`index.html`) & release | 7 (pattern-setters at least), 8, 9 | the rest of 7 | high | ☐ |
| 11 | Showcase site on Vercel (optional) | 10 | none | medium | ☐ |

```
2 ─┬─> 3 ──────────┬─> 6 ─┐
   └─> 4 ─> 5 ─────┼──────┼─> 7 (setup, then cluster chats ×N, 3 running) ───┐
                   ├──────┴─> 9 ───────────────────────────────────────────────┼─> 10 ─> 11
                   └─> 8 ──────────────────────────────────────────────────────┘
```

## Protocol
1. **Start a phase** with a new chat (in a worktree) whose prompt is: *"You are the Phase N chat. Read `ONBOARDING.md`, then follow `program/phases/<phase>/MASTER_PROMPT.md` exactly."* Cluster chats get the extra lines that `program/phases/07-cluster-factory/CLUSTER_PROMPT.md` asks for, and an orchestrator is started with the line in [`orchestrators/README.md`](orchestrators/README.md).
2. **When a chat ends,** check its handover against the phase exit criteria:
   - `cargo check --workspace` and `cargo test --workspace` (known reds only, as listed in `docs/PROGRESS.md`)
   - the required artefacts exist
   - screenshots or golden renders are present for visual work
3. **If it passes:** the chat merges its own branch into `main` by AGENTS.md rule 16 (as TJX, no co-author trailer), and the master ticks the roadmap above. When the chat has done its last step and reports that its branch is still on GitHub, the GitHub orchestrator runs the checks in `docs/branch-cleanup.md` and passes TJX the delete link (AGENTS.md rule 17). At every merge it also runs `git ls-remote --heads origin` and asks the chat of each other branch that has no commit `main` lacks whether it has closed; a chat that does not answer counts as closed only when TJX says so.
4. **If it fails:** send the chat its concrete gaps and have it continue. After 2 failed rounds, triage like an incident (the `superpowers:systematic-debugging` skill; the `engineering` plugin is not enabled): record the cause in the handover, then re-scope or split the phase.
5. **Next:** start every phase whose dependencies are now merged. In the cluster factory up to twelve dashes hold a slot and at most three dash chats run at once (`CATALOG.md`, "The auto-chain"), and the queue orchestrator decides which dash starts next ([`orchestrators/QUEUE.md`](orchestrators/QUEUE.md)). They share the PC's card, the pods, the build lane and the Penpot writers, so their jobs take turns on each lane's lock (`SKILLS.md` section 5).
6. **If the chain stops by itself,** TJX types `continue` in the queue orchestrator's chat.

## Pre-approved (TJX, 2026-11-20)
- **Downloads:**
  - crates through cargo (wgpu, resvg and similar)
  - the `wasm32-unknown-unknown` target and `wasm-bindgen-cli`
  - OFL fonts from github.com/google/fonts
  - car logos from Wikimedia Commons and manufacturers' official press kits, shipped in the repo (TJX accepts the trademark risk)
  - CC0 textures from ambientCG and Poly Haven
  - ComfyUI models: SDXL base 1.0 (`stabilityai/stable-diffusion-xl-base-1.0`, about 6.9 GB) and 4x-UltraSharp (about 67 MB)
- **Git:** merging verified phase branches into `main` and pushing to `origin` (public: T-J-X/Forza-Revampled-Telemetry). A GitHub Release in Phase 10.
- **Never without TJX's GO:** copying to the game folder or mirrors, and editing live game files.

## Targets every phase protects
- **"0 ms" feel:**
  - No packet queue; telemetry reaches the screen on the next vsync, within 1 display frame.
  - Under 1 ms CPU per frame and under 0.5 ms GPU per cluster at 3840x2160.
  - The packet-to-present time is measured and logged.
- **Visibility:** hidden within 1 frame when `IsRaceOn == 0` (menus, pause) or when Forza isn't the foreground window.
- **OLED:** off pixels are `#000000` (transparent in the overlay). Never fill the whole screen.
- **Fonts:** a motorsport type default; users can add their own fonts.

## Reasoning effort (Opus)
The chat that starts a chat sets its effort (see the roadmap's Effort column). The rule: **xhigh** where a wrong call is expensive or the work sets the pattern for everything after it (design language, GPU engine, render kit, pattern-setter clusters); **high** for substantial work that follows an established pattern; **medium** for mostly mechanical or low-risk work (showcase site, simple fix-up rounds). A chat that is clearly struggling at its level gets raised one step on its retry round.
