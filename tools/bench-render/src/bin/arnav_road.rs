//! Throwaway, not committed: what the road of ArNavWayfinder costs on the card at 3840x2160
//! (board R3.2, Lead · Design's point 5). It draws the road's layers with stand-in textures of the
//! planned sizes, one more layer per row, so the price of each layer shows.

use fh6_core::AppConfig;
use fh6_gpu::GpuContext;
use fh6_kit::testing::{Offscreen, OFFSCREEN_FORMAT};
use fh6_kit::{
    vec2, BlendMode, Color, Family, Gradient, ImageId, ImagePaint, Kit, Layout, Painter, Palette, Rect, Shape, Tokens,
    Vec2, View,
};
use std::error::Error;
use std::path::PathBuf;

const W: u32 = 3840;
const H: u32 = 2160;
const WARMUP: usize = 60;
const FRAMES: usize = 400;
const EYE: f32 = 1.1;

/// What the road needs of a view.
#[derive(Clone, Copy)]
struct Scene {
    name: &'static str,
    view: View,
    /// Left, top, width, height of the lit ground, local px.
    ground: [f32; 4],
    horizon: f32,
    focal: f32,
}

struct Pictures {
    /// Asphalt, 4 m square: sharp, smeared, streaks.
    tiles: [ImageId; 3],
    wash: ImageId,
    pools: [ImageId; 2],
    kerb: ImageId,
    face: ImageId,
    spill: ImageId,
    gate: ImageId,
}

fn noise(w: u32, h: u32, alpha: bool, seed: u32) -> Vec<u8> {
    let mut s = seed | 1;
    (0..w * h)
        .flat_map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let v = 96 + (s % 128) as u8;
            [v, v, v, if alpha { 40 + (s >> 9) as u8 % 200 } else { 255 }]
        })
        .collect()
}

/// The asphalt as horizontal bands under the light: each band is one row of tiles.
fn asphalt(p: &mut Painter<'_>, sc: &Scene, pics: &Pictures, travelled: f32, slide: f32, bands: usize) {
    let [x, y, w, h] = sc.ground;
    p.set_blend(BlendMode::Multiply);
    let px = p.device_px();
    let top = sc.horizon + 6.0;
    let bottom = y + h;
    // Rows get taller towards the car, as the ground does, and end on whole pixels.
    let row = |i: usize| {
        let t = i as f32 / bands as f32;
        ((top + (bottom - top) * t * t) / px).round() * px
    };
    for variant in 0..3 {
        for i in 0..bands {
            let (a, b) = (row(i), row(i + 1));
            if b <= a {
                continue;
            }
            let z = sc.focal * EYE / (0.5 * (a + b) - sc.horizon);
            let pick = match z {
                z if z < 9.0 => 2,
                z if z < 40.0 => 1,
                _ => 0,
            };
            if pick != variant {
                continue;
            }
            let long = sc.focal * EYE / (a - sc.horizon) - sc.focal * EYE / (b - sc.horizon);
            let tile = 4.0 * sc.focal / z;
            let height = (b - a) * 4.0 / long.max(0.01);
            let at = vec2(z * slide * sc.focal / z, a + ((z + travelled) / 4.0).fract() * height);
            let rect = Rect::from_xywh(at.x, at.y, tile, height);
            p.fill(
                &Shape::rect(Rect::from_xywh(x, a, w, b - a)),
                ImagePaint::new(pics.tiles[variant], rect).repeat(),
            );
        }
    }
}

