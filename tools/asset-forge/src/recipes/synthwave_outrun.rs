//! R4 Synthwave Outrun hardware. The eye, key, spherical deposit and glass
//! stay in register when the outer moulding is hidden. The lamp groups are
//! separate from each daylight key so no warning is baked into a plate.
mod materials;
mod tube;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::ship::{self, Ship};
use crate::hero::Scene;
use crate::img::{self, Img};
use materials::DASH;
use std::path::Path;
use tube::{View, VIEWS};

// Keep the production master and all three emission returns at capture
// exposure. Only daylight keys use the same exposure as the tube study.
const DAYLIGHT: f32 = 1.2;
// The lower corners reflect a strip in a small area on the smooth ABS.
// Keep the film knee and leave headroom for dithering that reflection.
const WALL_LIMIT: f32 = 0.196;
const DIR: &str = "assets/clusters/synthwave_outrun";
const GROUPS: [&str; 3] = ["dome", "cheeks", "sill"];

/// Reduce before splitting. The box integrates linear light times coverage,
/// and the split puts the remaining coverage into the value just once.
/// An sRGB grey channel is sufficient for an additive field on black.
fn returns(raw: &Img, size: (u32, u32)) -> Result<[Img; 3]> {
    if (raw.w as u32, raw.h as u32) != size || raw.c < 3 || !raw.w.is_multiple_of(2) || !raw.h.is_multiple_of(2) {
        return Err(tool_err("Synthwave", "expected a double-size RGB light pass"));
    }
    let lights = img::split_groups(&img::box_down(raw, 2)).map(|im| im.to_channels(1));
    for (label, im) in GROUPS.into_iter().zip(&lights) {
        if !im.data.iter().any(|v| *v >= 1. / 65535.) || !im.data.iter().all(|v| v.is_finite()) {
            return Err(tool_err(
                "Synthwave",
                format!("missing or invalid reflection from {label}"),
            ));
        }
    }
    Ok(lights)
}

fn lamps(ctx: &Ctx, view: View, scene: &Scene, stem: &str, dir: &Path) -> Result<Vec<String>> {
    let out = scene.render(&ctx.paths, dir)?;
    let path = out
        .emission
        .as_deref()
        .ok_or_else(|| tool_err("Synthwave", "expected emission.png"))?;
    let lights = view.wall_returns(&img::load(path)?)?;
    let job = format!("hero_{}", scene.name);
    let store = match &ctx.paths.masters {
        Some(dir) => dir.clone(),
        None => crate::lane::masters_dir(DASH)?,
    };
    // Fresh renders with --masters have already been saved. Cache hits
    // and runs without that flag must keep their masters as well.
    if ctx.paths.masters.is_none() || !store.join(crate::lane::safe_name(&job)).join("emission.png").is_file() {
        crate::lane::sink_dir(&store, &job, dir)?;
    }
    let mut rows = Vec::new();
    for (label, im) in GROUPS.into_iter().zip(lights) {
        let name = format!("{stem}_{label}.png");
        let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{name}")), true, true)?;
        rows.push(format!(
            "| `{name}` | 16-bit grey, additive | {}x{} | {bytes} B | blender:hero (Cycles {} samples, seed 0, `{job}/emission.png`, linear 2x2 area average) | MIT (asset-forge) | light on the return from {label} |",
            im.w,im.h,scene.samples));
    }
    Ok(rows)
}

