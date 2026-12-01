# RetroCyber: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ✅ done by the Done rule (merged 2026-11-28, PR #9). Merged is not proof that TJX accepted it: no TJX verdict on its look is recorded, and the design sign-off board thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: `RESEARCH.md` (changes A to G), Penpot page `07 · RetroCyber` with eight state boards and motion notes (drawn after the code), a ComfyUI phosphor plate and graphite grain, a Blender surround per view, `mod.rs` with its unit tests, eight goldens, `HANDOVER.md` with the closing review and V1 to V26.
- Missing: a six-lead review panel (the dash merged before the rule; it is in `BEFORE_THE_PANEL`); the Retro rule's OSD colour key.
- No open branch or thread for this dash on 2026-12-01.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section RetroCyber (4K crop, mid cruise): items 1 to 4 below. The audit also notes the VFD look is convincing on the speed and the rev bar.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Bring the GPU time back under 0.5 ms
The audit measured p50 0.506 ms, p99 0.512 ms on `main` (limit 0.5). The handover had every state at 0.423 to 0.487 ms at `a1fd67c` on the same card; the audit does not say what grew. Find it with `preview-export` timings per state and view, and cut it (the handover names the costs: surround fills, the glass layer, mesh and scanlines).
- Done when: every state of both views, parked and dimmed included, is under 0.5 ms p50 and p99 on the card, recorded in the handover.
- Done: no

### 2. Make the unlit VFD segments read as hardware
The audit sees the unlit slip, power, boost and brake segments as near-invisible smudges. Keep the 7 % ghosts of the family spec but render the VFD packages so unlit segments read as dark phosphor behind the filter, not dirt.
- Done when: a 3x macro crop (AHP12) and the full-frame cockpit render show unlit segments as segments, and `static` stays at or under 0.20.
- Done: no

### 3. Rework the shift bracket so it does not read as a leftover
The audit reads the small upper rev block at 6 to 9 as a leftover; the closing cold reviewer found the strip small and crowded on the 7 and 8 (finding 2), and the closing cold look's premortem said "the shift pods looking added on". Draw the change on the board first.
- Done when: the closing cold reviewer reads the bracket as the shift light and the board shows the change before the code.
- Done: no

### 4. Resolve the white gear against the VFD colour set
The audit says the white gear digit breaks the VFD colour set. It is white on purpose: a magenta gear measured 6.3:1 in the blur gate, under the gear's 7:1 (`RESEARCH.md` change E). Find a phosphor colour from the A70's five tube colours (yellow, blue, red, green, orange) that reaches 7:1, or keep white and give the reason in the sign-off issue.
- Done when: the gear's colour is a period phosphor at 7:1 or more in every state, or the sign-off issue records the reason white stays.
- Done: no

### 5. Add the Retro rule's OSD colour key
DESIGN_BAR §3 and the Retro wish ask every Retro dash for OSD keys; `mod.rs` reads no `config.extra` key. Add a display or backlight colour key (the VFD phosphor as a physical tube or filter colour), default the A70's colours, keep gear, speed and shift light readable in every choice; the dash has no needle or dial face, so those keys do not apply. List the key in `spec.md`, `mod.rs` and `HANDOVER.md`, and add its OSD row.
- Done when: the key exists, is listed in the three files, shows in the OSD, and a glance check passes with each choice.
- Done: no

### 6. Run the six-lead review panel
The dash never had one. Run it on the reworked build as [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) says, post `REVIEW PANEL RetroCyber`, write `## Review panel` in `HANDOVER.md` and take `retro_cyber` off `BEFORE_THE_PANEL`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with `retro_cyber` removed from the list.
- Done: no

### 7. Check the goldens on lavapipe in WSL
The handover says the eight goldens were rendered and checked in the cloud at `f5a33f2`. DESIGN_BAR §5.5 and [docs/goldens.md](../../../../../docs/goldens.md) now give goldens to lavapipe in WSL only.
- Done when: the goldens are written or confirmed on lavapipe in WSL and pass twice in a row without rewriting.
- Done: no

### 8. Answer the open closing-review noes
V5 (rpm zone not given on 3 of 8 glances; the limiter tick too small at glance size), V13 (the car not named) and V15 (different from R1 and R2 in both orders). The surround's material reads only at 2x (cold look). Re-run them once after the rework and report each.
- Done when: each has a fresh answer in the rework's `## Visual review`.
- Done: no

### 9. Close the rust review's open points
The SDXL cache fingerprint leaves out steps and cfg; the recipe's geometry is hand-copied from the dash; the display font revert pattern (shared with LiquidGlass and Gt7HoodPro).
- Done when: each is fixed or reported again in the rework's handover with its reason.
- Done: no

### 10. Rework the dash through the remaining steps
Steps 2 to 10 of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) on a `claude/rework-*` branch: board first, ComfyUI then Blender, direction check, verify (both views, parked and dimmed bench), product page, handover, closing review, panel, rule 16 merge.
- Done when: the Done rule holds on `origin/main` with the rework's handover sections and `MERGED RetroCyber` is posted.
- Done: no
