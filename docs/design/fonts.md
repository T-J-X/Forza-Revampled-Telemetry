# Category type sets

TJX, 2026-11-29: "a lot of fonts suck ass, we should have multiple that fit each category." Every catalog category (`crates/fh6-clusters/src/catalog.rs`, `program/phases/07-cluster-factory/CATALOG.md`) now has a set of five OFL faces chosen for it. A dash picks from its category's set instead of the few token roles. The sets are code in `fh6_clusters::common::type_sets` and files in `assets/fonts/` (asset-forge's font pack). The specimen sheets are `preview-export --fonts` → `mockups/fonts/<Category>.png`.

## Rules every face meets

- **Licence:** SIL Open Font License 1.1, from `github.com/google/fonts` `ofl/` at the pinned commit `06bfe0d62a98375cb09c942fa18e68bd32cff057`. Each family folder keeps its `OFL.txt`, and `assets/fonts/fonts.json` records the licence and the source URL. Never Bahnschrift, DIN Next, SF Pro, Eurostile or any other face we may not ship.
- **Figures:** every face draws all ten digits, so the kit's tabular cells work with any face. Every face picked for figures has native tabular figures (the `tnum` feature) or monospaced digits, except Tomorrow and Lexend, where the kit's fixed cell does the job. `fonts.json` records both facts per family (`tnum.feature`, `tnum.digits_monospaced`).
- **Glance:** the hero and figure faces are judged at the tokens' 4K sizes on true black (gear cap 200, speed cap 112, metrics cap 44 and 30, labels cap 16). Faces with hairlines or decoration are limited to the uses where they still read: Bodoni Moda only for hero digits at cap 84 and up, and Monoton only for wordmarks.
- **Clean outlines:** many variable fonts keep overlapping contours (Exo 2's and Unbounded's "4" draw the stem across the bar). The kit's MTSDF generator (`fdsm`) has no overlap support, so those glyphs showed hairline cracks along the hidden edges. Since 2026-11-29 the kit finds overlapping contours in every glyph it generates and rewrites the texels whose reading, at the texel or between texels as the GPU interpolates it, is more than half a texel from the true outline (`crates/fh6-kit/src/glyph_overlap.rs`); glyphs without overlaps, and texels that read right, are not touched. It costs about 4 to 7 ms per overlapping glyph (one thread, release): for the 100-glyph preload set, 431 ms on 63 glyphs of Unbounded, 165 ms on 41 of Exo 2, 180 ms on 37 of Jost and 23 ms on 4 of Saira, about a third of the generation time on the faces with the most overlaps. Each glyph is generated once, and the preload runs at build time on up to 8 threads.
- **Weights** for each variable family come from its `instances` list in `fonts.json`. A static family ships only the weight files its category uses. The pack has 46 families and 183 faces. The limit in `fh6_kit::text::MAX_FACES` is 256.

## The sets

The first face listed for a use is that use's default (`TypeSet::default_for`). ★ marks a face that is new in the pack.

### Supercar: road-car OEM screens (MBUX, Porsche, McLaren, Lamborghini, Lexus)

| Face | Weight | Uses | Why |
|---|---|---|---|
| Inter Tight ★ | 700 | hero, figures | The display cut of Inter: an OEM neo-grotesque with tabular figures, as crisp as the MBUX and Porsche digital clusters |
| Archivo Narrow ★ | 600 | figures, hero | A narrow grotesque with monospaced digits for slim McLaren and Porsche readouts in tight pods |
| Saira | 400 | figures | The shipped light numeral face, for floating secondary figures |
| Manrope ★ | 600 | label | Modern geometric with open apertures, legible at cap 16 |
| Michroma | 400 | wordmark | Wide extended caps for the brand or custom-name wordmark |

### Hypercar: instruments shown as machinery and horology (Bugatti, Pagani, Koenigsegg, T.50, Valkyrie)

| Face | Weight | Uses | Why |
|---|---|---|---|
| Jost ★ | 500 | hero, figures | Futura lineage: the geometric numeral of watch and aviation dials |
| Bodoni Moda ★ | 700 | hero | High-contrast Didone digits for horology heroes (Bugatti, Pagani); cap 84 and up only, its hairlines are lost below that |
| Barlow Semi Condensed | 600 | figures | The shipped DIN-like dial numeral for chapter rings and sub-dials |
| Josefin Sans ★ | 600 | label | 1920s geometric caps for engraved-plate labels |
| Cinzel ★ | 600 | wordmark | Roman inscriptional caps for marque wordmarks and bezel engraving |

