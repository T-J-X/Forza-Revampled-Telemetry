# AmgMbuxSuperscreen: history

This log is append-only, dated and oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry. Dates are the commit dates `git log` prints and the times the handover records (UTC).

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
Commit `33dcc78a` (Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness). A 23 Nov superscreen concept from before the 27 Nov rules is the handover's "before" render (`git show a4c3496:docs/handover-shots/cluster-amg_mbux_superscreen-02_mid_cruise.png`, copied to `docs/handover-shots/cluster-amg_mbux_superscreen-before_02_mid_cruise.png`); tjx-verdicts.md lists the 2026-11-23 MBUX cluster as rejected ("looks nothing like MBUX").

### 2026-11-28 · Code re-cut
Commit `2d1f114a`: 72 dashes in 9 categories. The catalog makes this dash build #8, catalog row 4, Supercar, `recreation`, Modern Digital 2027, cockpit; CATALOG's "The five AMG dashes" says it starts first and writes the `Shared AMG MBUX notes`.

### 2026-11-28 · Thread "Build AmgMbuxSuperscreen dash" starts; first build (v1)
Branch `claude/project-thread-aig4a0`, PR #17. Commit `b26ed766` (first build of the W214 Sporty driver display): a black display unit with a bezel and the gear in the disc, made before its Penpot board. TJX, 07:07: "i feel this doesnt lock it in properly id can be outside of a slab btw it needs to be what mbux is but better this applies to all mbux"; 07:08: "never ever dont we always make in penpot first then code ?" (HANDOVER "History"). Recipe `a06cd23e`; Blender 5.3 fix `144bd522`; `85e713ca` corrects the board claim (no board yet) and writes frozen direction-check expectations.

### 2026-11-28 · Board v2 and its plates
Board v2 (no slab) and its Blender plates (`5c137aaf`, cloud plates `41c06262`). TJX, 07:41: "It looks nothing like how it should".

### 2026-11-28 · Board v3
Board v3 measured from `w214_sport_full.jpg` and `w214_sport_tunnel.jpg`, imported into Penpot ("v3 · <state>", 07:55); plates `0a1f3395`, code `881a1267`. Frozen expectations for v3 written about 08:10 UTC (HANDOVER). TJX, 08:17 to 08:19: "Okay so its still not 100% the same is it", "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter", "So many ideas you had when researching why am I doing this". The same day TJX chose "Red, like the real display" on a decision card (the `amgMbux` palette, `docs/PROGRESS.md` decision log).

### 2026-11-28 · Board v4, the sky tunnel
Penpot boards "v4 · <state>" (08:40); cloud plates `d22a3f56` and `3b8792cf` (SDXL dusk sky, twelve ring ribs, road); code `711db532`. Frozen expectations for v4 at 08:57 UTC. TJX on the first v4 render, 08:55: "It's so close to perfect". `ac97ab83` moves the limiter strobe to the 4 px horizon line. tjx-verdicts.md records board v4 as "Loved".

### 2026-11-28 · Research round v5: weather and the road logo
TJX, 09:07: "The animated clouds should match the ingame weather so also rain would be cool as fuck or that I can turn on" and "And have the logo on the road"; 09:16: "Just don't lose the clouds they look sick and will animate nice", and withdrawing the crescent-mesh limiter: "Actually no the portal is fine for that". Research commits `fe81ed2f`, `3a0be16c`, `3da5cfab`, `02bcd83b`, `e9f25fbb`, `e873a2cb`, `b18248bf`, `9c7eed48`, `c075b595` (rain physics, wet-road Fresnel, puddle flags, road logo perspective, real-game check list at 11:45). Frozen expectations for v5 at 12:12 UTC (`19c2d45a`), `1ee4a79e`. Pre-build kit batch 3 (`e59abb14`, `ecc75e5e`): `rain_streaks`, `water_beads`, `wet_asphalt_2048`. Weather maths (`f1da4614`, 9 tests), the opt-in `05_rain_cruise` review state in shared `review.rs` and preview-export (`d7400419`, LF fix `49784d9f`), merge of `origin/main` (`35daee68`, `a54b8142`). Board v5 SVGs went to Drive, not into Penpot.

### 2026-11-29 · Round v6, "MBUX 1:1, but better"
TJX on the v4/v5 render and boards: "this looks like the temu version", "speak to your orchestrator design review over and over until even beter than mercedes", "the tunnel could be the rev limiter like the road starting to glow etc and justvery clean beating mbux", "just looks so shit mbus 1 to 1 but beter man", "just olock in in penpot" (HANDOVER "History", RESEARCH "Round v6"). Research `f4a3d532` (the GLC Sport reference at 1400 rpm, design review round 1, the v6 light prototype, the GPU cost probe). Rain field `481b8a51` (6 tests). Board v6 in Penpot ("v6 · <state>", five boards); light plates computed in asset-forge and the draw rebuilt on them (`16439ffb`); Blender tunnel hardware re-rendered on the cloud lane (`2f5be787`, `e00eb878`); design rounds 4 and 5 fixes (`c9245e66`, `7c52118d`, `53642ee0`, `e971f8b6`).