/// The line of the best lap: a faint body and two edges.
fn line(p: &mut Painter<'_>, sc: &Scene, bend: f32) {
    const N: usize = 40;
    let mut edges = [[Vec2::ZERO; N]; 2];
    for (side, edge) in edges.iter_mut().enumerate() {
        for (i, at) in edge.iter_mut().enumerate() {
            let z = 4.0 * 1.1_f32.powi(i as i32);
            let lat = if side == 0 { -0.8 } else { 0.8 } + 0.5 * bend * z * z;
            *at = vec2(sc.focal * lat / z, sc.horizon + sc.focal * EYE / z);
        }
    }
    let mut body = [Vec2::ZERO; 2 * N];
    for i in 0..N {
        body[i] = edges[0][i];
        body[2 * N - 1 - i] = edges[1][i];
    }
    let near = edges[0][0].y;
    let fade = |c: Color| {
        Gradient::linear(vec2(0.0, sc.horizon), vec2(0.0, near))
            .stop(0.0, c.with_alpha(0.0))
            .stop(0.12, c)
            .stop(0.85, c)
            .stop(1.0, c.with_alpha(0.0))
    };
    let blue = Color::rgb_u32(0x38_BD_F8);
    p.set_blend(BlendMode::Add);
    p.fill(&Shape::Polygon { points: &body }, fade(blue.with_alpha(0.1)));
    for edge in &edges {
        p.fill(
            &Shape::Polyline {
                points: edge,
                width: 4.0,
                closed: false,
            },
            fade(blue.with_alpha(0.8)),
        );
    }
}

fn picture(p: &mut Painter<'_>, blend: BlendMode, image: ImageId, r: [f32; 4], tint: Color) {
    let rect = Rect::from_xywh(r[0], r[1], r[2], r[3]);
    p.set_blend(blend);
    p.fill(&Shape::rect(rect), ImagePaint::new(image, rect).tint(tint));
}