### Motorsport: race, drift and track tools and sim overlays (Bosch DDU, GT7, pit wall)

| Face | Weight | Uses | Why |
|---|---|---|---|
| Saira Condensed | 700 | hero, figures, wordmark | The shipped race default: bold condensed gear and values |
| Sofia Sans Extra Condensed ★ | 700 | hero, figures | Extra-condensed DIN-like figures for dense data-logger pages |
| Roboto Condensed ★ | 600 | figures, label | A logger-screen grotesque with native tabular figures |
| Roboto Mono ★ | 500 | figures | Monospaced timing tables: lap, sector and delta columns line up |
| Barlow Condensed | 600 | label | The shipped condensed label face for channel names |

### Retro: heritage dials and the electronics of the 1970s to 1990s (VFD, MFD, synthwave)

| Face | Weight | Uses | Why |
|---|---|---|---|
| Doto ★ | 800 | hero, figures | Dot-matrix VFD figures in 5x7-style dots; the procedural 7-segment digits stay in `common::seg7` |
| DotGothic16 ★ | 400 | figures, label | JDM MFD dot gothic with kana, for the R34 and GT-R multi-function screens |
| Barlow Semi Condensed | 600 | hero, figures | DIN-like heritage dial numerals for 1970s analog clusters (Hakosuka, Porsche Analog) |
| Audiowide ★ | 400 | wordmark, label | 1980s techno extended caps for model badges and labels |
| Monoton ★ | 400 | wordmark | Inline neon-tube caps for synthwave wordmarks only, never figures |

### Liquid Glass: clear optical glass over OLED black

| Face | Weight | Uses | Why |
|---|---|---|---|
| Saira | 500 | hero, figures | The pilot's floating numeral face, magnified under the glass domes |
| Inter Tight ★ | 600 | hero | An SF-like tight display grotesque for hero figures under a lens |
| Inter ★ | 500 | figures, label | The closest OFL match to San Francisco text, with tabular figures |
| Geist ★ | 400 | figures, label | A precise neo-grotesque with crisp terminals for etched figures |
| Albert Sans ★ | 500 | wordmark, label | A soft geometric wordmark that does not fight the glass rims |

### Apple Vision: spatial displays in the manner of visionOS and CarPlay

| Face | Weight | Uses | Why |
|---|---|---|---|
| Nunito ★ | 700 | hero, figures | Rounded terminals like SF Rounded for spatial numerals, with monospaced digits |
| Outfit ★ | 500 | hero, wordmark | A clean geometric display for floating panels and wordmarks |
| Lexend ★ | 400 | label, figures | Widened spacing designed for reading speed: glance labels |
| Inter ★ | 500 | label, figures | SF-like UI text, shared with Liquid Glass |
| B612 Mono | 400 | figures | The Airbus cockpit face for AR and windshield HUD symbology |

### Psychedelic: living patterns from real physics and geometry

| Face | Weight | Uses | Why |
|---|---|---|---|
| Unbounded ★ | 600 | hero, wordmark | Wide rounded display numerals that hold their own over moving fields |
| Exo 2 | 500 | figures, hero | The shipped fluid numeral face |
| Syne ★ | 800 | wordmark | Art-gallery extended extremes for the wordmark; at 800 its digits are too wide for figures |
| Bricolage Grotesque ★ | 600 | label, figures | A characterful grotesque with ink traps for labels |
| Fraunces ★ | 500 | wordmark | A 1970s soft serif for a psychedelic-poster wordmark |

### Sci-Fi: film props and real hardware that looks like the future (HMD, ADAS, warp core)

| Face | Weight | Uses | Why |
|---|---|---|---|
| Tomorrow ★ | 600 | hero, figures | A squared techno grotesque that reads at a glance, where Orbitron does not |
| Oxanium | 600 | hero, figures, wordmark | The shipped squared face with monospaced digits |
| Space Grotesk ★ | 500 | figures, label | An engineered grotesque for telemetry columns |
| Chakra Petch | 500 | label | The shipped `tech` role: chamfered labels |
| B612 Mono | 400 | figures | The cockpit-certified mono for helmet-display symbology |

### Abstract: Apple-style motion design and pure mathematics

