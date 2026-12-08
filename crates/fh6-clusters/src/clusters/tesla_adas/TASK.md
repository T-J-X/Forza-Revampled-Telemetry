# TeslaAdas: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ✅ done by the Done rule (rebuild PR #7 and telemetry rework PR #33, both merged 2026-11-28). Merged is not proof that TJX accepted it: no TJX verdict on its look is recorded, and the design sign-off board thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: `RESEARCH.md` (changes A to Q), Penpot page `07 · TeslaAdas` with eight boards (not showing the rework's states), the ComfyUI tunnel plate and the Blender ego, parked and traffic images, `mod.rs` and `scene.rs`, eight goldens (made on the card), `HANDOVER.md` with the closing review, V1 to V26 and the six-lead panel of the telemetry rework.
- No open branch or thread for this dash on 2026-12-01.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section TeslaAdas (4K crop, mid cruise): items 1 to 4 below; GPU p50 0.317 ms, p99 0.324 ms.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Rebuild the car models to the FSD view's standard
The audit sees an untextured white box with striped glass and toy-like traffic, "nothing like the FSD view's shaded models"; the cold reviewer saw a matte, clay-like ego and a toy kei box. Model the ego and traffic in Blender with real detail, paint and glass that read at full frame, against R3 and Tesla's 2026.14 car model (`RESEARCH.md` row 15).
- Done when: a full-frame cockpit render and a 3x macro crop show paint, glass, lamps and wheels as rendered objects (V17, V18 yes), and the cold reviewer no longer calls them toys.
- Done: no

### 2. Give the road a surface, a horizon and depth
The audit sees a black road with white dashes and no lane surface, horizon or depth cue. Keep it a dim pool of light (the direction check's fix for the grey slab) but add surface and a horizon cue, judged on `<state>_cockpit.png`.
- Done when: the cockpit composite shows a road surface and a horizon with no rectangle edge (`stretch`) and the speed still passes the blur gate over the ground.
- Done: no

### 3. Fix the shift-pill row's dark middle
The audit reads the dark middle of the grey pill row as a fault; the cold reviewer found lit and unlit pills hard to tell apart; the panel found the strobe can open dark and its off phase equals idle. Draw the change on the board first; shared request 7 (`common::Strobe::LIMITER` opening on its on phase, a dim limiter tint in the off half) fixes the strobe part for every dash.
- Done when: in the squint view idle, the rev pre-fill, each stage and both strobe phases differ, and frames 27 to 29 at the limiter are lit.
- Done: no

### 4. Decide the Japanese labels with TJX's words in view
The audit says Japanese labels beside English ones "have no reason on this dash". They exist because TJX asked: "make it japan inspired as we are in horizon 6" (2026-11-28). Keep them unless TJX says otherwise; put the audit finding and TJX's request side by side in the sign-off issue so TJX can decide.
- Done when: the sign-off issue records TJX's answer, or the labels stay with the reason written in the handover.
- Done: no

### 5. Close the panel's pre-existing findings
From `HANDOVER.md` "Review panel": the car outshines the speed at idle and the strip at redline (line 22, V10); light escapes the envelope in redline and drift (line 24); hood R · N · D at 4.3:1; traffic sprites upscaled 1.4x at run time and 8-bit masters (line 33); `tunnel_lights.png` ships unused; the `ASSETS.md` rows lack licence and master columns; the product page's lede is empty.
- Done when: each is fixed or reported again in the rework's handover with its reason.
- Done: no

### 6. Put the telemetry rework's states on the board and in review
No board, cold reviewer, blind read or blurred comparison exists for the driving line, brake cue, kerb, puddle, grip and lap timer states, and `preview-export` has no state for them.
- Done when: the Penpot page shows them, and the review covers them on cockpit composites.
- Done: no

### 7. Confirm the Data Out fields at real-game check C
`LINE_SIGN`, `BRAKE_CUE_SIGN`, `LINE_FULL_M`, the time units and what the race fields read in free roam are unverified; the new fields are not in the golden packets (closing line 2 no). Run the card GPU A/B with every feature forced on (hood drift had 0.066 ms of margin).
- Done when: each constant is confirmed or changed from a real capture, and the card figure with the features on is under 0.5 ms.
- Done: no

### 8. Remake the goldens on lavapipe in WSL
The eight goldens were made on the card (`goldens_v4`). DESIGN_BAR §5.5 and [docs/goldens.md](../../../../../docs/goldens.md) now give goldens to lavapipe in WSL only.
- Done when: the goldens are written on lavapipe in WSL and pass twice in a row without rewriting.
- Done: no

### 9. Answer V13 again
The cold reviewer could not name Tesla in either run. After the car and road rework, run the cold reviewer once with the logo masked in every frame (the first run's glance frames were not masked).
- Done when: the rework's `## Visual review` has a fresh V13 answer.
- Done: no

### 10. Rework the dash through the remaining steps
Steps 2 to 10 of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) on a `claude/rework-*` branch: board first, ComfyUI then Blender, direction check, verify (both views, parked and dimmed bench), product page, handover, closing review, a new six-lead panel, rule 16 merge.
- Done when: the Done rule holds on `origin/main` with the rework's handover sections and `MERGED TeslaAdas` is posted.
- Done: no