/// Draws the first `layers` layers of the road.
fn road(p: &mut Painter<'_>, sc: &Scene, pics: &Pictures, layers: usize, bands: usize, frame: usize) {
    let t = frame as f32 / 120.0;
    let g = sc.ground;
    let half = [g[0] + 0.5 * g[2], g[1], 0.5 * g[2], g[3]];
    let left = [g[0], g[1], 0.5 * g[2], g[3]];
    let dim = Color::WHITE.fade(0.5);
    if layers >= 1 {
        if sc.view == View::Hood {
            p.set_blend(BlendMode::Normal);
            p.fill(
                &Shape::rect(Rect::from_xywh(g[0], g[1], g[2], g[3])),
                Color::BLACK.with_alpha(0.97),
            );
        }
        picture(p, BlendMode::Add, pics.wash, g, dim);
    }
    if layers >= 2 {
        // The kerbs' light, cumulative to the lit end: two neighbours blended, both sides.
        for (k, pool) in pics.pools.iter().enumerate() {
            let c = Color::rgb_u32(0x3B_82_F6).fade(if k == 0 { 0.6 } else { 0.4 });
            picture(p, BlendMode::Add, *pool, left, c);
            picture(p, BlendMode::Add, *pool, half, c);
        }
    }
    if layers >= 3 {
        line(p, sc, 0.002 * t.sin());
    }
    if layers >= 4 {
        asphalt(p, sc, pics, 40.0 * t, 0.3 * (0.4 * t).sin(), bands);
    }
    if layers >= 5 {
        let near = g[1] + 0.35 * g[3];
        let kerbs = [
            [g[0] + 0.05 * g[2], near - 40.0, 0.36 * g[2], 0.6 * g[3]],
            [g[0] + 0.59 * g[2], near - 40.0, 0.36 * g[2], 0.6 * g[3]],
        ];
        for k in kerbs {
            picture(p, BlendMode::Normal, pics.kerb, k, Color::WHITE);
        }
        for k in kerbs {
            picture(p, BlendMode::Add, pics.face, k, Color::rgb_u32(0x3B_82_F6));
        }
        for k in kerbs {
            picture(p, BlendMode::Add, pics.spill, k, dim);
        }
    }
    if layers >= 6 {
        let gate = [-140.0, sc.horizon + 10.0, 280.0, 130.0];
        picture(p, BlendMode::Normal, pics.gate, gate, Color::WHITE);
        picture(p, BlendMode::Add, pics.gate, gate, dim);
        picture(
            p,
            BlendMode::Add,
            pics.spill,
            [-300.0, sc.horizon + 100.0, 600.0, 120.0],
            dim,
        );
    }
    p.set_blend(BlendMode::Normal);
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tokens = Tokens::load(&root.join("data/design_tokens.json")).unwrap_or_default();
    let ctx = GpuContext::headless()?;
    println!("GPU: {}", ctx.adapter_summary());
    let mut kit = Kit::new(&ctx.device, &ctx.queue, tokens.clone())?;
    println!("GPU timing: {}", kit.set_gpu_timing(true));
    kit.set_palette(Palette::family(&tokens, Family::LiquidGlass.key()));
    let target = Offscreen::new(&ctx.device, W, H);
    let cfg = AppConfig::default();
    let mut up = |w: u32, h: u32, alpha: bool, seed: u32| {
        let px = noise(w, h, alpha, seed);
        kit.images_mut()
            .upload_rgba8(&ctx.device, &ctx.queue, w, h, &px, "arnav road")
    };
    let pics = Pictures {
        tiles: [
            up(1024, 1024, false, 3),
            up(1024, 128, false, 5),
            up(1024, 16, false, 7),
        ],
        wash: up(1440, 320, false, 11),
        pools: [up(720, 320, false, 13), up(720, 320, false, 17)],
        kerb: up(560, 240, true, 19),
        face: up(560, 240, true, 23),
        spill: up(560, 240, true, 29),
        gate: up(560, 260, true, 31),
    };
    let scenes = [
        Scene {
            name: "cockpit",
            view: View::Cockpit,
            ground: [-720.0, -94.0, 1440.0, 334.0],
            horizon: -100.0,
            focal: 1978.18,
        },
        Scene {
            name: "hood",
            view: View::Hood,
            ground: [-600.0, -54.0, 1200.0, 214.0],
            horizon: -60.0,
            focal: 2417.78,
        },
    ];
    let rows = [
        "empty frame",
        "+ road glow",
        "+ kerb light on the road",
        "+ racing line",
        "+ moving asphalt",
        "+ kerbs",
        "+ gate",
    ];
    for sc in &scenes {
        let layout = Layout::from_config(&cfg, &tokens, sc.view, (W, H));
        for (layers, bands) in [(0, 0), (1, 0), (2, 0), (3, 0), (4, 64), (5, 64), (6, 64), (6, 128)] {
            let (mut gpu, mut cpu) = (Vec::new(), Vec::new());
            let (mut draws, mut instances) = (0, 0);
            for f in 0..WARMUP + FRAMES {
                let t0 = std::time::Instant::now();
                {
                    let mut p = kit.begin_frame(&layout);
                    road(&mut p, sc, &pics, layers, bands, f);
                }
                let recorded = t0.elapsed();
                let mut encoder = ctx.device.create_command_encoder(&Default::default());
                let s = kit.render(
                    &ctx.device,
                    &ctx.queue,
                    &mut encoder,
                    target.view(),
                    OFFSCREEN_FORMAT,
                    (W, H),
                    1.0,
                );
                ctx.queue.submit(Some(encoder.finish()));
                kit.frame_submitted();
                let g = kit.gpu_time(&ctx.device);
                if f >= WARMUP {
                    cpu.push(recorded.as_secs_f64() * 1e3);
                    if let Some(g) = g {
                        gpu.push(g.as_secs_f64() * 1e3);
                    }
                }
                (draws, instances) = (s.draw_calls, s.instances);
            }
            let at = |v: &mut Vec<f64>, q: f64| {
                v.sort_by(f64::total_cmp);
                v.get(((v.len().max(1) - 1) as f64 * q) as usize)
                    .copied()
                    .unwrap_or(f64::NAN)
            };
            println!(
                "{:<8} {:<26} bands {:>3} | GPU p50 {:.3} p99 {:.3} ms | record p50 {:.3} ms | {} draws, {} instances",
                sc.name,
                rows[layers],
                bands,
                at(&mut gpu, 0.5),
                at(&mut gpu, 0.99),
                at(&mut cpu, 0.5),
                draws,
                instances
            );
            if ctx.has_failed() {
                return Err("wgpu error".into());
            }
        }
    }
    Ok(())
}