| Face | Weight | Uses | Why |
|---|---|---|---|
| Jost ★ | 400 | hero, figures, wordmark | Pure geometric forms that match circle, spiral and golden-angle figures |
| IBM Plex Sans Condensed ★ | 500 | figures, label | Technical condensed figures for annotation |
| IBM Plex Mono ★ | 400 | figures, label | Monospaced data and equation labels |
| STIX Two Text ★ | 500 | label, wordmark | The mathematics serif of the journals, for Lorenz, Hopf and tiling names |
| Syne ★ | 600 | hero, wordmark | Gallery display numerals for motion-design pieces |

## Considered and left out

- **Orbitron** stays in the pack for the dashes that use it (GT7 Hood Pro's gear), but no set recommends it: its round-square digits blur at cap 30 and below.
- **VT323**: a fine CRT face, but Doto and DotGothic16 cover the Retro screens with real dot structure.
- **Bebas Neue, Oswald, Big Shoulders Display**: condensed display faces without tabular digits, already covered by Saira Condensed and Sofia Sans Extra Condensed.
- **Japanese mincho and gothic families** (Shippori Mincho, Zen Kaku Gothic): 5 to 10 MB each; DotGothic16 (2 MB) carries the JDM screens, and Noto Sans JP stays per cluster as Tesla ADAS ships it.

## How a dash uses it

```rust
use fh6_clusters::catalog::Category;
use fh6_clusters::common::type_sets::{TypeSet, TypeUse};

// In new(setup): once, never per frame.
let set = TypeSet::of(Category::Retro);
let faces = set.resolve(setup.fonts); // hero, figures, label, wordmark: the defaults, preloaded
let vfd = set
    .face("Doto")
    .map_or(faces.hero, |f| f.resolve_weight(setup.fonts, 600, TypeUse::Figures));
// Wide faces: tabular cells that fit the face's widest digit.
let fit = setup.fonts.tabular_fit_tracking(faces.figures, 0.02);
let rpm = TextStyle::new(faces.figures, 44.0).tabular().tracking(fit);
```

- `TypeSet::of(entry.category)` gives a dash its own category's set; `face("<family>")` takes another face of the set, and `TypeFace::resolve_weight` another shipped weight.
- A family that is not loaded (no `assets/`, an older pack) falls back to its use's token role (`TypeUse::role`: hero and figures → `Display`, label → `Text`, wordmark → `Wide`), so a dash always builds.
- The user's font choice still wins: when `input.fonts.display` differs from the display role a dash saw in `new()`, it uses that face for numerals (`docs/kit/README.md`, section 13).
- **Digits:** a speed is set by its ink (`TextStyle::set_figures`), rpm and power stand in cells as wide as the face's widest digit (`Fonts::tabular_tight`); see `docs/kit/README.md`.
- **Tabular fit:** the kit's plain tabular cell is 0.60 em for every face. `Fonts::tabular_fit_tracking(font, air)` returns the extra tracking that fits the face's widest digit (0 for most faces; 0.32 em for Unbounded 600, 0.33 for Audiowide, 0.24 for Monoton, 0.56 for Syne 800, measured from the font tables). The sheets print it per face.
- **Atlas budget:** each face a dash resolves rasterises its preload set (about 100 glyphs, roughly 0.35 Mtexel) into the shared 2048 x 4096 atlas. Keep a dash at six faces or fewer, counting the token roles it also uses.
- **Load cost** was about 2 s in the earlier release tests with 175 to 176 faces and up to 8 kerning threads. The 85-face pack took about as long on one thread. Glyphs are rasterised only for faces a dash uses.

## Review

`cargo run --release -p preview-export -- --fonts` (through `gpu-lock`) writes one 3840 x 2160 sheet per category to `mockups/fonts/`: per face the hero gear, the tabular hero speed with ghost cells, primary and secondary figures, a wordmark, a micro-label and the caption (family, weight, uses, tabular fit, reason). Review them at 1:1 with the `fh6-visual-review` skill's tiles and blur gate.

## Adding a face

1. Add a `pick(...)` line at the end of `FAMILIES` in `tools/asset-forge/src/sets/fonts.rs` (google/fonts folder, family, weights) and run `cargo run --release -p asset-forge -- build --set fonts`. Faces already in the pack come back byte-identical, because the commit is pinned.
2. Add the face to its category in `crates/fh6-clusters/src/common/type_sets.rs` (five per category at most) and to the table above, with the reason.
3. `cargo test -p fh6-clusters type_sets` checks that it ships under the OFL at its weight and draws all ten digits; render the sheets and review them.