fn ledger(rows: &[String]) -> String {
    format!(
        "# Synthwave Outrun R4 hardware\n\n\
    Build with `asset-forge --masters synthwave_outrun build --set synthwave_outrun`. \
    The cockpit cabinet, hood visor and small case each have a second set ending in `_rim`. \
    The glass and phosphor stay in the same place when the outer moulding is hidden. \
    Keys 0, 1 and 2 are the centre, left and right studio views. \
    The dome, cheeks and sill maps are separate returns from the sun, horizon and gear. \
    Only the moulding is visible to the camera in these three maps.\n\n\
    The 4096 px P22 deposit and ABS finish are in `masters/r4f` with their original 1024 px bases and vet records. \
    The recipe in `materials.rs` uses SDXL Base 1.0 and Refiner 1.0 with 4x-UltraSharp, \
    seeds {} and {} respectively, CreativeML Open RAIL++-M. \
    The two 16-bit relief maps keep local detail from an 8 px radius around each texel. \
    The three daylight keys get {DAYLIGHT:+.1} stops before the film knee. \
    The glossy ABS return uses roughness 0.17 and specular level {:.2} in daylight and in all three lamp groups. \
    The corners roll off towards {WALL_LIMIT:.3} in linear light. Lamp returns stay at 0 EV. \
    The key moves 1.25 degrees each way, keeping one window on the curved glass. \
    Both slot masks are computed from one staggered triad and the measured scan profile.\n\n\
    | File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n\
    |---|---|---|---|---|---|---|\n{}\n",
        materials::P22.seed,
        materials::ABS.seed,
        tube::RETURN_SPEC,
        rows.join("\n")
    )
}

fn daylight<'a>(stem: &'a str, what: &'a str) -> Ship<'a> {
    let mut spec = Ship::new(DASH, stem, what).film().gain(DAYLIGHT);
    spec.roll_off = Some((ship::FILM_KNEE.0, WALL_LIMIT));
    spec
}

fn stems(view: View) -> [String; 2] {
    let name = view.label();
    [name.to_owned(), format!("{name}_rim")]
}

