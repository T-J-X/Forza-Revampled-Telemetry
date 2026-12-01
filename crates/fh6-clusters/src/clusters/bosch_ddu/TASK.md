# BoschDdu: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ✅ done by the Done rule (merged 2026-11-28, PR #8). Merged is not proof that TJX accepted it: TJX gave no verdict on its design, and the design sign-off board thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: `RESEARCH.md`, Penpot page `07 · BoschDdu` with board v2, a ComfyUI bead-blast and a Blender housing (build 3), `mod.rs` and `hardware.rs` with 22 unit tests, four cockpit goldens (made on the card), `HANDOVER.md` with the closing review and V1 to V26.
- Missing: a six-lead review panel (the dash merged before the rule; it is in `BEFORE_THE_PANEL`).
- Open work: the race page, branch `claude/project-thread-dz8c6d`, draft PR #47 (worktree `%USERPROFILE%\Documents\Dash_Tools\wt\bosch_race`), last commit `447cd0a9` on 2026-11-30, WIP.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section BoschDdu (4K crop, mid cruise): items 1 to 5 below. The audit also notes the screen is "the most coherent layout of the merged set" and GPU p50 0.272 ms, p99 0.275 ms.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Give the housing depth that reads at full frame
The audit sees a thin grey outline around black with no bevel or depth. Rebuild the Blender housing so the wall, the arched rim's bevel and the top face read at 1x in the cockpit composite, keeping the face black (no softbox over it).
- Done when: a 1:1 crop of `02_mid_cruise_cockpit.png` shows the wall and bevel as rendered metal, `stretch` keeps the screen at 0/255, and the recipe's static limits still pass.
- Done: no

### 2. Give the LED lenses form
The audit sees flat grey lozenges. Render the 10 + 5 + 5 lenses as smoked caps with depth and a lit-from-inside glow, unlit caps kept dark (handover sibling note: albedo 0.014, roughness 0.22).
- Done when: a 3x macro crop (AHP12) shows lens body, rim and glow; lit to unlit lens contrast stays over 3:1.
- Done: no

### 3. Rework the gear beam and the horizon band
The audit sees the trapezoid as a flat gradient and two empty blue bars under PEDALS and ENGINE; the cold reviewer (finding 2) and critique (C3) found the same band reads as empty boxes. Draw a board change first, then light the beam at its apex and edges and fade the band's ends.
- Done when: the closing cold reviewer no longer reads the band as filler, and the board shows the change before the code.
- Done: no

### 4. Separate the name and logo zones from the housing edge
The audit sees the driver name and the logo both on the housing's lower edge. Place them on the chin inside the face, sized for a square emblem (AHP11).
- Done when: a crop with the Toyota emblem and a custom name shows both legible and clear of the housing edge.
- Done: no

### 5. Make the bead-blast surface visible
Critique C7: the grain is under what a full frame resolves. Pick a material scale that reads at 1x, or a different surface the DDU 10 sources support.
- Done when: the full-frame cockpit render shows the material without zoom (V17, V18 yes).
- Done: no

### 6. Run the six-lead review panel
The dash never had one. Run it on the reworked build as [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) says, post `REVIEW PANEL BoschDdu`, write `## Review panel` in `HANDOVER.md` and take `bosch_ddu` off `BEFORE_THE_PANEL`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with `bosch_ddu` removed from the list.
- Done: no

### 7. Remake the goldens on lavapipe in WSL
The four goldens on `main` were rewritten on the card (V26). DESIGN_BAR §5.5 and [docs/goldens.md](../../../../../docs/goldens.md) now give goldens to lavapipe in WSL only.
- Done when: the goldens are written on lavapipe in WSL and pass twice in a row without rewriting.
- Done: no

### 8. Measure the parked and dimmed GPU cost
DESIGN_BAR §5.3 records this dash spiking past 0.5 ms on 3 to 10 % of frames while dimmed.
- Done when: the parked bench (`mock-udp --scenario parked`) and the dimmed state stay at or under 0.5 ms on the card, recorded in the handover.
- Done: no

### 9. Finish or close the race page (PR #47)
Thread "Add real lap and tyre data to Bosch dash" left WIP: TYRES, FUEL and LAP TIMES panels from the race fields, the TC side column, the shared lap tracker, race goldens. Its constants (`LAP_BASE`, `TYRE_TEMP_IN_F`, fuel scale, `GRIP_LIMIT`) wait on real-game check C. Fold it into the rework branch or finish it on its own branch, with a board, the panel and the rule 16 merge.
- Done when: PR #47 is merged by rule 16 or closed with its work in `main` in another form, and the race fields' units are confirmed or still marked as check-C constants.
- Done: no

### 10. Answer the open closing-review noes
V5 (the rpm zone on limiter frames read as "high"), V12 (the base-hue badge counts housing metal; request 8) and V13 (maker not named; the Bosch marks are left off by change A). Re-run them once after the rework and report each.
- Done when: each has a fresh answer in the rework's `## Visual review`.
- Done: no

### 11. Rework the dash through the remaining steps
Steps 2 to 10 of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) on a `claude/rework-*` branch: board first, ComfyUI then Blender, direction check, verify, product page, handover, closing review, panel, rule 16 merge.
- Done when: the Done rule holds on `origin/main` with the rework's handover sections and `MERGED BoschDdu` is posted.
- Done: no
