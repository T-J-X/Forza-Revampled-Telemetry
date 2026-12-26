//! Font pack: OFL faces from github.com/google/fonts, pinned to one commit, with each family's
//! `OFL.txt`, and `assets/fonts/fonts.json` describing files, weights, variable axes, the `wght`
//! instances the kit loads, roles, defaults, cap ratios and tabular-figure support (read from the
//! font tables). The token roles' faces plus the category type sets of `docs/design/fonts.md`.
use crate::ctx::{Ctx, Spec};
use crate::error::{io_err, tool_err, ForgeError, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::{net, svg};
use serde::Serialize;

/// The google/fonts commit every family is fetched from. Pinned, so a rebuild is byte-identical
/// and adding a family never moves the others to a newer upstream revision.
const GOOGLE_FONTS_SHA: &str = "06bfe0d62a98375cb09c942fa18e68bd32cff057";

/// One family of the pack.
struct Pick {
    /// Folder under `ofl/` in google/fonts.
    dir: &'static str,
    /// Family name.
    family: &'static str,
    /// Token roles (`data/design_tokens.json` `type.fonts`) this family is the face of.
    roles: &'static [&'static str],
    /// The weights shipped: a static family keeps only these files, a variable family lists them
    /// as the `wght` instances the kit loads (`instances` in `fonts.json`). Empty: every static
    /// file, and the kit's default instances (300, 400, 500, 600).
    weights: &'static [u16],
}

const fn pick(
    dir: &'static str,
    family: &'static str,
    roles: &'static [&'static str],
    weights: &'static [u16],
) -> Pick {
    Pick {
        dir,
        family,
        roles,
        weights,
    }
}

/// The pack. The first 17 are the Phase 6 pack; the rest are the category type sets
/// (`docs/design/fonts.md`, `fh6_clusters::common::type_sets`). New families go at the end, so
/// the faces already loaded keep their order.
const FAMILIES: &[Pick] = &[
    pick("sairacondensed", "Saira Condensed", &["display", "race"], &[]),
    pick("titilliumweb", "Titillium Web", &["text"], &[]),
    pick("saira", "Saira", &["light"], &[300, 400, 450, 500, 600, 700, 800]),
    pick("barlowsemicondensed", "Barlow Semi Condensed", &["dial"], &[]),
    pick("michroma", "Michroma", &["wide"], &[]),
    pick("chakrapetch", "Chakra Petch", &["tech"], &[]),
    pick("exo2", "Exo 2", &["fluid"], &[]),
    pick("b612mono", "B612 Mono", &["aviation"], &[]),
    pick("notosans", "Noto Sans", &["fallback"], &[300, 400, 500, 550, 600, 700]),
    pick("sairasemicondensed", "Saira Semi Condensed", &[], &[]),
    pick("barlowcondensed", "Barlow Condensed", &[], &[]),
    pick("orbitron", "Orbitron", &[], &[]),
    pick("rajdhani", "Rajdhani", &[], &[]),
    pick("oxanium", "Oxanium", &[], &[]),
    pick("teko", "Teko", &[], &[]),
    pick("sharetechmono", "Share Tech Mono", &[], &[]),
    pick("russoone", "Russo One", &[], &[]),
    // Category type sets (2026-11-29, docs/design/fonts.md).
    pick("intertight", "Inter Tight", &[], &[400, 600, 700, 800]),
    pick("inter", "Inter", &[], &[400, 500, 600, 700]),
    pick("archivonarrow", "Archivo Narrow", &[], &[400, 500, 600, 700]),
    pick("manrope", "Manrope", &[], &[400, 500, 600, 700]),
    pick("jost", "Jost", &[], &[300, 400, 500, 600, 800]),
    pick("bodonimoda", "Bodoni Moda", &[], &[500, 700]),
    pick("cinzel", "Cinzel", &[], &[400, 600]),
    pick("josefinsans", "Josefin Sans", &[], &[300, 400, 600]),
    pick(
        "sofiasansextracondensed",
        "Sofia Sans Extra Condensed",
        &[],
        &[500, 600, 700, 800],
    ),
    pick("robotocondensed", "Roboto Condensed", &[], &[400, 500, 600, 700]),
    pick("robotomono", "Roboto Mono", &[], &[400, 500, 600]),
    pick("doto", "Doto", &[], &[400, 600, 800]),
    pick("dotgothic16", "DotGothic16", &[], &[]),
    pick("audiowide", "Audiowide", &[], &[]),
    pick("monoton", "Monoton", &[], &[]),
    pick("geist", "Geist", &[], &[300, 400, 500, 600]),
    pick("albertsans", "Albert Sans", &[], &[300, 400, 500, 600, 700, 800]),
    pick("nunito", "Nunito", &[], &[400, 600, 700, 800]),
    pick("outfit", "Outfit", &[], &[300, 400, 500, 600]),
    pick("lexend", "Lexend", &[], &[300, 400, 500, 600]),
    pick("unbounded", "Unbounded", &[], &[400, 600, 800]),
    pick("syne", "Syne", &[], &[400, 600, 800]),
    pick("fraunces", "Fraunces", &[], &[300, 500, 700]),
    pick("bricolagegrotesque", "Bricolage Grotesque", &[], &[400, 600, 800]),
    pick("tomorrow", "Tomorrow", &[], &[400, 500, 600, 700]),
    pick("spacegrotesk", "Space Grotesk", &[], &[300, 400, 500, 600]),
    pick(
        "ibmplexsanscondensed",
        "IBM Plex Sans Condensed",
        &[],
        &[400, 500, 600, 700],
    ),
    pick("ibmplexmono", "IBM Plex Mono", &[], &[400, 500, 600]),
    pick("stixtwotext", "STIX Two Text", &[], &[400, 500, 600]),
];

