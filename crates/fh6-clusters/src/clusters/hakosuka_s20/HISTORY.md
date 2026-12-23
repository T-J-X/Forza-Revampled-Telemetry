# HakosukaS20: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut added the dash as one of 24 new scaffold modules: catalog row 64, Retro category, Classic Analog family, target `inspired`, cockpit. TJX asked for Skyline twists the same day: "some retro and some modern" (CATALOG brief). Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-build kit
Kit made: `worn_steering_wood` (ComfyUI, seed 480002), `tube_ring_420`, `small_dial_ring_150`, `jewel_lamp_28_off`, `jewel_lamp_28_on`, `crackle_black_paint`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3) and `ecc75e5e` (batch 3b), made on the branch `claude/project-thread-ib67x9` (PR #18), whose history is in `main`; [manifest.json](../../../../../assets/clusters/hakosuka_s20/prebuild/manifest.json).

### 2026-11-28 · TJX's Retro wish
At 10:53 and 10:55, on the `SkylineR34Mfd` research, TJX set the bar for every Retro dash (CATALOG, "Retro"): "Yes these old school ones that look realistic is what I'm looking for", "Retro", and "Yes and you can change for example needle color etc".

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the KPGC10 and PGC10 binnacles from Nissan, Supercar Nostalgia, auction lots and an owner blog; the period hardware look; the proposed OSD keys; the tell-tale and drum mechanisms; corrections (7,500 rpm redline, padded PVC not crackle paint, four small dials, fuel decoded). Drive references folder with `SOURCES.md`. Evidence: commit `af2f8b84`.

### 2026-11-28 · Catalog brief swept with the pre-research
The catalog brief gained its "Checked by pre-research" line; [spec.md](spec.md) still holds the older text. Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash. It records TJX's verdict on `PorscheAnalog`, the Retro lead dash and family pattern-setter: "amater hour".

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\hakosuka_s20\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\hakosuka_s20\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\hakosuka_s20\research\references\`, and everything else to `D:\FH6\dashes\hakosuka_s20\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_hakosuka_s20_jewel_lamp_28_off`, `hero_prebuild_hakosuka_s20_jewel_lamp_28_on`, `hero_prebuild_hakosuka_s20_small_dial_ring_150`, `hero_prebuild_hakosuka_s20_tube_ring_420`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Own chat, recipe and parts v1 to v3
The dash got its own build chat. TJX's go for the parked dashes, passed on by orch-retro (`orchestrators\mail\HakosukaS20.md`): "thats fine we might aswell spank alot out" (07:47 UTC) and "yeah get em ready" (08:27 UTC). Recipe `tools/asset-forge/src/recipes/hakosuka_s20.rs`: v1 `0f2e9cb6` (gear bay 0.31 and odometer bezel 0.43 static p95, over the cap), v2 `2333dbbb` (ComfyUI grains, darker bezels), `c7b36ef7` (highlights of the still parts under 0.35), `b7044627` (hoods as on `ref_13`), v3 `ac1769bc` (every still part at 0.125 or less). The PVC grain of v2 showed blobs and bands at 1:1 and was drawn again with seed 4812. Lead · Design sent v3 back at 10:40 UTC: the hoods read as flat grey discs, and the row of ten jewels breaks RL1. Evidence: `renders\2026-12-16_blender_v1` to `_v3`.

### 2026-12-16 · Board r5 passed R0
Deep tubes (mouth 248, face 172, throat 62), the row of jewels gone, the limiter as the lit red zone, a warm gear window and one jewel. Held at 10:49 UTC for two faults: the strobe's glow lit the red zone (RL13), and no frame showed the shift (RL4). Both fixed, passed at 10:52 UTC. Evidence: `boards\r5\`, `boards\r5_review_orch-reviewers\FINDINGS.md`.

### 2026-12-16 · Parts at r5 sizes, branch pushed
The first render at r5 sizes had a straight throat that read as a flat band: from straight above, a straight cone mirrors only light from below the horizon (`3e1a737a`). Branch pushed, draft PR 173 (16:32 UTC). Rendered again with a curved throat at 17:57 UTC.

### 2026-12-22 · Curved throat checked, `main` merged, the dash rests
The curved throat carries soft reflections that move between the two lights; static p95 0.036, peak 0.342 on both keys (`renders\2026-12-16_blender_r5c\`). It still lacks the pebbles, the mirrored cone and the broken ring of `ref_13`, so it was committed (`a4023cc9`) and not sent to Asset check: Lead · Design ruled the same day that board r6 comes before new plates (no. 179). Found on the way: both ComfyUI grains fail the new `tile-vet`, because the recipe's `img::make_seamless` copies the centre to the edges, and the PVC's mapping lets the edge of the picture run through the middle of every hood. `origin/main` merged without a conflict (`505aeaa1`). The dash is not one of the eight at work this week (`orchestrators\BRIEFING.md`, section 1).

### 2026-12-22 · GitHub's check, and the way to `main`
Run 51152872969 on `d017c5b6`: every test and every build green, `lint` red on the formatting of two recipes of other dashes that came with orch-retro's shared commits. Taking those 39 files off in a commit, as the desk had first advised, would have cost the sibling branches files without a conflict. orch-retro and ZNismoSport found the same within minutes; simulated here on the real branches in both orders, a fresh branch from `origin/main` with only the dash's own paths costs nobody anything. orch-retro withdrew "keep the 32 commits" at 19:52 UTC, and the way is in TASK.md, item 6.

### 2026-12-22 · Board r6
TJX, in this dash's chat about 20:05 UTC: "start board r6 now". Drawn from the car's measures (RESEARCH.md 11.9) in twelve states, with a generator of its own; pictures, notes, checks and sources in `D:\FH6\dashes\hakosuka_s20\boards\r6\`, on the Penpot page beside r5. New against r5: the car's own figures, traced from `ref_20` and hung by their edge; ticks through the band; the pointer with its tail; both counter wells; the black cone with the mirrored print and a broken bright ring; the small gauges with their raised plate; the mph face and the doubled ones; the logo. The print stands at 0.45, because at the cap no figure passes the glance.

One fresh reader read all eight gears right and found the shift easy to miss, and at 20:51 UTC the limiter rule for the gear changed (RL20: a steady sign of its own, and the gear does not go darker). So the shift now lights both ends of the gear slot, and on the limiter a line runs round the gear. Every printed zone passes the glance in all eight states; one lamp of 28 px strobes; the shift is the brightest. Beside TJX's film the board is not as real: the metal, the sheet and the vinyl are the Blender round's work. Request for R0: `D:\FH6\orchestrators\reviewers\requests\20261222-2140_HakosukaS20_board_r6_R0.md`.

### 2026-12-22 · Board r6 passed R0, first 3D scene
Lead · Design at 21:55 UTC: six times yes. At 22:02 orch-retro named seven points outside the six questions, and at 22:07 Lead · Design allowed the three that change a size: pointers 8 and 5.6 px wide, counters 17.9 and 19.6 px high as live figures. TJX typed "Yeah" about 22:00 UTC to the Blender round as the next step. The film library of Tools · Blender (`claude/tools-blender-film`, `475e0050`) was merged into this branch, with one conflict in the usage line of `main.rs`, and the six dials, the slot, the counters and the print were written as one scene at their real heights (`tools/asset-forge/src/recipes/hakosuka_s20/scene.rs`).

While the first look test waited for the card, the lamps went into the scene in three light groups, and the dash's five models into its folder: scales and faces, counter wheels, gear drum, pointers, lamps, with 34 tests. The pointers are PaganiHorologerie's newest ones (`be09eb18`), which hold through a hard bounce off the limiter. The board was drawn once more with the sizes of 22:07, a 10, a car to 12,400 rpm and TJX's own logo (`boards\r6\after_pass\`); the trip counter needed 0.7 px more stroke to reach 4.5:1 on the limiter.

### 2026-12-23 · First look test: real shadows, but no gleam and no body
Drawn 23:56 to 23:58 UTC on 2026-12-22 (`renders\2026-12-22_look-1\`). Beside the film the answer was no. What worked: the hood's shadow, the figures mirrored upside down in the black cone, the figure on its drum. What did not: at the film's exposure the black cabin came out at a tenth of its light (lit part median 0.004 against 0.034), and lifted eight times it showed a broad grey vinyl ring as bright below as above, white specks in its grain, pointers like flat paper and grey discs for hubs. The gate refused the glass as black, and the job stopped there, before the lamps.
Changed for the second test: a light of the dash's own (the exposure three and a half stops up, a key 2.2 times as wide at the same power, so that the sheets get as much light and the metal mirrors a lamp less bright, and big soft lights on the key's side only); a steep dark throat and a lip that is one padded roll; pointers with two flanks and a ridge; domed hubs; half-round rings; and cover glasses that are slightly domed, so that they mirror one window as a crescent over the cone instead of an even veil. Settled on the processor with the new `--sketch` of Tools · Blender (merged from `a7bc975c`), while the test waited its turn.

### 2026-12-23 · Second look test: bodies, but vinyl like stone
Drawn 00:28 to 00:32 UTC (`renders\2026-12-23_look-2\`). Beside the film still a no, though much nearer: lit part median 0.021 against 0.034, p95 0.17 to 0.21 against 0.26. Good: the pointers with their ridge and shadow, the hubs, the figures mirrored in the cones, a lip 7 to 9 times and a ring 7 to 15 times brighter on the lamp's side. Not good: the vinyl read as black stone, for each pebble of 5.6 px caught the lamp as a white speck (beside the photo at the same size: `vinyl_photo_beside_ours_4x.png`); the sheets were an even mid grey, twice as light as the sketch had said; the gleam in the glass was a hard grey sticker. The lamps came out empty, because `hero-scene` leaves the light pass out unless it is asked for (`--set passes.emission=true`).
Changed for the third test: a grain of the recipe's own at the photo's size, a darker and duller sheet, the key as a tall window, and a window in the glass that fades. A soft sky from 60 degrees was tried first; a short calculation of what sheet, lip and shade return, which gives look test 2 back within a third, showed that it would have washed the hood's shadow out, before the test had its turn on the card.

### 2026-12-23 · The recipe draws the final layers
Written while the third look test waited for the card, so that the full round can start on Lead · Design's yes: eight layers of the one scene, each lit as it stands in the car, with no tick, figure or name in any of them. A new test holds that, and found the pointers still in the lamps' layer. Read over once more, the glass had a fault of its own: the light swing turns a rig's first lamp to each angle, and the first of the window's 24 strips is its lower end, so the gleam would have stood 52 degrees off on the second and third key. It now turns round its middle, with a test. The N of the gear drum was missing in the figures; it is board r6's.

### 2026-12-23 · The car's figures as a font, and the live print
The kit fills outlines but no holes, so the 16 traced figures and letters became a small TrueType file that the recipe writes itself; a test reads it back and compares ink, height and spacing with the traces. With it the dash draws what changes with the car: ticks, bands, scales, words, the small dials, the gear on its drum and both counters, at board r6's sizes and levels. A test draws all of it on wgpu's no-op backend, without the card: every print stays on its sheet, every turning figure ends at its window, for four engines, both units and the doubled faces. Nothing was looked at on a render yet; that waits for the plates.
