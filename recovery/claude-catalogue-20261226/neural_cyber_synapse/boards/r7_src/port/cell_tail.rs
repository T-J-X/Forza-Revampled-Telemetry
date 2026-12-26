
/// One plate of light: which pass and channel it is in, and how the dash gets it back.
struct Light {
    /// The runtime file is `cell_light_<name>.png`, and `cell_core_<name>.png` for its core.
    name: &'static str,
    pass: &'static str,
    channel: usize,
    /// Rendered light that the plate stores as white, and the same for its core (0 = no core).
    white: [f32; 2],
    what: &'static str,
}

const fn light(
    name: &'static str,
    pass: &'static str,
    channel: usize,
    white: [f32; 2],
    what: &'static str,
) -> Light {
    Light {
        name,
        pass,
        channel,
        white,
        what,
    }
}

/// The parts of the cell that light on their own, from the body out.
const LIGHTS: [Light; 9] = [
    light("trunk", "light_a", 0, [1.5, 1.0], "level 1, the trunk"),
    light("arms", "light_a", 1, [2.2, 1.8], "level 2, the two arms"),
    light("boughs", "light_a", 2, [2.6, 2.4], "level 3"),
    light("branches", "light_b", 0, [4.8, 5.0], "level 4"),
    light("fibres", "light_b", 1, [6.0, 6.2], "level 5, the last fibres"),
    light("buds", "light_b", 2, [3.8, 3.4], "the sixteen terminal buds"),
    light("strands", "light_c", 0, [3.5, 4.2], "the threads in the body's wall"),
    light("crown", "light_c", 2, [1.6, 0.0], "every branchlet at once: the shift"),
    light("rim", "light_d", 0, [0.9, 0.0], "the body's membrane: the limiter"),
];

/// The Python that comes with Blender (numpy and OpenVDB included).
fn bundled_python(blender: &Path) -> Result<PathBuf> {
    let root = blender.parent().unwrap_or(blender);
    std::fs::read_dir(root)
        .map_err(|e| io_err(root, e))?
        .flatten()
        .map(|e| e.path().join("python").join("bin").join("python.exe"))
        .find(|p| p.is_file())
        .ok_or_else(|| tool_err("blender", format!("no bundled Python under {}", root.display())))
}

/// True when `file` holds the fingerprint `fp` and every file of `made` exists.
fn cached(file: &Path, fp: &str, made: &[PathBuf]) -> bool {
    made.iter().all(|p| p.is_file()) && std::fs::read_to_string(file).is_ok_and(|s| s.trim() == fp)
}

/// Grows the cell and skins it into `dir` (`cell.json`, `skin.npz`); returns its fingerprint.
fn skin(paths: &Paths, dir: &Path) -> Result<String> {
    let fp = fingerprint(&[
        GROW.as_bytes(),
        BODY.as_bytes(),
        MESH.as_bytes(),
        &SEED.to_le_bytes(),
        &VOXEL.to_le_bytes(),
    ]);
    let (cell, skin, mark) = (dir.join("cell.json"), dir.join("skin.npz"), dir.join("skin.fp"));
    if cached(&mark, &fp, &[cell.clone(), skin.clone()]) {
        return Ok(fp);
    }
    println!("  skinning the cell on the processor (about 6 minutes)");
    let (script, args) = (dir.join("skin.py"), dir.join("skin.json"));
    let params = serde_json::json!({ "seed": SEED, "voxel": VOXEL, "cell": cell, "skin": skin });
    img::write_file(&script, format!("{GROW}\n{BODY}\n{MESH}").as_bytes())?;
    img::write_file(&args, params.to_string().as_bytes())?;
    let out = Command::new(bundled_python(&paths.blender)?)
        .env("BL_ROOT", paths.blender.parent().unwrap_or(&paths.blender))
        .arg("-u")
        .arg(&script)
        .arg(&args)
        .output()
        .map_err(|e| tool_err("python", e.to_string()))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || !stdout.contains("FORGE-OK") {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(12).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        return Err(tool_err("python", format!("the cell's skin failed ({})\n{}", out.status, tail.join("\n"))));
    }
    img::write_file(&mark, fp.as_bytes())?;
    Ok(fp)
}

/// The passes [`SCENE`] writes.
fn passes(dir: &Path) -> Vec<PathBuf> {
    let rest = (0..KEYS.len()).map(|i| format!("rest_{i}.exr"));
    let light = ["light_a.exr", "light_b.exr", "light_c.exr", "light_d.exr"].map(str::to_owned);
    rest.chain(light).map(|n| dir.join(n)).collect()
}