#[derive(Serialize)]
struct Axis {
    tag: String,
    min: f32,
    default: f32,
    max: f32,
}

#[derive(Serialize)]
struct FontFile {
    file: String,
    weight: u16,
    style: &'static str,
    variable: bool,
    axes: Vec<Axis>,
}

#[derive(Serialize)]
struct Tnum {
    /// The GSUB table offers the `tnum` feature.
    feature: bool,
    /// Digits 0-9 already share one advance width by default.
    digits_monospaced: bool,
}

#[derive(Serialize)]
struct Family {
    id: String,
    family: String,
    dir: String,
    files: Vec<FontFile>,
    roles: Vec<String>,
    default: bool,
    cap_ratio: f32,
    tnum: Tnum,
    licence: &'static str,
    licence_file: String,
    source: String,
    /// The `wght` instances the kit loads from a variable file (empty: its default set).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    instances: Vec<u16>,
}

/// Builds the font pack.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let list: Vec<&str> = FAMILIES.iter().map(|f| f.dir).collect();
    let fp = fingerprint(&[
        b"fonts-v2",
        GOOGLE_FONTS_SHA.as_bytes(),
        list.join(",").as_bytes(),
        include_bytes!("fonts.rs"),
    ]);
    ctx.job("fonts/pack", &fp, |ctx| {
        let agent = ctx.agent();
        let sha = GOOGLE_FONTS_SHA;
        println!("    google/fonts @ {sha}");
        let mut families = Vec::new();
        for Pick { dir, family, roles, weights } in FAMILIES {
            let listing = net::get_json(&agent, &format!("https://api.github.com/repos/google/fonts/contents/ofl/{dir}?ref={sha}"))?;
            let entries = listing.as_array().ok_or_else(|| tool_err("github", format!("no listing for {dir}")))?;
            let id = family.to_lowercase().replace(' ', "-");
            let rel_dir = format!("assets/fonts/{id}");
            let abs_dir = ctx.abs(&rel_dir);
            std::fs::create_dir_all(&abs_dir).map_err(|e| io_err(&abs_dir, e))?;
            let source = format!("https://github.com/google/fonts/tree/{sha}/ofl/{dir}");
            let mut files = Vec::new();
            let mut cap_ratio = 0.7;
            let mut tnum = Tnum { feature: false, digits_monospaced: false };
            let mut licence_file = String::new();
            let mut preview: Option<(String, String, String, Vec<u8>)> = None;
            for e in entries {
                let name = e["name"].as_str().unwrap_or_default();
                let want_font = name.ends_with(".ttf") && !name.contains("Italic");
                let want_licence = name == "OFL.txt";
                if !(want_font || want_licence) {
                    continue;
                }
                let url = format!("https://raw.githubusercontent.com/google/fonts/{sha}/ofl/{dir}/{}", net::encode(name).replace("%5B", "[").replace("%5D", "]").replace("%2C", ","));
                let bytes = net::get_bytes(&agent, &url)?;
                let rel = format!("{rel_dir}/{name}");
                if want_licence {
                    img::write_file(&ctx.abs(&rel), &bytes)?;
                    licence_file = rel.clone();
                    ctx.file(&format!("fonts/pack/{id}/licence"), &rel, "text".into(), font_spec(family, &source, "licence"), None)?;
                    continue;
                }
                let face = ttf_parser::Face::parse(&bytes, 0).map_err(|e| ForgeError::Image { path: rel.clone(), message: e.to_string() })?;
                // A static file outside the family's weights is not shipped.
                if !face.is_variable() && !weights.is_empty() && !weights.contains(&face.weight().to_number()) {
                    continue;
                }
                img::write_file(&ctx.abs(&rel), &bytes)?;
                let axes: Vec<Axis> = face
                    .variation_axes()
                    .into_iter()
                    .map(|a| Axis { tag: a.tag.to_string(), min: a.min_value, default: a.def_value, max: a.max_value })
                    .collect();
                let upem = f32::from(face.units_per_em());
                if let Some(cap) = face.capital_height() {
                    cap_ratio = f32::from(cap) / upem;
                }
                tnum = Tnum { feature: has_tnum(&face), digits_monospaced: digits_monospaced(&face) };
                files.push(FontFile {
                    file: name.to_owned(),
                    weight: face.weight().to_number(),
                    style: if face.is_italic() { "italic" } else { "normal" },
                    variable: !axes.is_empty(),
                    axes,
                });
                let file_id = format!("fonts/pack/{id}/{}", name.trim_end_matches(".ttf"));
                let dims = format!("{} glyphs", face.number_of_glyphs());
                let is_regular = name.contains("Regular") || name.contains('[') || preview.is_none();
                if is_regular {
                    preview = Some((file_id.clone(), rel.clone(), dims.clone(), bytes.clone()));
                }
                ctx.file(&file_id, &rel, dims, font_spec(family, &source, "font"), None)?;
            }
            if files.is_empty() {
                return Err(tool_err("fonts", format!("no upright TTF in ofl/{dir}")));
            }
            files.sort_by_key(|f| f.weight);
            // Specimen thumbnail for the contact sheet, rendered from the font itself.
            if let Some((file_id, rel, dims, bytes)) = preview {
                let thumb = specimen(family, &bytes)?;
                ctx.file(&file_id, &rel, dims, font_spec(family, &source, "font"), Some(&thumb))?;
            }
            let is_default = roles.contains(&"display") || roles.contains(&"text");
            let instances = if files.iter().any(|f| f.variable) { weights.to_vec() } else { Vec::new() };
            families.push(Family {
                id,
                family: (*family).to_owned(),
                dir: rel_dir.trim_start_matches("assets/").to_owned(),
                files,
                roles: roles.iter().map(|r| (*r).to_owned()).collect(),
                default: is_default,
                cap_ratio: (cap_ratio * 1000.0).round() / 1000.0,
                tnum,
                licence: "OFL-1.1",
                licence_file: licence_file.trim_start_matches("assets/").to_owned(),
                source,
                instances,
            });
        }
        let doc = serde_json::json!({
            "version": 1,
            "doc": "Font pack for FH6 WheelDash (asset-forge). Paths are relative to assets/. Roles match data/design_tokens.json type.fonts. Digits are always drawn with a fixed advance by fh6-kit; tnum tells whether the face can do it natively. Users may add their own fonts.",
            "source_commit": format!("google/fonts@{sha}"),
            "defaults": { "display": "saira-condensed", "text": "titillium-web", "race": "saira-condensed", "light": "saira", "dial": "barlow-semi-condensed", "wide": "michroma", "tech": "chakra-petch", "fluid": "exo-2", "aviation": "b612-mono", "fallback": "noto-sans" },
            "families": families,
        });
        let text = serde_json::to_string_pretty(&doc).map_err(|source| ForgeError::Json { context: "fonts.json".into(), source })? + "\n";
        let rel = "assets/fonts/fonts.json";
        img::write_file(&ctx.abs(rel), text.as_bytes())?;
        ctx.file("fonts/pack/fonts_json", rel, format!("{} families", FAMILIES.len()), font_spec("all", "asset-forge", "data").licence("MIT (asset-forge)"), None)?;
        Ok(())
    })
}

