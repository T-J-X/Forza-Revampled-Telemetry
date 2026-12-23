# Abyssal Shear Bloom

Catalog row 47 · `ClusterTheme::AbyssalShearBloom` (config value `"AbyssalShearBloom"`) · Psychedelic category · target `concept` · Fluid / Generative family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/abyssal_shear_bloom/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/abyssal_shear_bloom/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/abyssal_shear_bloom.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/AbyssalShearBloom_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AbyssalShearBloom
cargo test -p fh6-clusters abyssal_shear_bloom
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters abyssal_shear_bloom
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AbyssalShearBloom --stats
```
`preview-export --cluster` writes `mockups/AbyssalShearBloom/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot (board r3, waiting for its R0)

On the same page as r2.1, under it from y 3200. Each board holds the 1:1 picture, the logo and live Exo 2 text, every one on its own layer. The pictures and what draws them: `D:\FH6\dashes\abyssal_shear_bloom\boards\r3\`.

| Board | ID |
|---|---|
| r3 · 01 idle | `047845d8-4132-80d8-8009-2353271ed0d0` |
| r3 · 02 mid cruise | `047845d8-4132-80d8-8009-235329b95387` |
| r3 · 03a build-up | `047845d8-4132-80d8-8009-23532d1cab2d` |
| r3 · 03b shift | `047845d8-4132-80d8-8009-235330e28b2a` |
| r3 · 03c limiter, lamp lit | `047845d8-4132-80d8-8009-23533566bf42` |
| r3 · 03d limiter, lamp dark | `047845d8-4132-80d8-8009-23533a83aa02` |
| r3 · 04 drift and brake | `047845d8-4132-80d8-8009-2353402b5001` |

## Penpot (board r2.1, R0 PASS 2026-12-16)

Page `07 · AbyssalShearBloom`: `2b9b2896-7e0f-8074-8009-1ae864f63d4d`. Image fills of the 1:1 envelope crops (1440 × 560) and the P1 sheet from `D:\FH6\dashes\abyssal_shear_bloom\boards\r2\`.

| Board | ID |
|---|---|
| r2.1 · 01 idle | `1e3f8e34-3e20-80a9-8009-1aea369a9691` |
| r2.1 · 02 mid cruise | `1e3f8e34-3e20-80a9-8009-1aea36e4e820` |
| r2.1 · 03a build-up | `1e3f8e34-3e20-80a9-8009-1aea36f3102a` |
| r2.1 · 03b shift | `1e3f8e34-3e20-80a9-8009-1aea370279f0` |
| r2.1 · 03c limiter strobe on | `1e3f8e34-3e20-80a9-8009-1aea37120b37` |
| r2.1 · 03d limiter strobe off | `1e3f8e34-3e20-80a9-8009-1aea371f15c0` |
| r2.1 · 04 drift + brake | `1e3f8e34-3e20-80a9-8009-1aea372ef963` |
| r2.1 · P1 sheet (R0 PASS) | `1e3f8e34-3e20-80a9-8009-1aea373cac61` |