### 2026-11-29 to 2026-11-30 · Design rounds 5 to 11 in place of a direction check
Rounds with the `hmi-design-director` seat (hat 3B) and, in round 5, the cold reader; round sheets `E:\fh6-scratch\amg-assets\rounds\v6_round6_sheet.png` to `v6_round11_sheet.png`. TJX's choices: "Keep refining" (round 6), "Crescent depth pass" (round 7), "Keep refining" (round 8), "Go to merge" (round 11). Commits `42dc1ee0` (round 6), `d185cd33` (round 7), `ca2b6801` and `0ce2edfe` (round 8), `ca639d3d` (round 9), `f93ddd72` (round 10), `78c21966` (speed weight, clippy). No `DIRECTION CHECK` decision with DC answers was recorded (closing line 35); the handover records "go" from TJX's "Go to merge".

### 2026-11-30 · Closing review
`9ad7f608`: the handover draft (closing checklist, V1 to V26, review findings, live bench), frozen expectations at 10:48 UTC, one cold reviewer (seed 3011): it read the crescents first, named no maker ("don't know") and saw no shift light on 8 of 8 frames. Fixes from it (gear strip off after an upshift, tube clip, named light constants). GPU sequence p50 0.406, p99 0.434 ms. TJX on the tunnel shared with VisionSpatialGlass: "Keep both tunnels" (HANDOVER DGM11).

### 2026-11-30 · Six-lead review panel
On head `9ad7f60`: `hmi-design-director` (3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`; the checker (`review-panel-checker`) stopped on the weekly usage limit and was resumed with the same brief on 1 Dec. 45 items: 38 confirmed, 5 confirmed in part, 1 not confirmed, 1 the checker's own (HANDOVER "Review panel"). Fixes `9d35805f` (user font, snap after a gap, gear strip timing, the `M` only in forward gears, RESEARCH sources) and `4b77a704` (OOP11: crescents, G dot, strip halo and lens through `bezel::level_alpha`). Reported, not fixed: crescents lead the glance, no limiter mark or shift symbol, flat road and Engine data dial, no Penpot pass for rounds 6 to 11, v6 Blender masters not on Drive, no gear 10 or `update()` test.

### 2026-11-30 · Cloud spend
`asset-forge cloud spend` (30 Nov): this dash 3 sessions, 13 min 23 s, $0.199; the shared session "Pre-build 4K assets + AmgMbuxSuperscreen" 52 min 30 s, $0.779; the lane total $11.46 of $50 (HANDOVER "Live bench").

### 2026-12-01 · Live bench, goldens, merge gate
Live bench at `4b77a70` (14:30 UTC): CPU per frame p50 0.776 ms against the scaffold's 0.643, own share 0.133 ms; parked 0.025 ms. Goldens written on WSL lavapipe at 15:00 UTC, checked twice, a second write byte-identical (`40fb1fb4`). Merge gate on `40fb1fb4`: check, clippy, fmt and `cargo test --workspace` green (`421334e3` adds the output). `REVIEW PANEL AmgMbuxSuperscreen` and `READY FOR MERGE AmgMbuxSuperscreen · PR #17 · head 421334e3` posted.

### 2026-12-01 · Merged
`MERGED AmgMbuxSuperscreen · 421334e3` (fast-forward of `main`, PR #17 merged, branch deleted by GitHub). Coordinator commits on `main`: `9ab2155a` (catalog status ✅, matrix count), `fbf3df90` (the Modern Digital family allows red structure in the AMG dashes), `5fbe5a14` (asset ledgers). The thread sent the coordinator five shared-file items (host CPU p99, the family spec's AMG exception, CLUSTER_PROMPT's goldens line, the unrecorded shared-code change to `review.rs` and preview-export, the ledgers).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` (the "Quality audit" session, after TJX's "Seriously make sure all threads are correct alot of work looks like shit"): the road a flat grey wedge with the logo under "rpm", the gear alone at the bottom right, the scales faint behind the strong crescents; GPU p50 0.404, p99 0.434 ms. The design sign-off board plans a rework of every built dash on a `claude/rework-*` branch; this dash is merged, not accepted.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive" (TJX, 2026-12-01: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"). Copied to `D:\FH6\dashes\amg_mbux_superscreen\`: the worktree `%USERPROFILE%\Documents\fh6-worktrees\amg-assets` (module folder, assets, mockups) and `E:\fh6-scratch\amg-assets` (mockups, rounds), sorted into `research\`, `masters\`, `renders\` and `review\`; `boards\` is empty.