/// Renders the seven passes into `dir/passes` and returns that folder.
fn render(paths: &Paths, dir: &Path, skin_fp: &str) -> Result<PathBuf> {
    let out = dir.join("passes");
    let mut params = serde_json::json!({
        "seed": SEED, "frame": FRAME, "scale": SCALE, "keys": KEYS,
        "rest_samples": SAMPLES[0], "light_samples": SAMPLES[1],
    });
    let fp = fingerprint(&[
        skin_fp.as_bytes(),
        crate::recipes::PRELUDE.as_bytes(),
        BODY.as_bytes(),
        SCENE.as_bytes(),
        params.to_string().as_bytes(),
    ]);
    let mark = dir.join("passes.fp");
    if cached(&mark, &fp, &passes(&out)) {
        return Ok(out);
    }
    if let Some(p) = params.as_object_mut() {
        p.insert("cell".to_owned(), serde_json::json!(dir.join("cell.json")));
        p.insert("skin".to_owned(), serde_json::json!(dir.join("skin.npz")));
        p.insert("out".to_owned(), serde_json::json!(out));
    }
    println!("  rendering the cell: 7 passes (about 11 minutes)");
    crate::blender::run(paths, "neural_cyber_synapse_cell", &format!("{BODY}\n{SCENE}"), &params)?;
    img::write_file(&mark, fp.as_bytes())?;
    Ok(out)
}

/// The tone curve of the unlit cell: straight up to the knee, then rolled off, never clamped.
fn rest_tone(v: f32) -> f32 {
    let v = v.max(0.0);
    if v <= REST_KNEE {
        return v;
    }
    let span = REST_TOP - REST_KNEE;
    REST_KNEE + span * (1.0 - (-(v - REST_KNEE) / span).exp())
}

/// The unlit plate: neutral grey, straight alpha, sRGB-encoded. Cycles writes premultiplied
/// light, and a reflection on clear glass can be brighter than the glass covers; the alpha grows
/// to hold it, so over black the plate shows exactly the graded light.
fn rest_plate(pass: &Img) -> Img {
    Img::from_fn(pass.w, pass.h, 4, |x, y| {
        let light = 0.2126 * pass.get(x, y, 0) + 0.7152 * pass.get(x, y, 1) + 0.0722 * pass.get(x, y, 2);
        let v = rest_tone(light * REST_GAIN);
        let a = pass.get(x, y, 3).max(v).clamp(0.0, 1.0);
        let c = if a > 1e-4 { img::srgb_encode(v / a) } else { 0.0 };
        [c, c, c, a]
    })
}

/// Packs light 0..1 as straight-alpha white: its square root in the colour and its square root in
/// the alpha. The two multiply back to the light, and 8 bits stay fine in the dark.
fn pack_light(l: f32) -> [f32; 4] {
    let r = ((l - LIGHT_FLOOR) / (1.0 - LIGHT_FLOOR)).clamp(0.0, 1.0).sqrt();
    let c = img::srgb_encode(r);
    [c, c, c, r]
}

/// The limiter's piece: the lit drop, white-hot, with a halo that ends 20.5 px from its centre,
/// so the box that flashes stays under 42 px.
fn spark_plate(pass: &Img) -> Img {
    let peak = pass.data.chunks_exact(pass.c).map(|p| p[1]).fold(1e-6_f32, f32::max);
    Img::from_fn(pass.w, pass.h, 4, |x, y| {
        let at = |i: usize, o: i32| i as f32 + 0.5 + o as f32;
        let r = (at(x, FRAME[0]) - SPARK_AT[0]).hypot(at(y, FRAME[1]) - SPARK_AT[1]);
        let core = (1.5 * pass.get(x, y, 1) / peak).clamp(0.0, 1.0) * (1.0 - img::smoothstep(13.0, 20.0, r));
        let halo = 0.42 * (-(r / 7.5) * (r / 7.5)).exp() * (1.0 - img::smoothstep(9.0, 20.5, r));
        pack_light(core + halo)
    })
}

/// The even box round everything that shows in `plate`, two px wide of it.
fn seen(plate: &Img) -> Option<[usize; 4]> {
    let (mut x0, mut y0, mut x1, mut y1) = (plate.w, plate.h, 0, 0);
    for y in 0..plate.h {
        for x in 0..plate.w {
            if plate.get(x, y, 3) > 0.5 / 255.0 {
                (x0, x1) = (x0.min(x), x1.max(x + 1));
                (y0, y1) = (y0.min(y), y1.max(y + 1));
            }
        }
    }
    if x1 <= x0 {
        return None;
    }
    let low = |v: usize| v.saturating_sub(2) / 2 * 2;
    let high = |v: usize, end: usize| ((v + 3) / 2 * 2).min(end);
    let (x0, y0) = (low(x0), low(y0));
    Some([x0, y0, high(x1, plate.w) - x0, high(y1, plate.h) - y0])
}

/// Crops `plate` to what shows, writes it and adds its ledger row.
fn write_plate(ctx: &Ctx, md: &mut String, name: &str, plate: &Img, white: f32, what: &str) -> Result<()> {
    let Some([x, y, w, h]) = seen(plate) else {
        return Err(tool_err("neural_cyber_synapse", format!("{name} is empty")));
    };
    let file = ctx.abs(DIR).join(format!("{name}.png"));
    let bytes = img::save_png(&plate.crop(x, y, w, h), &file, false, true)?;
    let (left, top) = (x as i32 + FRAME[0], y as i32 + FRAME[1]);
    println!("    {name}.png at ({left}, {top}) {w}x{h}, white {white:.2}, {bytes} bytes");
    let _ = writeln!(
        md,
        "| `{name}.png` | {w}x{h} | {bytes} | blender:cycles (neural_cyber_synapse::cell, seed {SEED}, master {}x{}) | MIT (asset-forge) | {what}; at ({left}, {top}), white = {white:.2} |",
        FRAME[2] as usize * SCALE,
        FRAME[3] as usize * SCALE,
    );
    Ok(())
}

