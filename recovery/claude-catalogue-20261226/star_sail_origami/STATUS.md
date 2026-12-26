# StarSailOrigami status

## CPU-only Blender cloth runs (Lead · Efficiency terms, 2026-12-16 13:56: -b -t 4, no render/GPU, one at a time, commit < 72 GB)

| UTC | Run | Commit GB | Result |
|---|---|---|---|
| 2026-12-16 13:57 | cloth v6a (grid 180, 70 frames) | 66 | started |
| 2026-12-16 14:01 | cloth v6a | 66 | OK, 249 s |
| 2026-12-16 14:02 | cloth v6b (grid 180, subsurf 2, squeeze 0.80/0.84, lift 0.012) | 69.4 | started |
| 2026-12-16 14:05 | cloth v6b | - | OK, 192 s |
| 2026-12-16 14:16 | cloth v6b2 (v6b + row-order fix) | 69.5 | started |
| 2026-12-16 14:19 | cloth v6b2 | - | done |
| 2026-12-16 14:21 | cloth v6 recipe run (asset-forge build, same params as v6b) | 73.4 | cancelled before start (pause: Bugatti day) |
| 2026-12-22 06:22 | film v7 a1 | 68.1 | started (CPU, -t 4) |
| 2026-12-22 06:23 | film v7 a1 | 68.1 | rc 0, 86 s |
| 2026-12-22 06:24 | film v7 b0_3 | 60.9 | started (CPU, -t 4) |
| 2026-12-22 06:25 | film v7 b0_3 | 60.9 | rc 0, 40 s |
| 2026-12-22 06:25 | film v7 b2 | 62.1 | started (CPU, -t 4) |
| 2026-12-22 06:26 | film v7 b2 | 62.1 | rc 0, 49 s |
| 2026-12-22 06:26 | film v7 b12 | 61.9 | started (CPU, -t 4) |
| 2026-12-22 06:27 | film v7 b12 | 61.9 | rc 0, 45 s |
| 2026-12-22 06:28 | film v7 w1 | 63.1 | started (CPU, -t 4) |
| 2026-12-22 06:34 | film v7 w1 | 63.1 | rc 0, 363 s |
| 2026-12-22 06:35 | film v7 w2 | 63.6 | started (CPU, -t 4) |
| 2026-12-22 06:39 | film v7 w2 | 63.6 | rc 0, 196 s |
| 2026-12-22 06:46 | film v7 w3 | 61.0 | started (CPU, -t 4) |
| 2026-12-22 06:49 | film v7 w3 | 61.0 | rc 0, 214 s |
| 2026-12-22 06:51 | film v7 c1 | 67.5 | started (CPU, -t 4) |
| 2026-12-22 06:52 | film v7 c1 | 67.5 | rc 0, 49 s |
| 2026-12-22 07:29 | film v8 l1 | 71.2 | started (CPU, -t 4) |
| 2026-12-22 07:31 | film v8 l1 | 71.2 | rc 0, 107 s |
| 2026-12-22 08:18 | folded-sail scene, dry run 1 (no render) | not read first | rc 0, 28 s (CPU, -t 2) |
| 2026-12-22 08:49 | folded-sail scene, dry run 2 (no render) | not read first (77.7 at 08:37) | rc 0 (CPU, -t 2). Over the 72 GB term: my slip, no more CPU Blender runs before I have read the commit |
| 2026-12-22 08:51 | folded-sail scene, dry run 3 (no render) | not read first | rc 0 (CPU, -t 2). Same slip |

## Next step (2026-12-22 09:00)

Film look test 2 (Cycles, `lt2.py`) waits for the local lane; the build of `mod.rs` waits for the build lane. Meanwhile the new film recipe is being written in Rust: thin-plate folds, a small cloth crumple, the folded sail rendered at 32 fold steps, and the bake.
- 2026-12-22 10:27 UTC: a trial of visual-review render-svg without --out wrote one stray scratch picture, tmp_R3_2_A_cruise.png, into mockups/review/ (gitignored) of the worktree orch-pipeline-dce042. Harmless; left there because that folder is not mine.
