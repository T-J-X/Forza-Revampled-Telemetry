# BoschDdu: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ✅ done by the Done rule (merged 2026-11-28, PR #8). Merged is not proof that TJX accepted it: TJX gave no verdict on its design, and the design sign-off board thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: `RESEARCH.md`, Penpot page `07 · BoschDdu` with board v2, a ComfyUI bead-blast and a Blender housing (build 3), `mod.rs` and `hardware.rs` with 22 unit tests, four cockpit goldens (made on the card), `HANDOVER.md` with the closing review and V1 to V26.
- Missing: a six-lead review panel (the dash merged before the rule; it is in `BEFORE_THE_PANEL`).
- Open work: the race page, branch `claude/project-thread-dz8c6d`, draft PR #47 (worktree `%USERPROFILE%\Documents\Dash_Tools\wt\bosch_race`), last commit `447cd0a9` on 2026-11-30, WIP.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section BoschDdu (4K crop, mid cruise): items 1 to 5 below. The audit also notes the screen is "the most coherent layout of the merged set" and GPU p50 0.272 ms, p99 0.275 ms.

Design sign-off issue: [#101](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/101), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF BoschDdu: no`, 40 confirmed findings on the build of `main` 5fbe5a14.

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

### 12. Fix the design sign-off board's findings (issue #101)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 40 findings. Each is a checklist item on [issue #101](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/101), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (ux, cold) Labels, tach numerals and the boxed SHIFT value vanish at a glance.
- F2 (director, ux) In the squint view the housing rim and the horizon bands outlast the data labels.
- F3 (director, cold) Gear and speed are smaller than in the before render and than the family spec, and the cluster uses about 806 px of the 1440 px envelope.
- F4 (cold) At a glance the lamps do not separate the limiter from just under it.
- F5 (ux, cold) The side LED columns carry two meanings (left brake, right body slip) with no label or symbol.
- F6 (ux) The logo zone is under 3:1. Where: `02_mid_cruise.png` at 2070,2019 180x36: probe max 0.0841, which is 2.7:1 over black. In the glance view it is 1.4:1 (checker) and 1.6:1 (UX seat). `LOGO_SHARE` 0.19 (`mod.rs:276-278`). [checker C12, in part]
- F7 (cold) The G ring's arc does not follow its number, and the bead is not labelled.
- F8 (cold) At the limiter the needle, the red band and the limiter tick sit together at the tach's foot, and the red mark is small.
- F9 (cold) The THR and BRK bars are thin, and the empty BRK bar nearly vanishes at a glance.
- F10 (cold) Units stand in two places on the ENGINE panel ("POWER hp" on the label, "5.6 psi" after the value), and the BOOST label is blue while the other labels are grey.
- F11 (cold) The speed "118" looks loosely spaced and is smaller than the gear.
- F12 (cold) The gear "N" is greyer than the numbered gears.
- F13 (director, ux, scout, artist, cold) The dash reads as today's DDU 10 page, with nothing beyond current hardware.
- F14 (director, ux) The recreation is part for part, with like-for-like data swaps and none of the brief's own ideas.
- F15 (director) The closest rejected pattern is "flat modern widgets / straight factory" (the director's TV2).
- F16 (director, scout, cold) The shift lamp is near white, while RESEARCH row 12 says "matched".
- F17 (director, scout) The pattern-setter departs from its family spec and from the 3B line.
- F18 (scout) The reference's footed "1" and tight units are neither matched nor logged.
- F19 (scout) There is no sibling-uniqueness record. Where: `RESEARCH.md` has no sibling section; only change K mentions "sibling dashes". [checker C25]
- F20 (director, ux, scout, artist, cold) The housing rim is a bright static line over the 0.20 cap, and it reads polished, not satin.
- F21 (director, ux, artist, cold) The housing body and side wall do not read; only the rim line reads as hardware.
- F22 (director, ux, artist, cold) The unlit lenses are flat grey pills with no key-side highlight.
- F23 (artist) The lit LEDs are vector fills with an even 1 px ink rim all round, not a key-side highlight.
- F24 (director, ux, scout, artist) Bloom leaves the housing and the envelope plus 40 px, above the brow.
- F25 (director) A hard-edged faint rectangle sits in the housing's left border in all four states.
- F26 (director, cold) The horizon bars are flat navy gradient boxes at the static cap.
- F27 (checker, from the static list that the ux and artist seats cited) The rpm figure's last digit is a white "0" that is always lit, and the G figure's decimal point is fixed.
- F28 (director, ux) The rev band keeps its limiter ink after the upshift, at 74 to 75% rpm.
- F29 (ux) The brow LEDs go out one frame late after the upshift.
- F30 (ux) The strobe starts at the shift point, not at the limiter as `spec.md:10` says.
- F31 (director, scout) `RESEARCH.md` records no five-golden inspection.
- F32 (scout) The match table gives measured render values only for rows 2 to 4.
- F33 (scout) The rev band's ink state over the shift point is not logged as a change.
- F34 (scout) The 0.75 start of the first LED is not explained in `RESEARCH.md`.
- F35 (scout) There is no unit test for extreme cars. Where: the module's tests use only 8000 and 9000 rpm limiters (`mod.rs:2152`, `mod.rs:2547-2616`). `scale_top` clamps at 20 thousand (`mod.rs:1082`). [checker C27]
- F36 (artist) There is no prebuild inventory. Where: there is no `assets/clusters/bosch_ddu/prebuild/` folder, `program/phases/07-cluster-factory/PREBUILD.md` does not name BoschDdu, and `RESEARCH.md` has no reuse section. [checker C29]
- F37 (artist) The recipe writes its own bpy materials. Where: `BPY_MATERIALS` (`bosch_ddu.rs:197`) is injected into the hero script with `replacen` (`bosch_ddu.rs:586`). `mat_ddu_glass` (`bosch_ddu.rs:237`) sits beside the cookbook's `mat_glass`…
- F38 (artist) The departures from the hero library are not recorded.
- F39 (artist) The housing masters are not 4K. Where: the local Drive copies `D:\FH6\dashes\bosch_ddu\masters\google-drive\hero_bosch_ddu_housing\beauty_0.png` to `beauty_2.png` are 1760x1120. [checker C34]
- F40 (artist) `ASSETS.md` names the master folder two ways and ends with a stray log line.

- Done when: every item is ticked on issue #101, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF BoschDdu: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
