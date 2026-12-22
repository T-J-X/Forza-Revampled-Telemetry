# Workspace map

Which crate or tool owns what, and what each may depend on. The rules are in the root [AGENTS.md](../AGENTS.md).

**v2 renderer:** clusters draw with `crates/fh6-kit` (Phase 5, ADR 0002, guide `docs/kit/README.md`) on the `crates/fh6-gpu` device (Phase 4, ADR 0001). The scrim (Phase 8) and the OSD (Phase 9) draw with the kit too. The v1 tiny-skia clusters and their `fh6-render` layer were removed in Rust fix phase E (2026-11-27); a rebuild that wants to read a v1 cluster finds it at commit `21e8a06` (`git show 21e8a06:crates/fh6-clusters/src/legacy/<snake_name>.rs`).

| Crate / tool | Owns | May depend on |
|---|---|---|
| `crates/fh6-core` | Telemetry decoder (324-byte packet), UDP engine, `AppConfig` (the typed, versioned `config.json`: one field per setting, one-time migrations for older files, a load that drops a bad value with a warning; `RETIRED_KEYS` lists the keys that were removed), car database (keyed by ordinal) and car profiles (per-car `Option` overlay), cockpit fit model (`fit`: the scrim's shape and the per-view placement; `stencil`: the plate over a car's factory dials; `binnacle`: a dash set into the car's own opening), camera patch status, `ClusterTheme`, OLED care (`oled_care`: pixel orbit and idle dimmer on the render loop's clock, applied by `fh6-app`), car-aware revs (`shift_learn`: each car's cut, top gear and shift points learned in the UDP thread, kept in `data/shift_points.json`, resolved with the car's profile into `CarRevs`; `shift_sim`: the synthetic car model its tests, `mock-udp` and the dash gates share), the trip computer (`trip`: distance, driving time and peak power in the current car, counted in the UDP thread, read as `Signals::trip`), world-map trail (the module exists, but no live code uses it yet) | std, serde, arc-swap, thiserror |
| `crates/fh6-clusters` | The dash catalog as data (`catalog::CATALOG`, 74 rows with category, shelf, family, target and build order; the only source of display names), the registry (`registry::REGISTRY`, contract v2), the rules every cluster shares (`clusters/AGENTS.md`, which a dash's thread reads before the dash's own files), one module per cluster (`clusters/<snake_name>/`: `mod.rs`, `spec.md`, `README.md`, and the dash's own rule files `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`, which its thread reads next and keeps current), shared components (`common/`), review states and the motion sequence (`review`), where each dash and its cover are drawn (`placement`: every host asks it, and `tests/placement_gate.rs` fails when one builds a layout or a cover itself), what each dash asks of the car's binnacle and stands on there (`binnacle`: one row per shipped cockpit dash), and the two Phase 5 samples (`kit/`) | fh6-core, fh6-kit |
| `crates/fh6-kit` | GPU render kit: `Painter`, SDF shapes, paints, bloom, blur, Liquid Glass, physically based optical glass (`optics`, `OpticalGlass`; `docs/specs/optics.md`), MTSDF text, springs, palette engine, token binding, 2.5D camera, glTF mesh pass, fluid, particles, noise, the OEM scrim and ambient wash, brand logos (`logo::LogoIndex` names a car's brand; `logo::CarLogo` keeps the logo a host's clusters draw, and its `DialLoader` decodes the brand's dial on a worker thread, once per brand per kit (again after a device loss), and uploads it a step per frame over the next 11 to 19 frames), `Cluster` / `FrameInput` / `Layout`; native and WebGPU | fh6-core, wgpu, bytemuck, png, image, ktx2, ruzstd, resvg, gltf, ttf-parser, rustybuzz, fdsm |
| `crates/fh6-osd` | Controller-first Liquid Glass OSD (Phase 9, spec `docs/design/OSD.md`): 6-tab row model, navigation state machine, on-screen keyboard, button remapper, live view host and carousel thumbnails drawn with the kit, auto-pause (behind a `KeyboardInjector` trait), debounced config saver, live dyno, cockpit-fit seam, and the OSD's own rule files `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md` in the crate folder, which its thread reads first and keeps current | fh6-core, fh6-clusters, fh6-kit |
| `crates/fh6-input` | XInput dynamic loading (System32 only, ordinal 100 for Guide), 125 Hz poller thread, button tracker, the single `HoldToggle` (suspended while the OSD keyboard or remapper has focus), press/release latches for the OSD, Guide edge detection, scripted pad (`--pad-script`) | fh6-core, `windows` |
| `crates/fh6-win` | Overlay window (DirectComposition target, click-through, topmost), app message window + tray, foreground hook, quit signal, monitor/DPI, single instance, process list, DWM timing, screen capture, camera INI/XML patcher (backups, restore, never while the game runs), Steam library lookup (`steam`), `car_brands.json` binding (kept for the Phase 10 configurator; nothing calls it yet), `SendInput` key taps (the OSD auto-pause ESC), the render thread's scheduling class (`system::raise_frame_thread`: MMCSS "Games", no power throttling, performance cores on a hybrid CPU), a memory limit for a program and what it starts (`job`, for `gpu-lock`) | fh6-core, `windows`, raw-window-handle |
| `crates/fh6-gpu` | wgpu 30 DX12 device and the premultiplied overlay surface, which presents what the kit records (`render_with`; ADR 0001). Offscreen targets for tests and tools are the kit's (`fh6_kit::testing`) | wgpu |
| `crates/fh6-app` | Binaries `FH6_WheelDash` and `FH6_SteamLauncher`: thread wiring, render loop, latency stats and `--bench-seconds` report, args, launcher plan, OSD wiring (the remapper moved to fh6-osd), the car's brand logo on a car change (`CarLogo`; the zone is empty until the dial is in, or shows the brand's name if a read hangs for 600 frames), OLED care (the orbit moves the layout, the idle dim turns down the dash's light), the render-thread panic guard (panic log, quit with exit code 3), status server (no `unsafe`) | all crates |
| `tools/preview-export` | Headless 4K GPU renders of every kit cluster × 4 states, thumbnails, measured badges, the kit scrim and the OSD states (GPU timings, `--backdrop PNG`, `--car ORDINAL` for the car whose brand logo every logo zone shows: default 3667, the 2021 Porsche 911 GT3; 0 for none) → `mockups/` (`--cluster <Name>` writes one cluster's review set with the 60-frame sequence to `mockups/<Name>/`; `--fit` writes the cockpit fit review to `mockups/fit/`; `--plate-study FILE` puts the scrim and the dashes on real game frames; `--no-assets` renders what a player without `assets/` sees, into `mockups/no-assets/`; `--fonts` writes the category type-set specimen sheets to `mockups/fonts/`) | core, kit, gpu, clusters, osd |
| `tools/visual-review` | CPU-only review images for a thread's self-review (no GPU lock), from `preview-export`'s renders, the goldens and design exports → `mockups/<Name>/review/`: 1:1 tiles and zooms, the tokens' blur gate with contrast per zone, golden-harness diffs with heat maps and crop pairs, comparison sheets, the WCAG 2.3.1 flash audit, the motion profile, colour-vision views, near-black stretch, static parts, a blind glance read, dial unwraps and annotated screenshots. Used through the `fh6-visual-review` skill | fh6-kit, image, resvg (fh6-clusters in its tests only) |
| `tools/mock-udp` | Synthetic telemetry sender (`--scenario` incl. `menu_pause` and `parked` (idle at 800 rpm, for the OLED idle dim), `--port`, `--duration`, `--rate-hz`, `--race-on 0` or `1`, `sim_<car>` scenarios from `fh6_core::shift_sim` with `--sim-script` pull, sweeps or cruise); it drives the car through the world by its own speed and steering and writes the position, while heading and yaw rate stay zero | fh6-core |
| `tools/parity-dump` | Decodes `tests/golden/packets/*.bin` and compares each with its `.json`; a missing golden, or a golden with no packet, fails (`--write-missing` writes a new packet's golden, never an existing one) | fh6-core |
| `tools/bench-render` | Offscreen kit benchmark at 3840x2160 (clusters, bloom on/off, glass ± refraction, fluid) | fh6-core, fh6-gpu, fh6-kit, fh6-clusters |
| `tools/web-preview` | WebGPU page rendering a kit cluster from a synthetic drivetrain (Rust → WASM); `web-preview-build`, `web-preview-serve` | fh6-core; fh6-kit and fh6-clusters on wasm32 only |
| `tools/wgc-bench` | Windows.Graphics.Capture cost benchmark for the glass refraction source | fh6-win |
| `tools/screen-capture` | DPI-aware desktop or region screenshot to PNG | fh6-win |
| `tools/stand-in-game` | Solid, focusable full-screen window (`fh6-stand-in.exe`) for focus and screenshot checks | fh6-win |
| `tools/asset-forge` | Builds every asset from Rust: headless Blender (bpy as Rust string constants) and ComfyUI over HTTP, the hero library (`src/hero/`: light rigs, camera matching, PBR materials, parts, SDXL graphs), per-set and per-cluster recipes, the asset ledger (`assets/ASSETS.md`), and the cloud GPU lane (`src/cloud/`: a pool of up to five rented Runpod pods driven through their REST API and SSH, with a dispatcher, a spend log and one budget for the pool; `docs/cloud-gpu.md`; closed since 2026-12-08, rule 15). Commands: `doctor`, `build --set <name>`, `sheet`, `hero-demo`, `hero-detail`, `hero-versus`, `hero-smoke` (a 10 s GPU health render), `hero-proof <name> <dir>` (4096 px material proofs), `scrim-plate <masters> <direction map> <out>` (the dash blocker's carbon face), `selftest`, and `cloud setup`, `up`, `down`, `status`, `spend`, `doctor`, `key`. `--lane cloud` and `--masters <snake_name>` go before a command | std, serde, image, resvg, ureq |
| `tools/gpu-lock` | The GPU lock queue (`SKILLS.md` section 5, `tools/gpu-lock/README.md`): one first-come-first-served queue per lane in `Dash_Tools\gpu-queue\` (the PC's card, a `light` lane for two jobs beside it that hardly use it, the closed cloud lane, the ten local Penpot copies, and a `build` lane that lets two cargo builds run at a time, and a third while 5 GB of RAM is free); `run` holds the lane's lock file for one command (`--alone` gives a measurement the whole card), `take`, `wait` and `release` for several, `status`, `cancel`. A holder whose process dies frees the lock at once, every hold has a time limit and every job a memory limit, and every take and release is logged. Every checkout uses the copy in `%USERPROFILE%\Documents\Dash_Tools\bin\` | std only; on Windows fh6-win (`job`, the memory limit) |

Rules for the layers:
- Every crate may also use serde, serde_json, thiserror and tracing; the map does not repeat them.
- Render code (`fh6-kit`, `fh6-clusters`, `fh6-osd`, `fh6-gpu`) never calls Win32. Only `fh6-win` and `fh6-input` touch the `windows` crate; `fh6-gpu` reaches DX12 through wgpu, and `fh6-app` only uses their safe APIs.
- Runtime data lives in `data/`: `config.json`, `car_profiles.json`, `fh6_car_ordinals.json`, `forza_ordinals_masterlist.json`, `design_tokens.json`, `CameraPhysics.xml`, `CameraSettings.ini`, and the learned `shift_points.json` (written by the app, not kept in git).
- Textures live in `assets/`. Reference photos live in `assets/reference/`. Specs live in `docs/specs/`.

## All commands

```
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test -p fh6-clusters --test dash_gates
cargo run -p parity-dump -- tests/golden/packets
cargo run -p mock-udp -- --scenario bmw_m4_cs --port 8000 --duration 10
cargo run --release -p preview-export
cargo run --release -p preview-export -- --cluster LiquidGlass
cargo run --release -p visual-review -- --help
cargo test -p fh6-clusters --test review_panel_gate
cargo run --release -p visual-review -- flash mockups/LiquidGlass/sequence --frames 30-41
cargo run -p fh6-app --bin FH6_WheelDash
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster LiquidGlass --stats
cargo run --release -p bench-render -- --frames 600
cargo test -p fh6-clusters --test golden_images
cargo test -p fh6-clusters liquid_glass
cargo build -p fh6-kit --target wasm32-unknown-unknown
cargo run --release -p asset-forge -- doctor
cargo run --release -p asset-forge -- build --set <name>
cargo test -p gpu-lock
cargo run --release -p gpu-lock -- status
```

Known red before any new work: none since Phase 4 (see `docs/PROGRESS.md`). Check, test, clippy `-D warnings`, fmt and parity are all green.
