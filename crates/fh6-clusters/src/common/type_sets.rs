//! Category type sets: the OFL faces that fit each catalog [`Category`] (TJX, 2026-11-29: "a lot
//! of fonts suck ass, we should have multiple that fit each category"). The choice and the reason
//! for every face are in `docs/design/fonts.md`; the files are in `assets/fonts/` (asset-forge's
//! font pack, licences in `assets/ASSETS.md`).
//!
//! A dash picks its faces from its category's set when it is built:
//!
//! ```ignore
//! use fh6_clusters::common::type_sets::{TypeSet, TypeUse};
//! let set = TypeSet::of(Category::Retro);
//! let faces = set.resolve(setup.fonts); // hero, figures, label, wordmark: the set's defaults
//! let vfd = set.face("Doto").map_or(faces.hero, |f| f.resolve(setup.fonts, TypeUse::Hero));
//! ```
//!
//! Every lookup falls back to the token role of its use ([`TypeUse::role`]) when the family is not
//! loaded (no `assets/`, or an older pack), so a dash never fails to build for a missing face.
//! Lookups and the glyph preload happen at build time only, never per frame.
use crate::catalog::Category;
use fh6_kit::{FontId, FontRole, Fonts};

/// What a face does in a dash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeUse {
    /// The hero gear and the hero speed (rank 1–2).
    Hero,
    /// Tabular figures: rpm, temperatures, lap times, secondary metrics.
    Figures,
    /// Micro-labels and units.
    Label,
    /// The brand or custom-name wordmark, sparse caps.
    Wordmark,
}

impl TypeUse {
    /// Every use.
    pub const ALL: [TypeUse; 4] = [TypeUse::Hero, TypeUse::Figures, TypeUse::Label, TypeUse::Wordmark];

    /// The token role a lookup falls back to when the family is not loaded.
    #[must_use]
    pub const fn role(self) -> FontRole {
        match self {
            TypeUse::Hero | TypeUse::Figures => FontRole::Display,
            TypeUse::Label => FontRole::Text,
            TypeUse::Wordmark => FontRole::Wide,
        }
    }
}

/// One face of a category's set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeFace {
    /// The family, as `assets/fonts/fonts.json` names it.
    pub family: &'static str,
    /// Its working weight in this category (the pack ships it).
    pub weight: u16,
    /// What it is chosen for, first use first.
    pub uses: &'static [TypeUse],
    /// Why it fits (one line; the full reason is in `docs/design/fonts.md`).
    pub why: &'static str,
}

impl TypeFace {
    /// True when the face is chosen for `use_`.
    #[must_use]
    pub fn is_for(&self, use_: TypeUse) -> bool {
        self.uses.contains(&use_)
    }

    /// The loaded face at the working weight, its preload rasterised; `fallback`'s token role
    /// when the family is not loaded.
    pub fn resolve(&self, fonts: &mut Fonts, fallback: TypeUse) -> FontId {
        self.resolve_weight(fonts, self.weight, fallback)
    }

    /// [`TypeFace::resolve`] at another weight (the nearest the pack ships).
    pub fn resolve_weight(&self, fonts: &mut Fonts, weight: u16, fallback: TypeUse) -> FontId {
        match fonts.find(self.family, weight, false) {
            Some(id) => {
                fonts.ensure_preloaded(id);
                id
            }
            None => fonts.role(fallback.role()),
        }
    }
}

/// The faces a dash resolved from its category's set, one per use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryFaces {
    /// Hero gear and speed.
    pub hero: FontId,
    /// Tabular figures.
    pub figures: FontId,
    /// Labels and units.
    pub label: FontId,
    /// Wordmark.
    pub wordmark: FontId,
}

/// A category's type set: three to five faces, in order of preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeSet {
    /// The category.
    pub category: Category,
    /// The faces; the first face for a use is that use's default.
    pub faces: &'static [TypeFace],
}