/// Material and single-key studies never write to the shipping tree.
/// Select a stem for a bounded production job. Only the complete cached
/// pass can publish the manifest for all six sets.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let selection = ctx.only.as_deref();
    match selection {
        Some(job @ ("stock" | "powder" | "plastic" | "mask-proof")) => return materials::prepare(ctx, job),
        Some(job @ ("case-look" | "case-views" | "case-rims" | "case-light" | "case-rim-light")) => {
            return tube::study(ctx, job)
        }
        Some(job) if !VIEWS.into_iter().flat_map(stems).any(|s| s == job) => {
            return Err(tool_err("Synthwave", format!("unknown set {job}")))
        }
        _ => {}
    }
    let stock = materials::checked(ctx)?;
    let scratch = ctx.scratch(DASH)?.join("r4g");
    let dest = ctx.abs(DIR);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let mut rows = Vec::new();
    for view in VIEWS {
        for (index, stem) in stems(view).into_iter().enumerate() {
            if selection.is_some_and(|job| job != stem) {
                continue;
            }
            let (scene, what) = if index == 0 {
                (view.scene(&stock), "ABS moulding, inner rim and curved tube")
            } else {
                (view.rim(&stock), "inner rim and curved tube")
            };
            let dir = scratch.join(&stem);
            let beauty = scene.render(&ctx.paths, &dir.join("plate"))?;
            let spec = daylight(&stem, what);
            rows.extend(ship::ship(ctx, &scene, &beauty, &spec)?);
            rows.extend(lamps(ctx, view, &view.light(scene), &stem, &dir.join("light"))?);
        }
    }
    if selection.is_none() {
        for (label, drive) in materials::FIELDS {
            let tile = materials::display_mask(drive);
            let name = format!("slot_{label}.png");
            let bytes = img::save_png(&tile, &dest.join(&name), false, true)?;
            rows.push(format!("| `{name}` | RGB multiplier, tileable | {}x{} | {bytes} B | computed: materials::display_mask({drive}) | MIT (asset-forge) | {label} scans |",tile.w,tile.h));
        }
        img::write_file(&dest.join("ASSETS.md"), ledger(&rows).as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn hardware_and_light_masters_pair_without_sharing_a_file() {
        let mut jobs = BTreeSet::new();
        let mut outputs = BTreeSet::new();
        let stock = Path::new("stock");
        for view in VIEWS {
            for (stem, scene) in stems(view).into_iter().zip([view.scene(stock), view.rim(stock)]) {
                let (w, h) = scene.frame.resolution();
                let size = match view {
                    View::Cockpit => (2880, 1120),
                    View::Hood => (3520, 800),
                    View::Compact => (2400, 1080),
                };
                assert_eq!((w, h), size);
                assert_eq!(scene.samples, 320);
                assert_eq!(scene.rigs().len(), 3);
                assert!(scene.passes.beauty && scene.passes.swing && !scene.passes.emission);
                let capture = scene.rig.exposure;
                let spec = daylight(&stem, "tube");
                assert_eq!(capture + spec.gain, -3.3);
                let frame = scene.frame;
                let eye = scene.eye;
                assert!(jobs.insert(scene.name.clone()));
                let light = view.light(scene);
                assert!(!light.passes.beauty && light.passes.emission);
                assert_eq!(light.frame, frame);
                assert_eq!(light.eye, eye);
                // light_pass uses a neutral rig for the self-lit returns.
                assert_eq!(light.rig.exposure, 0.0);
                assert_eq!(light.samples, 320);
                assert!(jobs.insert(light.name));
                for group in ["k0", "k1", "k2"].into_iter().chain(GROUPS) {
                    assert!(outputs.insert(format!("{stem}_{group}.png")));
                }
            }
        }
        assert_eq!(jobs.len(), 12);
        assert_eq!(outputs.len(), 36);
    }

    #[test]
    fn the_wall_keeps_its_dark_tones_and_softens_the_strip_reflection() {
        let (knee, cap) = daylight("visor", "tube").roll_off.unwrap();
        assert_eq!(knee, ship::FILM_KNEE.0);
        let levels = [0.02, 0.10, 0.12, 0.18, 0.28, 0.40, 0.60];
        let mut strip = Img::from_fn(levels.len(), 1, 4, |x, _| {
            let v = img::srgb_encode(levels[x]);
            [v, v, v, 0.75]
        });
        img::cap_highlights(&mut strip, knee, cap);
        let mut last = 0.;
        for (x, source) in levels.into_iter().enumerate() {
            let y = img::srgb_decode(strip.get(x, 0, 0));
            assert!(y > last && y < 0.20);
            if source <= knee {
                assert!((y - source).abs() < 1e-5);
            } else {
                assert!(y < source);
            }
            assert_eq!(strip.get(x, 0, 3), 0.75);
            last = y;
        }
    }

    #[test]
    fn a_translucent_return_has_coverage_applied_once_in_linear_light() {
        let rgb = [
            [1., 0., 0., 0.50],
            [0., 1., 0., 0.25],
            [0., 0., 1., 1.],
            [1., 1., 1., 0.],
        ];
        let raw = Img::from_fn(2, 2, 4, |x, y| rgb[2 * y + x]);
        for (field, expected) in returns(&raw, (2, 2)).unwrap().iter().zip([0.125, 0.0625, 0.25]) {
            assert_eq!((field.w, field.h, field.c), (1, 1, 1));
            let encoded = field.get(0, 0, 0);
            assert!((img::srgb_decode(encoded) - expected).abs() < 1e-5);
        }
        assert!(returns(&raw, (4, 4)).is_err());
        let erroneous = Img::from_fn(2, 2, 4, |_, _| [1., 1., 0., 1.]);
        assert!(returns(&erroneous, (2, 2)).is_err());
    }

    #[test]
    fn ledger_tracks_the_stock_seeds_and_the_rendered_rows() {
        let body = ledger(&["| cabinet_k0.png |".into(), "| small_rim_sill.png |".into()]);
        for name in [
            "masters/r4f",
            "224031",
            "224037",
            "16-bit relief",
            "1.25 degrees",
            "+1.2 stops",
            "towards 0.196",
            "specular level 0.22",
            "cabinet_k0.png",
            "small_rim_sill.png",
        ] {
            assert!(body.contains(name), "{name}");
        }
    }
}