fn font_spec(family: &str, source: &str, kind: &'static str) -> Spec {
    let clusters: &'static str = "all clusters (type roles in data/design_tokens.json), OSD, configurator";
    Spec::new("fonts", kind, format!("{family}: {source}"), clusters)
        .space("n/a")
        .licence("OFL-1.1")
}

fn has_tnum(face: &ttf_parser::Face<'_>) -> bool {
    let tag = ttf_parser::Tag::from_bytes(b"tnum");
    face.tables()
        .gsub
        .is_some_and(|g| g.features.into_iter().any(|f| f.tag == tag))
}

fn digits_monospaced(face: &ttf_parser::Face<'_>) -> bool {
    let adv: Vec<u16> = ('0'..='9')
        .filter_map(|c| face.glyph_index(c).and_then(|g| face.glyph_hor_advance(g)))
        .collect();
    adv.len() == 10 && adv.iter().all(|a| *a == adv[0])
}

/// A specimen image: the family name and "4 128 km/h" drawn with the font through resvg.
fn specimen(family: &str, bytes: &[u8]) -> Result<Img> {
    let mut opt = svg::options(&[]);
    std::sync::Arc::make_mut(&mut opt.fontdb).load_font_data(bytes.to_vec());
    let text = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="400"><rect width="1200" height="400" fill="#000000"/><text x="40" y="170" font-family="{family}" font-size="150" fill="#FFFFFF">4 128 km/h</text><text x="44" y="320" font-family="{family}" font-size="72" fill="#9AA4B2">{family}</text></svg>"##
    );
    let tree = svg::parse(text.as_bytes(), &opt, family)?;
    svg::render_longest(&tree, 1200, family)
}