/// Averages the passes to 1:1 and writes the runtime files.
fn write_plates(ctx: &Ctx, md: &mut String, passes: &Path) -> Result<()> {
    let load = |name: &str| -> Result<Img> {
        let full = img::load_exr(&passes.join(format!("{name}.exr")))?;
        Ok(full.resize(FRAME[2] as usize, FRAME[3] as usize, false))
    };
    for (i, key) in KEYS.iter().enumerate() {
        let plate = rest_plate(&load(&format!("rest_{i}"))?);
        write_plate(ctx, md, &format!("cell_rest_{i}"), &plate, 1.0, &format!("the unlit cell, key at {key} deg"))?;
    }
    let mut open: Option<(&str, Img)> = None;
    for l in &LIGHTS {
        if open.as_ref().is_none_or(|(name, _)| *name != l.pass) {
            open = Some((l.pass, load(l.pass)?));
        }
        let Some((_, pass)) = &open else { continue };
        let plate = |f: &dyn Fn(f32) -> f32| {
            Img::from_fn(pass.w, pass.h, 4, |x, y| pack_light(f(pass.get(x, y, l.channel).max(0.0))))
        };
        let light = plate(&|v| v / l.white[0]);
        write_plate(ctx, md, &format!("cell_light_{}", l.name), &light, l.white[0], l.what)?;
        if l.white[1] > 0.0 {
            let core = plate(&|v| (v - CORE_FROM).max(0.0) / l.white[1]);
            write_plate(ctx, md, &format!("cell_core_{}", l.name), &core, l.white[1], "its white-hot core")?;
        }
    }
    write_plate(ctx, md, "cell_spark", &spark_plate(&load("light_c")?), 1.0, "the limiter's one piece")
}

/// Builds the cell's plates and appends their ledger rows to `md`.
pub(super) fn build(ctx: &Ctx, md: &mut String) -> Result<()> {
    let dir = ctx.scratch(MASTERS_SUB)?.join("cell");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let skin_fp = skin(&ctx.paths, &dir)?;
    let out = render(&ctx.paths, &dir, &skin_fp)?;
    write_plates(ctx, md, &out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_light_multiplies_back() {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
        for i in 0..=1000 {
            let l = i as f32 / 1000.0;
            let [c, _, _, a] = pack_light(l);
            let back = img::srgb_decode(byte(c)) * byte(a);
            let (want, got) = (img::srgb_encode((l - LIGHT_FLOOR).max(0.0)), img::srgb_encode(back));
            assert!((want - got).abs() < 0.012, "{l}: {want} came back as {got}");
        }
    }

    #[test]
    fn the_unlit_cell_keeps_the_static_cap() {
        let mut last = -1.0;
        for i in 0..4000 {
            let v = rest_tone(i as f32 * 0.01);
            assert!(v >= last && v < 0.35);
            last = v;
        }
        // Dark glass passes unchanged.
        assert!((rest_tone(0.05) - 0.05).abs() < 1e-6);
    }

    #[test]
    fn a_bright_glint_on_clear_glass_keeps_its_light() {
        let mut pass = Img::new(1, 1, 4);
        for ch in 0..3 {
            pass.set(0, 0, ch, 0.4);
        }
        pass.set(0, 0, 3, 0.02);
        let p = rest_plate(&pass);
        let shown = img::srgb_decode(p.get(0, 0, 0)) * p.get(0, 0, 3);
        assert!((shown - rest_tone(0.4 * REST_GAIN)).abs() < 1e-3, "{shown}");
    }

    #[test]
    fn the_box_is_even_and_holds_the_light() {
        let mut im = Img::new(64, 40, 4);
        im.set(11, 7, 3, 1.0);
        im.set(63, 39, 3, 1.0);
        let [x, y, w, h] = seen(&im).unwrap();
        assert!(x <= 11 && y <= 7 && x + w == 64 && y + h == 40);
        assert!([x, y, w, h].iter().all(|v| v % 2 == 0));
        assert!(seen(&Img::new(8, 8, 4)).is_none());
    }

    #[test]
    fn the_scripts_report_back() {
        assert!(MESH.contains("FORGE-OK") && SCENE.trim_end().ends_with("done()"));
        for (name, text) in [("GROW", GROW), ("BODY", BODY), ("MESH", MESH), ("SCENE", SCENE)] {
            assert!(text.is_ascii() && !text.contains('\t'), "{name}");
        }
    }

    #[test]
    fn every_light_has_its_own_channel() {
        for (i, a) in LIGHTS.iter().enumerate() {
            assert!(a.white[0] > 0.0);
            for b in &LIGHTS[i + 1..] {
                assert!((a.pass, a.channel) != (b.pass, b.channel), "{} and {}", a.name, b.name);
            }
        }
    }
}
