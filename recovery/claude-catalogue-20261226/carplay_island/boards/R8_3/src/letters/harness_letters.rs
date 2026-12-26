//! Look at the dash without the card and without cargo: WARP draws the envelope at 1:1.
#![allow(dead_code)]
#[path = "C:/Users/Terry/Documents/fh6-worktrees/carplay_island/crates/fh6-clusters/src/common/mod.rs"]
pub mod common;
#[path = "C:/Users/Terry/Documents/fh6-worktrees/carplay_island/crates/fh6-clusters/src/catalog.rs"]
pub mod catalog;
#[path = "C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim/snap_src/review.rs"]
pub mod review;
pub mod clusters {
    #[path = "C:/Users/Terry/Documents/fh6-worktrees/carplay_island/crates/fh6-clusters/src/clusters/liquid_glass/mod.rs"]
    pub mod liquid_glass;
    #[path = "C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim/proto_letters/mod.rs"]
    pub mod carplay_island;
}
use std::sync::atomic::{AtomicU32, Ordering};
static TUNE: [AtomicU32; 8] = [const { AtomicU32::new(0x7FC0_0000) }; 8];
/// A value set on the command line (`state@index=value,...`), or the module's own.
pub fn tune(i: usize, own: f32) -> f32 {
    let v = f32::from_bits(TUNE[i].load(Ordering::Relaxed));
    if v.is_nan() { own } else { v }
}
use fh6_core::AppConfig;
use fh6_kit::testing::{Offscreen, OFFSCREEN_FORMAT};
use fh6_kit::{vec2, wgpu, Cluster, Kit, Layout, Logo, Palette, Tokens, View};
use review::{DriveContext, Driver};
use std::path::Path;

fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn main() {
    let repo = Path::new("C:/Users/Terry/Documents/fh6-worktrees/carplay_island");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (assets, out) = (Path::new(&args[0]), Path::new(&args[1]));
    let wanted: Vec<&str> = args[2..].iter().map(String::as_str).collect();
    let t0 = std::time::Instant::now();
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::DX12;
    let instance = wgpu::Instance::new(desc);
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        force_fallback_adapter: true,
        ..Default::default()
    }))
    .expect("WARP");
    let info = adapter.get_info();
    assert_eq!(info.device_type, wgpu::DeviceType::Cpu, "never the card: {}", info.name);
    println!("{} ({:?})", info.name, info.device_type);
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: adapter.features() & wgpu::Features::TEXTURE_COMPRESSION_BC,
        required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
        ..Default::default()
    }))
    .expect("device");
    let tokens = Tokens::load(&repo.join("data/design_tokens.json")).expect("tokens");
    let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("kit");
    kit.fonts_mut().load_dir(&repo.join("assets/fonts")).expect("fonts");
    kit.bind_font_roles();
    println!("kit ready after {:.1} s", t0.elapsed().as_secs_f32());
    let mut cfg = AppConfig {
        custom_driver_name: "TJX".into(),
        ..AppConfig::default()
    };
    // `ZOOM=2`: the board's size, two pixels for each of the display's.
    let zoom: u32 = std::env::var("ZOOM").ok().and_then(|z| z.parse().ok()).unwrap_or(1);
    println!("zoom {zoom}");
    let mut layout = Layout::from_config(&cfg, &tokens, View::Cockpit, (3840 * zoom, 2160 * zoom));
    // The envelope with 48 px round it, as preview-export's crop.
    let origin = vec2(1152.0, 1467.0) * zoom as f32;
    layout.anchor = layout.anchor - origin;
    layout.target = (1536 * zoom, 656 * zoom);
    // `BRAND=PORSCHE`: the colours of a car's brand, as the game's factory mode has them.
    let palette = match std::env::var("BRAND") {
        Ok(brand) => {
            let cars = fh6_core::CarDatabase::load(repo.join("assets/car_brands/car_brands.json")).expect("cars");
            Palette::factory(&tokens, cars.brand_palette(&brand).expect("brand"), "liquidGlass")
        }
        Err(_) => Palette::family(&tokens, "liquidGlass"),
    };
    println!("primary {:?}", palette.primary);
    kit.set_palette(palette);
    let logo = Logo {
        custom_name: "TJX".into(),
        ..Logo::default()
    };
    for name in wanted {
        let (dir, name) = name.split_once(':').unwrap_or(("", name));
        let own = format!("da_{dir}");
        let assets = if dir.is_empty() { assets } else { Path::new(&own) };
        if let Some(faces) = name.strip_prefix("glyphs=") {
            // Numerals at the gear's size: `glyphs=Inter Tight/700+Inter/700`, one row a face.
            let rows: Vec<_> = faces
                .split('+')
                .map(|f| {
                    let (family, w) = f.split_once('/').expect("family/weight");
                    let id = kit.fonts().find(family, w.parse().expect("weight"), false);
                    println!("{f}: {id:?}");
                    id
                })
                .collect();
            let target = Offscreen::new(&device, 1536, 656);
            let mut flat = layout.clone();
            flat.target = (1536, 656);
            for _ in 0..24 {
                let missing = {
                    let mut p = kit.begin_frame(&flat);
                    for (r, id) in rows.iter().enumerate() {
                        let Some(id) = id else { continue };
                        for (i, ch) in "123456789NR0".chars().enumerate() {
                            let mut buf = [0u8; 4];
                            let style = fh6_kit::TextStyle::new(*id, 160.0);
                            let at = vec2(66.0 + 127.0 * i as f32, 108.0 + 218.0 * r as f32);
                            p.text(at, ch.encode_utf8(&mut buf), &style);
                        }
                    }
                    drop(p);
                    kit.scene().missing_glyph_count()
                };
                let mut encoder = device.create_command_encoder(&Default::default());
                kit.render(&device, &queue, &mut encoder, target.view(), OFFSCREEN_FORMAT, (1536, 656), 1.0);
                target.copy_out(&mut encoder);
                queue.submit(Some(encoder.finish()));
                if missing == 0 {
                    break;
                }
            }
            loop {
                match device.poll(wgpu::PollType::wait_indefinitely()) {
                    Ok(_) => break,
                    Err(e) => println!("still drawing: {e}"),
                }
            }
            target.read(&device).expect("readback").save_png(&out.join("glyphs.png")).expect("png");
            continue;
        }
        let (name, tuned) = name.split_once('@').unwrap_or((name, ""));
        for t in &TUNE { t.store(0x7FC0_0000, Ordering::Relaxed); }
        for pair in tuned.split(',').filter(|p| !p.is_empty()) {
            let (i, v) = pair.split_once('=').expect("index=value");
            TUNE[i.parse::<usize>().expect("index")].store(v.parse::<f32>().expect("value").to_bits(), Ordering::Relaxed);
        }
        let tag = if tuned.is_empty() { String::new() } else { format!("@{}", tuned.replace('=', "_").replace(',', "-")) };
        let (state, compact) = match name.strip_prefix("compact_") {
            Some(s) => (s, true),
            None => (name, false),
        };
        // `rpm7000_02_mid`: another car's limiter.
        let (state, limiter) = match state.strip_prefix("rpm").and_then(|s| s.split_once('_')) {
            Some((l, s)) => (s, l.parse::<f32>().expect("limiter")),
            None => (state, 8700.0),
        };
        // `dim_02_mid`, `dark_02_mid`: the driver's Face light.
        let (state, face) = match state.split_once('_') {
            Some(("dim", s)) => (s, fh6_core::FaceLight::Dim),
            Some(("dark", s)) => (s, fh6_core::FaceLight::Dark),
            _ => (state, fh6_core::FaceLight::Real),
        };
        cfg.face_light = face;
        let (state, race) = match state.strip_prefix("race_") {
            Some(s) => (s, true),
            None => (state, false),
        };
        // `g10_h2_limiter`: another gear.
        let (state, gear) = match state.strip_prefix('g').and_then(|s| s.split_once('_')) {
            Some((n, s)) if n.parse::<u8>().is_ok() => (s, n.parse::<i32>().ok()),
            _ => (state, None),
        };
        let seq = state.split_once('=');
        let state = if seq.is_some() { "01_idle" } else { state };
        // `rpm8000_apple`: the readings of Apple's own picture (60 mph, 4,520 rpm on a scale to 8,000).
        let apple = [review::ReviewState { name: "apple", rpm: 4520.0 * 8700.0 / 8000.0, gear: 3, mph: 60.0, ..review::STATES[1] }];
        let state = review::STATES
            .iter()
            .chain(&review::HELD_STATES)
            .chain(&apple)
            .find(|s| s.name.contains(state))
            .unwrap_or_else(|| panic!("no state {state}"));
        let own = review::ReviewState { gear: gear.map_or(state.gear, |g| g.try_into().expect("gear")), ..*state };
        let state = &own;
        let mut dash = {
            let mut setup = kit.setup(&device, &queue, Some(assets));
            clusters::carplay_island::CarplayIsland::new(&mut setup)
        };
        // The host asks for the small layout.
        let layout = Layout { compact, ..layout };
        let ctx = DriveContext {
            config: &cfg,
            palette: &palette,
            tokens: &tokens,
            fonts: kit.font_choice(None),
            logo: &logo,
            view: View::Cockpit,
            limiter_style: fh6_kit::LimiterStyle::Strobe,
        };
        if let Some((sequence, range)) = seq {
            // `seq=20-45` or `held=40-75`: the review's motion frames, stepped from the first one.
            let (from, to) = range.split_once('-').expect("from-to");
            let (from, to): (u32, u32) = (from.parse().expect("from"), to.parse().expect("to"));
            let mut driver = Driver::new();
            // `b8breath=0-59`: the limiter hold with the revs bouncing 8 % at 8 Hz (a fall and a climb), in one style.
            let bounce = sequence.strip_prefix('b').map(|s| s.split_at(1));
            let ctx = DriveContext {
                limiter_style: match bounce {
                    Some((_, "breath")) => fh6_kit::LimiterStyle::Breath,
                    Some((_, "steady")) => fh6_kit::LimiterStyle::Steady,
                    _ => fh6_kit::LimiterStyle::Strobe,
                },
                ..ctx
            };
            for i in 0..=to {
                let mut data = match (sequence, bounce) {
                    (_, Some(_)) => review::held_sequence_frame(50, limiter),
                    ("held", _) => review::held_sequence_frame(i, limiter),
                    _ => review::sequence_frame(i),
                };
                if let Some((depth, _)) = bounce {
                    let phase = (8.0 * i as f32 / 60.0).fract();
                    let low = 1.0 - (2.0 * phase - 1.0).abs();
                    data.current_engine_rpm = limiter * (1.0 - 0.01 * depth.parse::<f32>().expect("depth") * low);
                }
                driver.step(&mut dash, &data, &ctx, 1.0 / 60.0);
                if i >= from {
                    let dir = out.join(format!("{}{sequence}{limiter:.0}", if compact { "compact_" } else { "" })); std::fs::create_dir_all(&dir).expect("folder");
                    shoot(&dash, &mut kit, &device, &queue, &layout, &dir.join(format!("frame_{i:02}.png")));
                }
            }
            println!("{sequence} {from} to {to} done");
            continue;
        }
        if race {
            let i = review::STATES.iter().position(|s| s.name == state.name).expect("a race state");
            Driver::new().settle_race(&mut dash, i, &ctx, 60, 1.0 / 60.0);
        } else {
            Driver::new().settle_for(&mut dash, state, &ctx, 60, 1.0 / 60.0, limiter);
        }
        let t = std::time::Instant::now();
        shoot(&dash, &mut kit, &device, &queue, &layout, &out.join(format!("{dir}{name}{tag}.png")));
        println!("{name}: {:.1} s", t.elapsed().as_secs_f32());
    }
}

fn shoot(dash: &dyn Cluster, kit: &mut Kit, device: &wgpu::Device, queue: &wgpu::Queue, layout: &Layout, to: &Path) {
    let target = Offscreen::new(device, layout.target.0, layout.target.1);
    for _ in 0..16 {
        let missing = {
            dash.draw(&mut kit.begin_frame(layout), layout);
            kit.scene().missing_glyph_count()
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        kit.render(device, queue, &mut encoder, target.view(), OFFSCREEN_FORMAT, layout.target, 1.0);
        target.copy_out(&mut encoder);
        queue.submit(Some(encoder.finish()));
        if missing == 0 {
            break;
        }
    }
    loop {
        match device.poll(wgpu::PollType::wait_indefinitely()) {
            Ok(_) => break,
            Err(e) => println!("still drawing: {e}"),
        }
    }
    target.read(device).expect("readback").save_png(to).expect("png");
}
