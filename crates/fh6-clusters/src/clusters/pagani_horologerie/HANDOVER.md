# HANDOVER: PaganiHorologerie (build #34, Hypercar, Classic Analog, recreation of the Pagani Utopia cluster)

Thread `Build PaganiHorologerie dash`, branch `claude/laughing-goldwasser-e3ac26`, PR #134. This is the skeleton, opened on 2026-12-15 while the drawing code waits for plate v4 (pipeline stage 4). Its checklist section is titled "Closing checklist" until the close; at the close it becomes `## Closing review` and is followed by `## Review panel` (root `AGENTS.md` rule 12, `review_panel_gate`).

## State

| Item | State on 2026-12-15 |
|---|---|
| Board | v3 (R0 PASS, Lead · Design, `D:\FH6\dashes\pagani_horologerie\boards\v3_review_orch-reviewers\FINDINGS.md`), v3.1 (OIL becomes TORQUE, the mode label is removed) |
| Plate | v3 BACK (Tools · Asset check: A11/A4 grooves, A10 port bridge p95 0.50); v4 is orch-hypercar's, after FaradayMandala v18.1 on the 3070 |
| Code | non-visual models with unit tests at `0dcad356` and after; `draw` is still the scaffold |
| Goldens | 4, drawing the scaffold |

## Exit criteria

The Done rule of `CATALOG.md` on `origin/main`; `CLUSTER_PROMPT.md` "Exit criteria". Not yet met.

## What was built

- `geom.rs`: the zone table from board v3 (`gen4.mjs`), in board px with the plate origin `(-720, -320)` from the anchor; tests check it against `*.layers.json` and the envelope.
- `scale.rs`: the 270° rev scale from −135°, ending one step above the live limiter (RL15, RL16); the speed scale (0–360 km/h step 40, 0–240 mph step 30); the live red zone.
- `stages.rs`: the four rev stages on Signals (rest, build-up from 0.85 × shift, steady shift, strobing limiter), the ring's level, the drum lip, the hub lamp and the board v3.1 look per stage (`Look`, `Hue`).
- `drum.rs`: the gear drum (R, N, 1–10), rolling one place on a change.
- `porthole.rs`: the porthole wheels geared 28:30 (tach) and 48:30 (speed), still when the needle is still, fading before they alias.
- `readout.rs`: the six screen figures (BOOST, TORQUE, POWER; FUEL, TYRES, TRIP) in both unit systems, refreshed four times a second.
- `needles.rs`: the needle springs with feed-forward and the first-race-start sweep (350 ms up, 300 ms down).
- To come after plate v4: the draw code, the matrix row, goldens, the product page, the logo zone and custom name, the `config.extra` options.

## Verification output

To fill at R1 and at the close: `cargo check --workspace --all-targets`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `cargo test -p fh6-clusters --test dash_gates`, the goldens twice on WSL lavapipe, the `preview-export` GPU lines and the live bench (active, parked and a scaffold dash).

## Visuals

To fill: the before and after pair, the four states, the sequence, and `docs/handover-shots/cluster-pagani_horologerie-*.png`.

## Direction check

To fill at step 5 (the first build on plate v4).

## Departures (RESEARCH.md, "Board v3 and v3.1 and the build's departures")

- 270° sweep from −135° (research: about 285° from −150°), so the 6 o'clock porthole is clear.
- The rev scale's end follows the car (one step above the live limiter), not a fixed 0–7.
- No shift lights: the chapter ring, the drum lip and the hub lamp carry the stages.
- The screen shows TORQUE where board v3 had OIL (no oil temperature in the packet) and no drive-mode label.
- The gear drum is 150 px wide with a cap of about 118 (brief: window 220, cap 150); the gear's contrast and blur gate are checked at R1.
- `fuel`, `tyre_temp` and `distance_traveled` are decoded, unverified offsets (root rule 1).

## My calls

- The rev scale's step is 1k, 2k, 5k or 10k, chosen so that at most 11 numerals show.
- The figures refresh every 0.25 s, so digits never churn; the first frame takes the packet.
- The hub lamp is warm from the shift on, the limiter included, and never strobes (R0).

## Known issues / debt

- RL17 is NOT ASSESSED: `Signals` has no "no shift cue" flag (lesson row in `D:\FH6\orchestrators\SKILL-AGENTS-UPDATES.md`).

## Closing checklist (to answer at the close)

Every line of `CLUSTER_PROMPT.md` "Closing review (fixed checklist)" gets yes or no with its evidence. Answers known now are marked; the rest are open.

**A. Hard rules**
1. No A, B, X or Y: open (the module reads no input; check at the close).
2. No placeholder: open. OIL was dropped for TORQUE, derived from `power` and `current_engine_rpm`; fuel, tyre and trip are unverified offsets.
3. No `unwrap`, `expect`, `panic!` or `unsafe` in non-test code: yes so far (models only).
4. No allocation in `update` and `draw`: open (the figures use `StackStr<16>`; no `format!` in the models).
5. GPU under 0.5 ms: open.
6. CPU share under 0.3 ms: open.
7. No smoothing beyond the kit springs: open (needles use `springs.needle`, the drum `springs.fast`).
8. No drawing while hidden: open.
9. No non-Rust source: yes so far.
10. Commits by TJX with no trailer; no personal data: yes so far.
11. Nothing copied to the game folder: yes.
12. No new dependency: yes so far.
13. The cargo commands: open.

**B. Rendering laws** 14–21: open (no draw code yet).

**C. Design** 22–29: open.

**D. Workflow and assets** 30–40: open. Line 31: board v3 and v3.1 exist on D:; their Penpot IDs are not yet in `README.md`. Line 40: the six-lead panel is run by orch-hypercar.

**E. Visual quality bar and reuse** 41–45: open. Line 45: plate v3 BACK; plate v4 must PASS first.

**F. Rev-limiter law**
- Golden rule: the Utopia has no shift lights, so none are added; the chapter ring, drum lip and hub lamp carry the stages (board v3, R0 PASS).
- RL2, RL4, RL5, RL6, RL7, RL9 (stage frames), RL10, RL11, RL13 (timing), RL14, RL15, RL16, RL20 (lip at the shift): unit tests in `stages.rs` and `scale.rs`; the renders and audits are open.
- RL17: NOT ASSESSED (no Signals flag).
- RL1, RL3, RL12, RL18, RL19, RL21, RL22: open (renders).

## What the next phases must know

To fill at the close.
