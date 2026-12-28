<div align="center">

# FH6 WheelDash

**Custom cockpit instruments. Built in Rust by TJX.**

<img src="tests/golden/images/AmgMbuxSuperscreen_02_mid_cruise.png" width="100%" alt="Red AMG-inspired Superscreen cluster displaying 118 mph, 5200 rpm, gear 4, torque, power, boost and G-force on a black background" />

<sub>Actual committed WheelDash render with synthetic telemetry; not a live gameplay screenshot or a visual sign-off.</sub>

[Dashboard gallery](#dashboard-gallery) · [How it works](#how-it-works) · [Build and test](#build-and-test) · [Project status](#project-status)

</div>

WheelDash is a Windows external instrument overlay for Forza Horizon 6. It reads the game's UDP telemetry and renders selectable cockpit instruments in a click-through layered window. The project is designed around a 4K OLED cockpit: legible gauges, an independent dash-housing scrim, and a controller-driven tuning menu.

> **Development preview.** There is no qualified downloadable release yet. The signed source baseline [passed its nine hosted checks](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/52134492837), but live-game performance, visual approval and the separate OSD/FOV qualification are not established by those checks.

## Dashboard gallery

<table>
  <tr>
    <td width="50%"><img src="tests/golden/images/LiquidGlass_02_mid_cruise.png" alt="Blue LiquidGlass speed and gear cockpit instruments" width="100%" /></td>
    <td width="50%"><img src="tests/golden/images/PorscheAnalog_02_mid_cruise.png" alt="Porsche-inspired five round analog instruments" width="100%" /></td>
  </tr>
  <tr>
    <td><strong>Liquid Glass</strong><br/>Cool blue highlights, a glass gear display and compact engine readouts.</td>
    <td><strong>Porsche Analog</strong><br/>Five instrument faces, needle animation and centered gear indication.</td>
  </tr>
</table>

These examples are retained synthetic-telemetry render fixtures, not approved final artwork. The catalogue contains both working dashboard implementations and experimental or unfinished designs. Explore its [design requirements](docs/DESIGN_BAR.md), [telemetry field matrix](docs/TELEMETRY_USAGE_MATRIX.md) and [golden-image methodology](docs/goldens.md).

## How it works

| Layer | Purpose |
| :--- | :--- |
| UDP telemetry | Decode the game's published telemetry fields and feed the instrument models. |
| Rust + wgpu/WGSL | Render cluster layouts, materials, fonts, gauges and motion. |
| External Windows overlay | Position the selected cluster independently of the game UI. |
| Dashboard tuning | The catalogue and tuning controls are in development; the latest OSD, fitting and camera work has its own qualification lane. |

The controller design keeps A, B, X and Y with the manual gearbox. The project does not claim universal conflict-free controls, a settled frame rate, or anti-cheat compatibility. Camera/FOV and seat-height experiments are not a qualified feature of this development preview.

## Build and test

**Requirements:** Rust 1.90 or newer (MSRV), Windows with the MSVC toolchain for the live-overlay crates. Portable crates and offline rendering tools can be checked separately; the full Windows runtime qualification is separate.

```sh
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
```

Offline tools for development and review:

| Command | What it does |
| :--- | :--- |
| `cargo run --release -p preview-export` | Render clusters, scrim and OSD states to the local `mockups/` gallery (gitignored). |
| `cargo run -p mock-udp -- --scenario bmw_m4_cs --port 8000` | Generate synthetic telemetry for local testing, without the game. |
| `cargo run -p parity-dump -- tests/golden/packets` | Check the packet decoder against the retained synthetic fixtures. |

The Windows overlay binary is `FH6_WheelDash` in the `fh6-app` package. Treat it as a developer build, not an installer; live Forza testing and changes to an installed runtime require a separate review.

## Project status

- **Source:** the signed baseline has passed hosted lint, build and test jobs; [view the check evidence](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/52134492837).
- **Visual catalogue:** [the one consolidated review checklist (#290)](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290) tracks the 18 outstanding dashboard design decisions. Source merges and render receipts are not visual acceptance.
- **Runtime:** the OSD/FOV qualification is a separate local integration effort. No release or live performance claim follows from catalogue checks.

## Repository map

| Location | Contents |
| :--- | :--- |
| `crates/` | Core telemetry, GPU, kit, clusters, OSD, input and Windows application crates. |
| `tools/` | Preview export, Asset Forge, mock UDP, packet parity, rendering benchmarks and other developer tools. |
| `tests/golden/` | Synthetic packet fixtures and retained image comparisons. |
| `assets/` · `data/` | Textures, fonts, car identities, configurations, design tokens and camera data. |
| `docs/` · `program/` | Evidence, decisions, design requirements, status and project roadmap. |

Start with [ONBOARDING](ONBOARDING.md), then [project roadmap](program/README.md), [progress and backlog](docs/PROGRESS.md), [agent guidance](AGENTS.md) and [skills and tools](SKILLS.md). See [Asset Forge](tools/asset-forge/README.md) for the art toolchain.

<sub>Independent personal project; dashboard designs are manufacturer-inspired and are not presented as official vehicle software or affiliated Forza products.</sub>