impl TypeSet {
    /// The set of `category`.
    #[must_use]
    pub fn of(category: Category) -> &'static TypeSet {
        match category {
            Category::Supercar => &SUPERCAR,
            Category::Hypercar => &HYPERCAR,
            Category::Motorsport => &MOTORSPORT,
            Category::Retro => &RETRO,
            Category::LiquidGlass => &LIQUID_GLASS,
            Category::AppleVision => &APPLE_VISION,
            Category::Psychedelic => &PSYCHEDELIC,
            Category::SciFi => &SCI_FI,
            Category::Abstract => &ABSTRACT,
        }
    }

    /// The face of `family` in this set (case-insensitive), if the set has it.
    #[must_use]
    pub fn face(&self, family: &str) -> Option<&'static TypeFace> {
        self.faces.iter().find(|f| f.family.eq_ignore_ascii_case(family))
    }

    /// The faces chosen for `use_`, default first.
    pub fn faces_for(&self, use_: TypeUse) -> impl Iterator<Item = &'static TypeFace> {
        self.faces.iter().filter(move |f| f.is_for(use_))
    }

    /// The default face for `use_`: the first that lists it (every set covers every use).
    #[must_use]
    pub fn default_for(&self, use_: TypeUse) -> Option<&'static TypeFace> {
        self.faces_for(use_).next()
    }

    /// The default face of every use, loaded and preloaded (token roles where a family is
    /// missing). Call at build time.
    pub fn resolve(&self, fonts: &mut Fonts) -> CategoryFaces {
        let mut pick = |use_: TypeUse| match self.default_for(use_) {
            Some(face) => face.resolve(fonts, use_),
            None => fonts.role(use_.role()),
        };
        CategoryFaces {
            hero: pick(TypeUse::Hero),
            figures: pick(TypeUse::Figures),
            label: pick(TypeUse::Label),
            wordmark: pick(TypeUse::Wordmark),
        }
    }
}

use TypeUse::{Figures, Hero, Label, Wordmark};

const fn face(family: &'static str, weight: u16, uses: &'static [TypeUse], why: &'static str) -> TypeFace {
    TypeFace {
        family,
        weight,
        uses,
        why,
    }
}

/// Supercar: road-car OEM screens (MBUX, Porsche, McLaren, Lamborghini, Lexus).
pub const SUPERCAR: TypeSet = TypeSet {
    category: Category::Supercar,
    faces: &[
        face(
            "Inter Tight",
            700,
            &[Hero, Figures],
            "OEM neo-grotesque display cut with tabular figures: MBUX-grade hero numerals",
        ),
        face(
            "Archivo Narrow",
            600,
            &[Figures, Hero],
            "narrow grotesque for slim Porsche and McLaren readouts that fit tight pods",
        ),
        face(
            "Saira",
            400,
            &[Figures],
            "the shipped light numeral face for floating secondary figures",
        ),
        face(
            "Manrope",
            600,
            &[Label],
            "modern geometric labels with open apertures, legible at cap 16",
        ),
        face(
            "Michroma",
            400,
            &[Wordmark],
            "wide extended caps for the brand or custom-name wordmark",
        ),
    ],
};

/// Hypercar: instruments shown as machinery and horology (Bugatti, Pagani, Koenigsegg, T.50).
pub const HYPERCAR: TypeSet = TypeSet {
    category: Category::Hypercar,
    faces: &[
        face(
            "Jost",
            500,
            &[Hero, Figures],
            "Futura-lineage geometric: the watch and aviation dial numeral",
        ),
        face(
            "Bodoni Moda",
            700,
            &[Hero],
            "high-contrast Didone numerals for horology hero digits, cap 84 and up only",
        ),
        face(
            "Barlow Semi Condensed",
            600,
            &[Figures],
            "the shipped DIN-like dial numeral for chapter rings and sub-dials",
        ),
        face(
            "Josefin Sans",
            600,
            &[Label],
            "1920s geometric caps for engraved-plate labels",
        ),
        face(
            "Cinzel",
            600,
            &[Wordmark],
            "Roman inscriptional caps for marque wordmarks and bezel engraving",
        ),
    ],
};

/// Motorsport: race, drift and track tools and sim overlays (Bosch DDU, GT7, pit wall).
pub const MOTORSPORT: TypeSet = TypeSet {
    category: Category::Motorsport,
    faces: &[
        face(
            "Saira Condensed",
            700,
            &[Hero, Figures, Wordmark],
            "the shipped race default: bold condensed gear and values",
        ),
        face(
            "Sofia Sans Extra Condensed",
            700,
            &[Hero, Figures],
            "extra-condensed DIN-like figures for dense data-logger pages",
        ),
        face(
            "Roboto Condensed",
            600,
            &[Figures, Label],
            "the logger-screen grotesque with native tabular figures",
        ),
        face(
            "Roboto Mono",
            500,
            &[Figures],
            "monospaced timing tables: lap, sector and delta columns line up",
        ),
        face(
            "Barlow Condensed",
            600,
            &[Label],
            "the shipped condensed label face for channel names",
        ),
    ],
};

