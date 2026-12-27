// Proof only. Same lighting equations as 8b14eb4f, sampled at four pixels per design unit.
mod high_resolution_evidence {
    use super::*;
    const MASTER_SCALE: f32 = 4.;
    fn grade(raw: &Img) -> Img {
        let (w, h) = (
            (ENVELOPE[2] * MASTER_SCALE) as usize,
            (ENVELOPE[3] * MASTER_SCALE) as usize,
        );
        // The widest crop of the envelope's shape the picture holds, at most LAND_USED of its width.
        let shape = ENVELOPE[3] / ENVELOPE[2];
        let cw = (raw.w as f32 * LAND_USED).min(raw.h as f32 / shape);
        let ch = cw * shape;
        let x0 = (raw.w as f32 - cw) * 0.5;
        let y0 = (raw.h as f32 * LAND_HORIZON - ch * HORIZON / ENVELOPE[3])
            .clamp(0.0, (raw.h as f32 - ch).max(0.0));
        let mut land = raw
            .crop(x0 as usize, y0 as usize, cw as usize, ch as usize)
            .resize(w, h, false);
        for (i, px) in land.data.chunks_exact_mut(land.c).enumerate() {
            let k = fade(((i / w) as f32 + 0.5) / MASTER_SCALE);
            for v in px.iter_mut().take(3) {
                *v = img::srgb_decode(*v) * k;
            }
        }
        let mut light: Vec<f32> = land
            .data
            .chunks_exact(land.c)
            .map(|p| 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2])
            .collect();
        let gain = LAND_TOP / quantile(&mut light, LAND_TOP_AT).max(1e-4);
        for v in &mut land.data {
            *v = img::srgb_encode(*v * gain);
        }
        img::cap_highlights(&mut land, LAND_KNEE, LAND_CAP);
        land
    }
    fn ground(land: &Img) -> Img {
        let [x0, y0, w, h] = ENVELOPE;
        let to = |v: f32| (v * MASTER_SCALE) as usize;
        Img::from_fn(to(w), to(h), 4, |i, j| {
            let (u, v) = (i as f32 + 0.5, j as f32 + 0.5);
            let (x, y) = (x0 + u / MASTER_SCALE, y0 + v / MASTER_SCALE);
            let behind = [0, 1, 2].map(|ch| land.sample(u, v, ch, false));
            let [dx, dy] = dial_at(x, y);
            let well = open_well(dx, dy);
            if well <= 0.0 {
                return page_colour(behind, x, y);
            }
            let [r, g, b] = face_colour(behind, dx / UNIT, dy / UNIT);
            [r, g, b, well]
        })
    }
    fn open_well(x: f32, y: f32) -> f32 {
        let foot = shape::well_foot(x.atan2(-y).to_degrees());
        (0.5 + (foot - x.hypot(y)) * MASTER_SCALE).clamp(0.0, 1.0)
    }
    fn plate(ground: &Img, r: &Renders, framed: bool) -> Img {
        let [x0, y0, ..] = ENVELOPE;
        Img::from_fn(ground.w, ground.h, 4, |i, j| {
            let [dx, dy] = dial_at(
                x0 + (i as f32 + 0.5) / MASTER_SCALE,
                y0 + (j as f32 + 0.5) / MASTER_SCALE,
            );
            let round = (0.5 + (shape::HOLE - 0.4 - dx.hypot(dy)) * MASTER_SCALE).clamp(0.0, 1.0);
            let (metal, cover) = light_of(&r.metal, i, j);
            let (glint, open) = light_of(&r.mirror, i, j);
            let (picture, shown) = light_of(ground, i, j);
            // In a rim's hole the well's own depth has hidden what its wall covers.
            let lit = |shadow: &Img| 1.0 - SHADE * shadow.get(i, j, 3);
            let (light, alpha) = if framed {
                let k = round * lit(&r.in_wells) + (1.0 - round) * open * lit(&r.on_page);
                let light = [0, 1, 2].map(|c| metal[c] + picture[c] * k + glint[c]);
                (light, cover)
            } else {
                let k = round * lit(&r.in_wells) + (1.0 - round);
                let light = [0, 1, 2].map(|c| metal[c] * round + picture[c] * k);
                (light, round + (1.0 - round) * shown)
            };
            let [red, green, blue] =
                light.map(|v| img::srgb_encode((v / alpha.max(1e-6)).min(1.0)));
            [red, green, blue, alpha]
        })
    }
    fn frame_p95(r: &Renders) -> f32 {
        let [x0, y0, ..] = ENVELOPE;
        let mut lit = Vec::new();
        for j in 0..r.metal.h {
            for i in 0..r.metal.w {
                let [dx, dy] = dial_at(
                    x0 + (i as f32 + 0.5) / MASTER_SCALE,
                    y0 + (j as f32 + 0.5) / MASTER_SCALE,
                );
                let metal = r.metal.get(i, j, 3) >= 0.5 && r.mirror.get(i, j, 3) < 0.5;
                let light = luminance(&r.metal, i, j);
                if metal && dx.hypot(dy) > shape::HOLE && light > LIT {
                    lit.push(light);
                }
            }
        }
        quantile(&mut lit, 0.95)
    }
    #[test]
    fn assemble_two_classic_views_at_5760() -> Result<()> {
        let root = PathBuf::from(std::env::var_os("FH6_AMG_MASTER").expect("destination"));
        let out = root.join("finished");
        let raw = root
            .ancestors()
            .nth(3)
            .unwrap()
            .join("comfyui/landscape.png");
        let load = |cut: &str| -> Result<Img> {
            let p = img::load(&root.join(cut).join("beauty_0.png"))?.to_channels(4);
            assert_eq!((p.w, p.h), (5760, 2240));
            Ok(p)
        };
        let sky = img::load(&raw)?.to_channels(3);
        println!("landscape master {}x{}", sky.w, sky.h);
        let landscape = grade(&sky);
        drop(sky);
        let base = ground(&landscape);
        drop(landscape);
        let mut metal = load("metal")?;
        img::cap_highlights(&mut metal, METAL_KNEE, METAL_CAP);
        let layers = Renders {
            metal,
            mirror: load("mirror")?,
            on_page: load("on_page_shadow")?,
            in_wells: load("in_wells_shadow")?,
        };
        println!(
            "metal p95 {:.6} target {:.6}",
            frame_p95(&layers),
            METAL_P95
        );
        for (name, framed, _) in PLATES {
            let to = out.join(name);
            assert!(!to.exists());
            let mut picture = plate(&base, &layers, framed);
            img::cap_highlights(&mut picture, PLATE.knee, PLATE.cap);
            let p95 = luminance_p95(&picture);
            let peak = luminance_peak(&picture);
            println!(
                "{} {}x{} p95 {:.6} peak {:.6}",
                name, picture.w, picture.h, p95, peak
            );
            assert!(p95 <= PLATE.p95 && peak < PLATE.peak);
            img::save_png(&picture, &to, true, true)?;
            img::save_png(
                &img::box_down(&picture, 4),
                &out.join(format!("one-{name}")),
                false,
                true,
            )?;
        }
        Ok(())
    }
}