/// Retro: heritage dials and the electronics of the 1970s to 1990s (VFD, MFD, synthwave).
pub const RETRO: TypeSet = TypeSet {
    category: Category::Retro,
    faces: &[
        face(
            "Doto",
            800,
            &[Hero, Figures],
            "dot-matrix VFD figures (5x7-style dots); the procedural 7-segment stays in common::seg7",
        ),
        face(
            "DotGothic16",
            400,
            &[Figures, Label],
            "JDM MFD dot gothic with kana: R34 and GT-R multi-function screens",
        ),
        face(
            "Barlow Semi Condensed",
            600,
            &[Hero, Figures],
            "DIN-like heritage dial numerals for 1970s analog clusters",
        ),
        face(
            "Audiowide",
            400,
            &[Wordmark, Label],
            "1980s techno extended caps for model badges and labels",
        ),
        face(
            "Monoton",
            400,
            &[Wordmark],
            "inline neon-tube caps for synthwave wordmarks only, never figures",
        ),
    ],
};

/// Liquid Glass: clear optical glass over OLED black.
pub const LIQUID_GLASS: TypeSet = TypeSet {
    category: Category::LiquidGlass,
    faces: &[
        face(
            "Saira",
            500,
            &[Hero, Figures],
            "the pilot's floating numeral face, magnified under glass domes",
        ),
        face(
            "Inter Tight",
            600,
            &[Hero],
            "SF-like tight display grotesque for hero figures under a lens",
        ),
        face(
            "Inter",
            500,
            &[Figures, Label],
            "the closest OFL match to San Francisco text, tabular figures",
        ),
        face(
            "Geist",
            400,
            &[Figures, Label],
            "precise neo-grotesque with crisp terminals for etched figures",
        ),
        face(
            "Albert Sans",
            500,
            &[Wordmark, Label],
            "soft geometric wordmark that does not fight the glass rims",
        ),
    ],
};

/// Apple Vision: spatial displays in the manner of visionOS and CarPlay.
pub const APPLE_VISION: TypeSet = TypeSet {
    category: Category::AppleVision,
    faces: &[
        face(
            "Nunito",
            700,
            &[Hero, Figures],
            "rounded terminals like SF Rounded for spatial numerals",
        ),
        face(
            "Outfit",
            500,
            &[Hero, Wordmark],
            "clean geometric display for floating panels and wordmarks",
        ),
        face(
            "Lexend",
            400,
            &[Label, Figures],
            "widened spacing designed for reading speed: glance labels",
        ),
        face(
            "Inter",
            500,
            &[Label, Figures],
            "SF-like UI text shared with Liquid Glass",
        ),
        face(
            "B612 Mono",
            400,
            &[Figures],
            "Airbus cockpit face for AR and windshield HUD symbology",
        ),
    ],
};

/// Psychedelic: living patterns from real physics and geometry.
pub const PSYCHEDELIC: TypeSet = TypeSet {
    category: Category::Psychedelic,
    faces: &[
        face(
            "Unbounded",
            600,
            &[Hero, Wordmark],
            "wide rounded display numerals that hold their own over moving fields",
        ),
        face("Exo 2", 500, &[Figures, Hero], "the shipped fluid numeral face"),
        face(
            "Syne",
            800,
            &[Wordmark],
            "art-gallery extended extremes for the wordmark; too wide for figures at 800",
        ),
        face(
            "Bricolage Grotesque",
            600,
            &[Label, Figures],
            "characterful grotesque labels with ink traps",
        ),
        face(
            "Fraunces",
            500,
            &[Wordmark],
            "1970s soft serif for a psychedelic-poster wordmark",
        ),
    ],
};

/// Sci-Fi: film props and real hardware that looks like the future (HMD, ADAS, warp core).
pub const SCI_FI: TypeSet = TypeSet {
    category: Category::SciFi,
    faces: &[
        face(
            "Tomorrow",
            600,
            &[Hero, Figures],
            "squared techno grotesque, readable where Orbitron is not",
        ),
        face(
            "Oxanium",
            600,
            &[Hero, Figures, Wordmark],
            "the shipped squared face with monospaced digits",
        ),
        face(
            "Space Grotesk",
            500,
            &[Figures, Label],
            "engineered grotesque for telemetry columns",
        ),
        face("Chakra Petch", 500, &[Label], "the shipped tech role: chamfered labels"),
        face(
            "B612 Mono",
            400,
            &[Figures],
            "cockpit-certified mono for helmet-display symbology",
        ),
    ],
};

/// Abstract: Apple-style motion design and pure mathematics.
pub const ABSTRACT: TypeSet = TypeSet {
    category: Category::Abstract,
    faces: &[
        face(
            "Jost",
            400,
            &[Hero, Figures, Wordmark],
            "pure geometric forms that match circle, spiral and golden-angle figures",
        ),
        face(
            "IBM Plex Sans Condensed",
            500,
            &[Figures, Label],
            "technical condensed figures for annotation",
        ),
        face(
            "IBM Plex Mono",
            400,
            &[Figures, Label],
            "monospaced data and equation labels",
        ),
        face(
            "STIX Two Text",
            500,
            &[Label, Wordmark],
            "the mathematics serif of journals for Lorenz, Hopf and tiling names",
        ),
        face(
            "Syne",
            600,
            &[Hero, Wordmark],
            "gallery display numerals for motion-design pieces",
        ),
    ],
};

/// Every set, in TJX's category order.
pub const ALL: [&TypeSet; 9] = [
    &SUPERCAR,
    &HYPERCAR,
    &MOTORSPORT,
    &RETRO,
    &LIQUID_GLASS,
    &APPLE_VISION,
    &PSYCHEDELIC,
    &SCI_FI,
    &ABSTRACT,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn pack() -> serde_json::Value {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/fonts.json");
        let bytes = std::fs::read(&path).expect("assets/fonts/fonts.json");
        serde_json::from_slice(&bytes).expect("fonts.json parses")
    }

    #[test]
    fn every_category_has_a_set_of_three_to_five_faces_covering_every_use() {
        for category in Category::ALL {
            let set = TypeSet::of(category);
            assert_eq!(set.category, category);
            assert!(
                (3..=5).contains(&set.faces.len()),
                "{category:?}: {} faces",
                set.faces.len()
            );
            for use_ in TypeUse::ALL {
                assert!(set.default_for(use_).is_some(), "{category:?} has no {use_:?} face");
            }
            for (i, f) in set.faces.iter().enumerate() {
                assert!(!f.uses.is_empty() && !f.why.is_empty(), "{category:?} {}", f.family);
                assert!(
                    set.faces[..i].iter().all(|g| !g.family.eq_ignore_ascii_case(f.family)),
                    "{category:?} lists {} twice",
                    f.family
                );
            }
        }
        assert_eq!(ALL.len(), Category::ALL.len());
    }

    #[test]
    fn every_face_ships_in_the_pack_under_the_ofl_at_its_working_weight() {
        let pack = pack();
        let families = pack["families"].as_array().expect("families");
        for set in ALL {
            for f in set.faces {
                let fam = families
                    .iter()
                    .find(|x| x["family"].as_str() == Some(f.family))
                    .unwrap_or_else(|| panic!("{} is not in fonts.json", f.family));
                assert_eq!(fam["licence"].as_str(), Some("OFL-1.1"), "{}", f.family);
                let files = fam["files"].as_array().expect("files");
                let variable = files.iter().any(|x| x["variable"].as_bool() == Some(true));
                let shipped: Vec<u64> = if variable {
                    let listed: Vec<u64> = fam["instances"]
                        .as_array()
                        .map(|a| a.iter().filter_map(serde_json::Value::as_u64).collect())
                        .unwrap_or_default();
                    if listed.is_empty() {
                        vec![300, 400, 500, 600]
                    } else {
                        listed
                    }
                } else {
                    files.iter().filter_map(|x| x["weight"].as_u64()).collect()
                };
                assert!(
                    shipped.contains(&u64::from(f.weight)),
                    "{} {} is not shipped ({shipped:?})",
                    f.family,
                    f.weight
                );
            }
        }
    }

    #[test]
    fn every_face_loads_from_the_pack_at_its_working_weight_with_digits() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let mut fonts = Fonts::new().expect("embedded fallback");
        let started = std::time::Instant::now();
        let loaded = fonts.load_dir(&dir).expect("assets/fonts");
        let load_ms = started.elapsed().as_secs_f64() * 1e3;
        println!("pack: {} faces in {load_ms:.0} ms", loaded.len());
        assert!(loaded.len() < fh6_kit::text::MAX_FACES, "{} faces", loaded.len());
        for set in ALL {
            for f in set.faces {
                let id = f.resolve(&mut fonts, f.uses[0]);
                let desc = fonts.desc(id).expect("loaded face");
                assert!(
                    desc.family.eq_ignore_ascii_case(f.family),
                    "{}: got {}",
                    f.family,
                    desc.family
                );
                assert_eq!(desc.weight, f.weight, "{}", f.family);
                // Every face draws all ten digits: tabular figures need them.
                let style = fh6_kit::TextStyle::new(id, 100.0);
                for d in '0'..='9' {
                    let mut buf = [0u8; 4];
                    let w = fonts.measure(d.encode_utf8(&mut buf), &style).width;
                    assert!(w > 1.0, "{} has no glyph for {d}", f.family);
                }
            }
        }
    }

    #[test]
    fn a_missing_family_falls_back_to_the_token_role() {
        let mut fonts = Fonts::new().expect("embedded fallback");
        let faces = TypeSet::of(Category::Retro).resolve(&mut fonts);
        assert_eq!(faces.hero, fonts.role(FontRole::Display));
        assert_eq!(faces.label, fonts.role(FontRole::Text));
        assert_eq!(faces.wordmark, fonts.role(FontRole::Wide));
    }
}
