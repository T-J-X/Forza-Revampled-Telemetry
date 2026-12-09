//! GPU tests of optical glass: the shader against the CPU reference in `fh6_kit::optics`, and
//! the conservation check of `docs/specs/optics.md` §8.
#![cfg(not(target_arch = "wasm32"))]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test helpers: a GPU setup or readback that fails should stop the test with its message"
)]

use fh6_gpu::GpuContext;
use fh6_kit::color::srgb_to_linear;
use fh6_kit::math::vec3;
use fh6_kit::optics::{
    contact_image_radius, fresnel_dielectric, ggx_specular_aniso, ripple_slope, transmittance, view_through, Conductor,
    Dispersion, Profile,
};
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{
    deg, vec2, Brushed, Color, Environment, Gradient, Grooves, Kit, LayerOptions, Layout, OpticalGlass, Painter, Piece,
    PlaneWave, Rect, Refraction, RingLight, Ripple, Shape, StandingWaves, Tokens, Vec2,
};

const W: u32 = 640;
const H: u32 = 480;

fn setup() -> (GpuContext, Kit) {
    let ctx = GpuContext::headless().expect("a DX12 adapter or WARP");
    let kit = Kit::new(&ctx.device, &ctx.queue, Tokens::default()).expect("kit");
    (ctx, kit)
}

/// Renders at one device pixel per local unit, with the origin in the middle of the frame.
fn render(kit: &mut Kit, ctx: &GpuContext, name: &str, draw: impl FnOnce(&mut Painter<'_>)) -> RgbaImage {
    let layout = Layout::centered(vec2(W as f32 * 0.5, H as f32 * 0.5), 1.0, (W, H));
    {
        let mut p = kit.begin_frame(&layout);
        draw(&mut p);
    }
    let target = Offscreen::new(&ctx.device, W, H);
    let mut encoder = ctx.device.create_command_encoder(&Default::default());
    let stats = kit.render(
        &ctx.device,
        &ctx.queue,
        &mut encoder,
        target.view(),
        OFFSCREEN_FORMAT,
        (W, H),
        1.0,
    );
    target.copy_out(&mut encoder);
    ctx.queue.submit(Some(encoder.finish()));
    let img = target.read(&ctx.device).expect("readback");
    assert!(!ctx.has_failed(), "wgpu reported a validation error");
    assert_eq!(stats.dropped, 0);
    if let Ok(dir) = std::env::var("FH6_KIT_DUMP") {
        let _ = img
            .over([0, 0, 0])
            .save_png(&std::path::Path::new(&dir).join(format!("{name}.png")));
    }
    img
}

/// Linear RGB and alpha of the pixel whose centre is nearest `local`.
fn at(img: &RgbaImage, local: Vec2) -> [f32; 4] {
    let x = (W as f32 * 0.5 + local.x).floor() as u32;
    let y = (H as f32 * 0.5 + local.y).floor() as u32;
    let p = img.pixel(x, y).unwrap_or([0; 4]);
    [
        srgb_to_linear(f32::from(p[0]) / 255.0),
        srgb_to_linear(f32::from(p[1]) / 255.0),
        srgb_to_linear(f32::from(p[2]) / 255.0),
        f32::from(p[3]) / 255.0,
    ]
}

/// The largest difference, in 8-bit steps of any channel, between two images at the pixel whose
/// centre is nearest `local`.
fn byte_steps(a: &RgbaImage, b: &RgbaImage, local: Vec2) -> u8 {
    let x = (W as f32 * 0.5 + local.x).floor() as u32;
    let y = (H as f32 * 0.5 + local.y).floor() as u32;
    let (pa, pb) = (a.pixel(x, y).unwrap_or([0; 4]), b.pixel(x, y).unwrap_or([0; 4]));
    pa.iter().zip(pb).map(|(p, q)| p.abs_diff(q)).max().unwrap_or(0)
}

/// Clear sapphire with no light of its own: only what the test adds is seen.
fn dark_sapphire() -> OpticalGlass {
    let mut glass = OpticalGlass::new(&Dispersion::SAPPHIRE);
    glass.light = [0.0; 3];
    glass.env_gain = [0.0; 3];
    glass
}

const FIELD: Rect = Rect {
    min: Vec2 { x: -300.0, y: -220.0 },
    max: Vec2 { x: 300.0, y: 220.0 },
};

#[test]
fn glass_is_invisible_in_a_uniform_field() {
    // Reflected plus transmitted light is all the light there is (optics.md §8): with the same
    // radiance behind the glass and all round it, and no absorption, the glass cannot be seen.
    let (ctx, mut kit) = setup();
    let pieces = [
        Piece::circle(vec2(-150.0, 0.0), 90.0).dome(90.0, 0.0),
        Piece::pill(Rect::from_xywh(-20.0, -40.0, 260.0, 80.0)).section(24.0, 30.0, 10.0),
        Piece::circle(vec2(120.0, 90.0), 50.0).dome(30.0, 6.0),
    ];
    let level = 0.5_f32;
    let img = render(&mut kit, &ctx, "uniform_field", |p| {
        p.fill(
            &Shape::rect(FIELD),
            Color::WHITE.fade(1.0).lerp(Color::BLACK, 1.0 - level),
        );
        let mut glass = OpticalGlass::new(&Dispersion::SAPPHIRE);
        glass.light = [0.0; 3];
        glass.environment = Environment::Uniform;
        glass.env_gain = [level; 3];
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &pieces,
                    smooth: 14.0,
                },
                glass,
            );
        });
    });
    let reference = at(&img, vec2(-280.0, -200.0));
    let mut worst = 0.0_f32;
    for y in (-200..=200).step_by(3) {
        for x in (-290..=290).step_by(3) {
            let px = at(&img, vec2(x as f32, y as f32));
            for c in 0..4 {
                worst = worst.max((px[c] - reference[c]).abs());
            }
        }
    }
    assert!(
        worst <= 0.012,
        "glass shows in a uniform field: worst channel error {worst}"
    );
}

#[test]
fn the_rim_reflects_by_fresnel() {
    // Over black, lit only by a uniform environment of radiance 1, a pixel's value is the
    // Fresnel reflectance at its surface normal. On a hemisphere of radius R the normal at
    // radius r is tilted by asin(r / R).
    let (ctx, mut kit) = setup();
    let radius = 200.0_f32;
    let img = render(&mut kit, &ctx, "fresnel_dome", |p| {
        let mut glass = OpticalGlass::new(&Dispersion::SAPPHIRE);
        glass.light = [0.0; 3];
        glass.environment = Environment::Uniform;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &[Piece::circle(Vec2::ZERO, radius).dome(radius, 0.0)],
                    smooth: 0.0,
                },
                glass,
            );
        });
    });
    let eta = Dispersion::SAPPHIRE.primaries();
    for r in [0.5_f32, 60.0, 120.0, 160.0, 185.0, 195.0] {
        let cos_i = (1.0 - (r / radius) * (r / radius)).sqrt();
        let got = at(&img, vec2(r, 0.5));
        for c in 0..3 {
            let want = fresnel_dielectric(cos_i, eta[c]);
            assert!(
                (got[c] - want).abs() <= 0.02 + want * 0.04,
                "r = {r}, channel {c}: shader {} vs Fresnel {want}",
                got[c]
            );
        }
    }
    let centre = at(&img, vec2(0.5, 0.5));
    assert!(
        centre[2] > centre[0],
        "blue has the higher index, so it reflects a little more: {centre:?}"
    );
}

#[test]
fn refraction_matches_snell_per_channel() {
    // A horizontal ramp under a dome: the value a pixel shows tells where the refracted ray
    // landed. Compared with the CPU trace, with each channel's own index.
    let (ctx, mut kit) = setup();
    let profile = Profile {
        thickness: 120.0,
        bevel: 180.0,
        base: 20.0,
        exponent: 2.0,
    };
    let radius = 180.0_f32;
    let ramp = |x: f32| ((x - FIELD.min.x) / FIELD.width()).clamp(0.0, 1.0);
    let img = render(&mut kit, &ctx, "refraction_ramp", |p| {
        p.fill(
            &Shape::rect(FIELD),
            Gradient::linear(vec2(FIELD.min.x, 0.0), vec2(FIELD.max.x, 0.0))
                .stop(0.0, Color::BLACK)
                .stop(1.0, Color::WHITE),
        );
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::circle(Vec2::ZERO, radius),
                dark_sapphire().with_profile(profile),
            );
        });
    });
    let eta = Dispersion::SAPPHIRE.primaries();
    for x in [-150.0_f32, -100.0, -40.0, 0.5, 60.0, 120.0, 160.0] {
        let outward = if x >= 0.0 { vec2(1.0, 0.0) } else { vec2(-1.0, 0.0) };
        let got = at(&img, vec2(x, 0.5));
        for c in 0..3 {
            let sight = view_through(&profile, radius - x.abs(), outward, eta[c]);
            let want = (1.0 - sight.reflectance) * ramp(x + sight.offset.x);
            assert!(
                (got[c] - want).abs() <= 0.02,
                "x = {x}, channel {c}: shader {} vs traced {want} (offset {})",
                got[c],
                sight.offset.x
            );
        }
    }
    // Outside the glass the ramp is untouched.
    let outside = at(&img, vec2(250.0, 0.5));
    assert!((outside[1] - ramp(250.0)).abs() <= 0.01, "{outside:?}");
}

#[test]
fn tint_follows_the_path_length() {
    // Over white with a black environment, the flat top shows (1 - F) e^(-sigma (H + b)).
    let (ctx, mut kit) = setup();
    let transmit = [0.30_f32, 0.60, 0.90];
    let thin = Profile {
        thickness: 10.0,
        bevel: 12.0,
        base: 10.0,
        exponent: 2.0,
    };
    let thick = Profile {
        thickness: 30.0,
        bevel: 12.0,
        base: 30.0,
        exponent: 2.0,
    };
    let img = render(&mut kit, &ctx, "tint_depth", |p| {
        p.fill(&Shape::rect(FIELD), Color::WHITE);
        p.layer(LayerOptions::glass(0.0), |p| {
            for (x, profile) in [(-140.0, thin), (140.0, thick)] {
                p.fill(
                    &Shape::round_rect(Rect::from_xywh(x - 100.0, -80.0, 200.0, 160.0), 30.0),
                    dark_sapphire().tinted(transmit, 20.0).with_profile(profile),
                );
            }
        });
    });
    let eta = Dispersion::SAPPHIRE.primaries();
    for (x, depth) in [(-140.0_f32, 20.0_f32), (140.0, 60.0)] {
        let got = at(&img, vec2(x, 0.5));
        for c in 0..3 {
            let sigma = fh6_kit::optics::absorption_coefficient(transmit[c], 20.0);
            let want = (1.0 - fresnel_dielectric(1.0, eta[c])) * transmittance(sigma, depth);
            assert!(
                (got[c] - want).abs() <= 0.02,
                "x = {x}, channel {c}: shader {} vs Beer-Lambert {want}",
                got[c]
            );
        }
    }
    let (a, b) = (at(&img, vec2(-140.0, 0.5)), at(&img, vec2(140.0, 0.5)));
    assert!(
        b[0] < a[0] * 0.2,
        "three times the depth cubes the transmittance: {a:?} {b:?}"
    );
}

#[test]
fn close_pieces_bridge_and_far_pieces_do_not() {
    let (ctx, mut kit) = setup();
    let pieces = [
        Piece::circle(vec2(-60.0, 0.0), 40.0),
        Piece::circle(vec2(60.0, 0.0), 40.0),
    ];
    let mut gap = [0.0_f32; 2];
    for (i, smooth) in [0.0_f32, 30.0].into_iter().enumerate() {
        let img = render(&mut kit, &ctx, &format!("blob_{i}"), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &pieces,
                    smooth,
                },
                Color::WHITE,
            );
        });
        gap[i] = at(&img, vec2(0.5, 0.5))[3];
        assert!(at(&img, vec2(-60.0, 0.5))[3] > 0.99, "each disc is filled");
        assert!(at(&img, vec2(0.5, 120.0))[3] < 0.01, "nothing far from the pieces");
    }
    assert!(
        gap[0] < 0.01 && gap[1] > 0.99,
        "plain union {} vs smooth union {}",
        gap[0],
        gap[1]
    );
}

#[test]
fn highlights_follow_the_light() {
    // The brightest pixel of a dome under the studio and the key light lies towards the light,
    // and turns with it.
    let (ctx, mut kit) = setup();
    let radius = 150.0_f32;
    let mut centroids = Vec::new();
    for azimuth in [deg(-135.0), deg(-45.0)] {
        let img = render(
            &mut kit,
            &ctx,
            &format!("light_{}", azimuth.to_degrees().round()),
            |p| {
                let mut glass = OpticalGlass::new(&Dispersion::SAPPHIRE);
                glass.light = [6.0; 3];
                glass.aim(azimuth, deg(40.0), Vec2::ZERO);
                p.layer(LayerOptions::glass(0.0), |p| {
                    p.fill(
                        &Shape::Blob {
                            pieces: &[Piece::circle(Vec2::ZERO, radius).dome(radius * 0.6, 0.0)],
                            smooth: 0.0,
                        },
                        glass,
                    );
                });
            },
        );
        let (mut sx, mut sy, mut sw) = (0.0_f32, 0.0_f32, 0.0_f32);
        for y in (-150..=150).step_by(2) {
            for x in (-150..=150).step_by(2) {
                let px = at(&img, vec2(x as f32, y as f32));
                let w = (px[0] + px[1] + px[2]).powi(2);
                sx += w * x as f32;
                sy += w * y as f32;
                sw += w;
            }
        }
        assert!(sw > 0.0, "the dome reflects something");
        centroids.push(vec2(sx / sw, sy / sw));
    }
    let (up_left, up_right) = (centroids[0], centroids[1]);
    assert!(up_left.x < -5.0 && up_left.y < -5.0, "lit from up-left: {up_left:?}");
    assert!(up_right.x > 5.0 && up_right.y < -5.0, "lit from up-right: {up_right:?}");
}

#[test]
fn materialise_grows_the_lens_and_never_fades() {
    // At materialise 0 the piece has no thickness: it bends nothing and reflects only its
    // face-on Fresnel share. The backdrop under it is as bright as beside it.
    let (ctx, mut kit) = setup();
    let img = render(&mut kit, &ctx, "materialise_0", |p| {
        p.fill(&Shape::rect(FIELD), Color::WHITE);
        let mut glass = dark_sapphire();
        glass.materialize = 0.0;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &[Piece::circle(Vec2::ZERO, 120.0).dome(120.0, 30.0)],
                    smooth: 0.0,
                },
                glass,
            );
        });
    });
    let eta = Dispersion::SAPPHIRE.primaries();
    for r in [0.5_f32, 60.0, 110.0] {
        let got = at(&img, vec2(r, 0.5));
        let want = 1.0 - fresnel_dielectric(1.0, eta[1]);
        assert!((got[1] - want).abs() <= 0.02, "r = {r}: {} vs flat {want}", got[1]);
    }
}

#[test]
fn a_ripple_bends_only_where_it_stands() {
    // optics.md §2, surface waves. A flat face shows the ramp under it unbent. A ring packet
    // tilts the surface by atan(dη/dr) where it stands, so the refracted ray lands
    // (H + b) tan(θi − θt) away, and the face is still everywhere else.
    let (ctx, mut kit) = setup();
    let profile = Profile {
        thickness: 20.0,
        bevel: 20.0,
        base: 30.0,
        exponent: 2.0,
    };
    let wave = Ripple {
        center: Vec2::ZERO,
        radius: 100.0,
        amplitude: 1.5,
        wavelength: 24.0,
    };
    let ramp = |x: f32| ((x - FIELD.min.x) / FIELD.width()).clamp(0.0, 1.0);
    let mut shot = |name: &str, ripple: Ripple| {
        render(&mut kit, &ctx, name, |p| {
            p.fill(
                &Shape::rect(FIELD),
                Gradient::linear(vec2(FIELD.min.x, 0.0), vec2(FIELD.max.x, 0.0))
                    .stop(0.0, Color::BLACK)
                    .stop(1.0, Color::WHITE),
            );
            let mut glass = dark_sapphire().with_profile(profile);
            glass.ripple = ripple;
            p.layer(LayerOptions::glass(0.0), |p| {
                p.fill(&Shape::circle(Vec2::ZERO, 200.0), glass);
            });
        })
    };
    let still = shot("ripple_still", Ripple::default());
    let rippled = shot("ripple", wave);
    let eta = Dispersion::SAPPHIRE.primaries()[1];
    let depth = profile.thickness + profile.base;
    // Along +x the wave's slope is dη/dx. Green shows (1 − F) ramp(x + Δ) with Snell's Δ.
    for x in [88.5_f32, 94.5, 97.5, 103.5, 106.5, 112.5] {
        let slope = ripple_slope(wave.amplitude, wave.wavelength, wave.radius, x);
        let tilt = slope.atan();
        let inside = (tilt.sin() / eta).asin();
        // The normal leans to -slope, and the ray bends towards the normal's foot: +slope.
        let offset = depth * (tilt - inside).tan();
        let want = (1.0 - fresnel_dielectric(tilt.cos(), eta)) * ramp(x + offset);
        let got = at(&rippled, vec2(x, 0.5))[1];
        assert!(
            (got - want).abs() <= 0.012,
            "x = {x}: shader {got} vs traced {want} (slope {slope}, offset {offset})"
        );
    }
    // The steep flanks really move the picture (so the check above is not vacuous).
    let moved = at(&rippled, vec2(94.5, 0.5))[1] - at(&still, vec2(94.5, 0.5))[1];
    assert!(moved.abs() > 0.008, "the flank moved the ramp by {moved}");
    // More than three wavelengths from the ring, and with no wave, nothing changes.
    for pos in [vec2(3.5, 0.5), vec2(-12.5, 14.5), vec2(0.5, -176.5), vec2(176.5, 0.5)] {
        assert_eq!(at(&still, pos), at(&rippled, pos), "{pos:?}");
    }
}

/// A black-to-white ramp across the field, under the glass.
fn ramp_field(p: &mut Painter<'_>) {
    ramp_band(p, vec2(FIELD.min.x, 0.0), vec2(FIELD.max.x, 0.0));
}

/// A black-to-white ramp from `from` to `to`, flat beyond them, over the whole field.
fn ramp_band(p: &mut Painter<'_>, from: Vec2, to: Vec2) {
    p.fill(
        &Shape::rect(FIELD),
        Gradient::linear(from, to)
            .stop(0.0, Color::BLACK)
            .stop(1.0, Color::WHITE),
    );
}

#[test]
fn standing_waves_bend_by_their_exact_slope() {
    // optics.md §2, standing waves. Two plane waves 60° apart tilt a flat face by
    // atan(|∇η|) along ∇η, so the refracted ray lands (H + b) tan(θi − θt) away along it.
    // A steep ramp along x, then along y, reads both components of that shift.
    let (ctx, mut kit) = setup();
    let profile = Profile {
        thickness: 20.0,
        bevel: 20.0,
        base: 30.0,
        exponent: 2.0,
    };
    let mut waves = StandingWaves::new(vec2(-7.0, 3.0), core::f32::consts::TAU / 40.0);
    for (angle, amplitude, phase) in [(0.0_f32, 2.5_f32, 0.4_f32), (60.0, 1.6, -1.1)] {
        let (s, c) = angle.to_radians().sin_cos();
        waves.push(PlaneWave {
            direction: vec2(c, s),
            amplitude,
            phase,
        });
    }
    let half = 100.0_f32;
    let eta = Dispersion::SAPPHIRE.primaries()[1];
    let depth = profile.thickness + profile.base;
    for axis in [vec2(1.0, 0.0), vec2(0.0, 1.0)] {
        let mut shot = |name: &str, standing: StandingWaves| {
            render(&mut kit, &ctx, name, |p| {
                ramp_band(p, axis * -half, axis * half);
                let mut glass = dark_sapphire().with_profile(profile);
                glass.standing = standing;
                p.layer(LayerOptions::glass(0.0), |p| {
                    p.fill(&Shape::circle(Vec2::ZERO, 200.0), glass);
                });
            })
        };
        let tag = if axis.x > 0.5 { "x" } else { "y" };
        let still = shot(&format!("standing_still_{tag}"), StandingWaves::default());
        let waved = shot(&format!("standing_{tag}"), waves);
        let ramp = |q: Vec2| ((q.dot(axis) + half) / (2.0 * half)).clamp(0.0, 1.0);
        let mut moved = 0.0_f32;
        for i in 0..36 {
            // Points along the ramp's axis, spread a little across it, all on the flat top.
            let along = -82.5 + 4.7 * i as f32;
            let across = -20.5 + 9.0 * (i % 5) as f32;
            let pos = axis * along + vec2(axis.y, axis.x) * across + vec2(0.0, 0.0);
            let g = waves.sample(pos).gradient;
            let tilt = g.length().atan();
            let inside = (tilt.sin() / eta).asin();
            let dir = if g.length() > 1e-9 {
                g * (1.0 / g.length())
            } else {
                Vec2::ZERO
            };
            let offset = depth * (tilt - inside).tan();
            let want = (1.0 - fresnel_dielectric(tilt.cos(), eta)) * ramp(pos + dir * offset);
            let got = at(&waved, pos)[1];
            assert!(
                (got - want).abs() <= 0.012,
                "{tag} ramp, {pos:?}: shader {got} vs traced {want} (gradient {g:?})"
            );
            moved = moved.max((got - at(&still, pos)[1]).abs());
        }
        assert!(moved > 0.02, "{tag} ramp: the waves moved it by at most {moved}");
    }
}

#[test]
fn still_standing_waves_are_the_still_surface() {
    // Zero amplitudes are no waves at all, and a still zone that covers the whole piece pins
    // every pixel of it: both write exactly the pixels of the plain flat piece, glass and metal.
    let (ctx, mut kit) = setup();
    let spin = 0.3;
    let silent = StandingWaves::symmetric(Vec2::ZERO, 0.2, 6, 0.0, spin);
    let pinned = StandingWaves::symmetric(Vec2::ZERO, 0.2, 6, 2.0, spin).still(260.0, 10.0);
    let mut sapphire = dark_sapphire();
    sapphire.env_gain = [0.7; 3];
    sapphire.light = [1.5; 3];
    let mut mercury = OpticalGlass::metal(Conductor::mercury());
    mercury.light = [1.5; 3];
    for (label, base) in [("glass", sapphire), ("metal", mercury)] {
        let mut shot = |name: &str, standing: StandingWaves| {
            render(&mut kit, &ctx, &format!("{label}_{name}"), |p| {
                ramp_field(p);
                let mut piece = base.with_profile(Profile {
                    thickness: 18.0,
                    bevel: 30.0,
                    base: 6.0,
                    exponent: 2.0,
                });
                piece.standing = standing;
                p.layer(LayerOptions::glass(0.0), |p| {
                    p.fill(&Shape::circle(Vec2::ZERO, 200.0), piece);
                });
            })
        };
        let flat = shot("flat", StandingWaves::default());
        assert!(flat.covered() > 0);
        assert!(
            shot("silent", silent).pixels == flat.pixels,
            "{label}: zero amplitude changed pixels"
        );
        assert!(
            shot("pinned", pinned).pixels == flat.pixels,
            "{label}: a pinned surface changed pixels"
        );
    }
}

#[test]
fn a_metal_reflects_by_its_complex_fresnel() {
    // optics.md §3, conductors. Lit only by a uniform environment of radiance 1, each pixel of
    // a metal dome is the conductor's Fresnel reflectance at its normal, per channel. A metal
    // is opaque: nothing under it shows, and it covers the game fully.
    let (ctx, mut kit) = setup();
    let radius = 200.0_f32;
    // Mercury is nearly neutral, so a made-up metal whose channels differ checks that each
    // channel takes its own index.
    let tinted = Conductor {
        n: [0.25, 1.1, 2.6],
        k: [3.2, 2.2, 0.9],
    };
    for hg in [Conductor::mercury(), tinted] {
        let mut shot = |name: &str, under: bool| {
            render(&mut kit, &ctx, name, |p| {
                if under {
                    ramp_field(p);
                }
                let mut metal = OpticalGlass::metal(hg);
                metal.light = [0.0; 3];
                metal.environment = Environment::Uniform;
                p.layer(LayerOptions::glass(0.0), |p| {
                    p.fill(
                        &Shape::Blob {
                            pieces: &[Piece::circle(Vec2::ZERO, radius).dome(radius, 0.0)],
                            smooth: 0.0,
                        },
                        metal,
                    );
                });
            })
        };
        let over_black = shot("mercury_dome", false);
        let over_ramp = shot("mercury_dome_ramp", true);
        for r in [0.5_f32, 60.0, 120.0, 160.0, 185.0, 195.0] {
            let cos_i = (1.0 - (r / radius) * (r / radius)).sqrt();
            let want = hg.reflectance(cos_i);
            // Near the rim the normal turns about 1.5° per pixel, so the pixel centre's normal and
            // the traced one differ more there.
            let tol = if r > 190.0 { 0.02 } else { 0.01 };
            for pos in [vec2(r, 0.5), vec2(-r, 0.5), vec2(0.5, r)] {
                let got = at(&over_black, pos);
                for c in 0..3 {
                    assert!(
                        (got[c] - want[c]).abs() <= tol,
                        "{pos:?}, channel {c}: shader {} vs Fresnel {}",
                        got[c],
                        want[c]
                    );
                }
                assert!((got[3] - 1.0).abs() < 1e-6, "a metal is opaque: alpha {}", got[3]);
                // The metal writes its value over what is under it, which a GPU may round to
                // either neighbouring 8-bit step (the Windows gate: 226 against 227, linear 0.7605
                // against 0.7682); the ramp showing through would move it by up to 255 steps.
                let steps = byte_steps(&over_ramp, &over_black, pos);
                assert!(steps <= 1, "the ramp under the metal showed at {pos:?}: {steps} steps");
            }
        }
    }
    let face_on = tinted.reflectance(1.0);
    assert!(
        face_on[0] - face_on[2] > 0.2,
        "the tinted metal's channels differ: {face_on:?}"
    );
}

#[test]
fn a_ring_light_shows_where_a_facet_mirrors_it() {
    // optics.md §7, ring light. A mercury dome under the studio, with and without a ring 20° off
    // axis lit from 10 o'clock round through 3 to 8 o'clock (−100° to 100°): the difference is
    // the ring's radiance times the metal's Fresnel reflectance, exactly where the dome tilts
    // 10° (half the ring's angle) towards a lit azimuth, and nothing elsewhere. A flat mirror
    // never sees it, and the ring leaves the waves sharing its record untouched.
    let (ctx, mut kit) = setup();
    let radius = 200.0_f32;
    let hg = Conductor::mercury();
    let radiance = [0.6, 0.4, 0.2];
    let ring = RingLight::new(deg(20.0), deg(3.0), radiance).arc(deg(-100.0), deg(100.0));
    let mut shot = |name: &str, ring: RingLight, flat: bool| {
        render(&mut kit, &ctx, name, |p| {
            let mut metal = OpticalGlass::metal(hg);
            metal.light = [0.0; 3];
            metal.ring = ring;
            p.layer(LayerOptions::glass(0.0), |p| {
                if flat {
                    p.fill(&Shape::circle(Vec2::ZERO, radius), metal);
                } else {
                    p.fill(
                        &Shape::Blob {
                            pieces: &[Piece::circle(Vec2::ZERO, radius).dome(radius, 0.0)],
                            smooth: 0.0,
                        },
                        metal,
                    );
                }
            });
        })
    };
    let lit = shot("ring_light_dome", ring, false);
    let unlit = shot("ring_light_dome_off", RingLight::default(), false);
    let tilt_r = radius * ring.facet_tilt().sin();
    for (pos, inside) in [
        (vec2(tilt_r, 0.5), true),
        (vec2(0.5, -tilt_r), true),
        (vec2(0.5, tilt_r), true),
        (vec2(-tilt_r, 0.5), false),
        (vec2(tilt_r * 0.5, 0.5), false),
        (vec2(tilt_r * 1.7, 0.5), false),
    ] {
        // The pixel's centre, which the shader shades.
        let c = vec2(pos.x.floor() + 0.5, pos.y.floor() + 0.5);
        let cos_t = (1.0 - (c.length() / radius).powi(2)).sqrt();
        let fres = hg.reflectance(cos_t);
        let (got, base) = (at(&lit, pos), at(&unlit, pos));
        for ch in 0..3 {
            let want = if inside { radiance[ch] * fres[ch] } else { 0.0 };
            let diff = got[ch] - base[ch];
            assert!(
                (diff - want).abs() <= 0.01,
                "{pos:?}, channel {ch}: ring adds {diff}, want {want}"
            );
        }
    }
    // A flat mirror looks straight back along the axis: no ring, pixel for pixel.
    assert!(
        shot("ring_light_flat", ring, true).pixels == shot("ring_light_flat_off", RingLight::default(), true).pixels,
        "a flat mirror showed the ring"
    );
    // An empty arc is no light at all.
    assert!(
        shot("ring_light_empty", ring.arc(1.0, 1.0), false).pixels == unlit.pixels,
        "an empty arc lit the dome"
    );
    // Under a uniform environment the ring is off, and the standing waves in the same record
    // draw exactly as they do alone.
    let mut waved = |name: &str, ring: RingLight| {
        render(&mut kit, &ctx, name, |p| {
            let mut metal = OpticalGlass::metal(hg);
            metal.light = [0.0; 3];
            metal.environment = Environment::Uniform;
            metal.standing = StandingWaves::symmetric(Vec2::ZERO, 0.08, 3, 4.0, 0.3);
            metal.ring = ring;
            p.layer(LayerOptions::glass(0.0), |p| {
                p.fill(&Shape::circle(Vec2::ZERO, radius), metal);
            });
        })
    };
    assert!(
        waved("ring_light_waves", ring).pixels == waved("ring_light_waves_off", RingLight::default()).pixels,
        "the ring changed the waves or lit a uniform environment"
    );
}

#[test]
fn a_brushed_metal_lobe_follows_its_grooves() {
    // optics.md §7, brushed metal. Flat mercury lit only by the key light, 20° off the normal from
    // 3 o'clock, so the half vector tilts 10° towards +x. Each pixel is the anisotropic lobe
    // F(h.v) E D G / (4 cos θv): large where the grooves run across that tilt (the rough way),
    // small where they run along it. Every groove mode is checked where its grooves run along x
    // and where they run along y.
    let (ctx, mut kit) = setup();
    let brushed = |grooves: Grooves| Brushed::from_principled(0.3, 0.85, grooves);
    let hg = Conductor::mercury();
    let e = 0.3_f32;
    let (sl, cl) = deg(20.0).sin_cos();
    let light = vec3(sl, 0.0, cl);
    let mut shot = |name: &str, grooves: Grooves, rect: bool| {
        render(&mut kit, &ctx, name, |p| {
            let mut metal = OpticalGlass::metal(hg);
            metal.environment = Environment::Uniform;
            metal.env_gain = [0.0; 3];
            metal.light = [e; 3];
            metal.light_dir = light;
            metal.brushed = Some(brushed(grooves));
            p.layer(LayerOptions::glass(0.0), |p| {
                if rect {
                    p.fill(&Shape::rect(Rect::from_xywh(-150.0, -100.0, 300.0, 200.0)), metal);
                } else {
                    p.fill(&Shape::circle(Vec2::ZERO, 150.0), metal);
                }
            });
        })
    };
    let b = brushed(Grooves::Fixed(0.0));
    let h = (light + vec3(0.0, 0.0, 1.0)).normalize_or_zero();
    let fres = hg.reflectance(h.z);
    // The lobe with the grooves along x, then along y (the surface frame is x along the grooves).
    let along_x = e * cl * ggx_specular_aniso(vec3(light.x, light.y, cl), vec3(0.0, 0.0, 1.0), b.along, b.across);
    let along_y = e * cl * ggx_specular_aniso(vec3(light.y, -light.x, cl), vec3(0.0, 0.0, 1.0), b.along, b.across);
    assert!(
        along_y > 20.0 * along_x,
        "the rough way is far brighter: {along_y} vs {along_x}"
    );
    let check = |img: &RgbaImage, pos: Vec2, lobe: f32, what: &str| {
        let got = at(img, pos);
        for c in 0..3 {
            let want = fres[c] * lobe;
            assert!(
                (got[c] - want).abs() <= 0.004 + 0.03 * want,
                "{what} at {pos:?}, channel {c}: shader {} vs lobe {want}",
                got[c]
            );
        }
    };
    let fixed_x = shot("brushed_fixed_x", Grooves::Fixed(0.0), false);
    let fixed_y = shot("brushed_fixed_y", Grooves::Fixed(deg(90.0)), false);
    for pos in [vec2(0.5, 0.5), vec2(-60.5, 40.5)] {
        check(&fixed_x, pos, along_x, "fixed along x");
        check(&fixed_y, pos, along_y, "fixed along y");
    }
    let turned = shot("brushed_concentric", Grooves::Concentric(Vec2::ZERO), false);
    check(&turned, vec2(80.5, 0.5), along_y, "concentric, right of the centre");
    check(&turned, vec2(0.5, 80.5), along_x, "concentric, below the centre");
    let sunray = shot("brushed_radial", Grooves::Radial(Vec2::ZERO), false);
    check(&sunray, vec2(80.5, 0.5), along_x, "radial, right of the centre");
    check(&sunray, vec2(0.5, 80.5), along_y, "radial, below the centre");
    let plate = shot("brushed_outline", Grooves::AlongOutline, true);
    check(
        &plate,
        vec2(-140.5, 0.5),
        along_y,
        "along the outline, by the left edge",
    );
    check(&plate, vec2(0.5, -90.5), along_x, "along the outline, by the top edge");
    check(
        &plate,
        vec2(0.5, 60.5),
        along_x,
        "along the outline, inside the level top",
    );
}

#[test]
fn a_contact_magnifier_magnifies_by_its_law() {
    // optics.md §4, contact magnifier. A ×2.5 sapphire loupe (a hemisphere on a base) over a
    // ramp: each pixel at radius r shows the ramp at the traced content radius x(r), dimmed by
    // the Fresnel loss. Checked out to 0.7 R, where the surface tilts 44°; further out it also
    // mirrors the plane around it (§7), which this check leaves to the CPU tests.
    let (ctx, mut kit) = setup();
    let radius = 100.0_f32;
    let eta = Dispersion::SAPPHIRE.primaries()[1];
    let profile = Profile::magnifier(radius, 2.5, eta).expect("×2.5 is reachable");
    let img = render(&mut kit, &ctx, "contact_magnifier", |p| {
        ramp_band(p, vec2(-radius, 0.0), vec2(radius, 0.0));
        let glass = dark_sapphire().with_profile(profile);
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(&Shape::circle(Vec2::ZERO, radius), glass);
        });
    });
    let ramp = |x: f32| ((x + radius) / (2.0 * radius)).clamp(0.0, 1.0);
    for r in [0.5_f32, 10.5, 25.5, 40.5, 55.5, 65.5, 70.5] {
        let x = contact_image_radius(&profile, radius, r, eta);
        let loss = view_through(&profile, radius - r, vec2(1.0, 0.0), eta).reflectance;
        let want = (1.0 - loss) * ramp(x);
        let got = at(&img, vec2(r, 0.5))[1];
        assert!(
            (got - want).abs() <= 0.012,
            "r = {r}: shader {got} vs traced {want} (x = {x})"
        );
    }
    // The centre really magnifies: 40 px out shows the ramp only about 16 px out.
    assert!(contact_image_radius(&profile, radius, 40.0, eta) < 17.0);
}

#[test]
fn a_lens_drawn_band_by_band_under_clips_is_the_lens_drawn_once() {
    // A glass draw under a clip is trimmed to the clip, but its optics still come from the whole
    // shape. So a lens drawn once per tile, each tile under its own pixel-aligned clip, writes the
    // pixels of the lens drawn once under a clip around all the tiles, while each draw rasterises
    // only its own tile. Only rounding differs: the local position is interpolated across a
    // smaller quad, which moves a steep rim's value by at most one 8-bit step at a few pixels. The tiles are a rim band split into strips plus the
    // flat middle, as a dash draws a lens whose middle it leaves out. Both glass materials, over
    // a scene with detail to refract.
    let (ctx, mut kit) = setup();
    let lens = Rect::from_xywh(-250.0, -150.0, 500.0, 300.0);
    let band = 40.0;
    let xs = [lens.min.x - 2.0, lens.min.x + band, lens.max.x - band, lens.max.x + 2.0];
    let ys = [lens.min.y - 2.0, lens.min.y + band, lens.max.y - band, lens.max.y + 2.0];
    let tiles: [Rect; 9] = std::array::from_fn(|i| {
        let (c, r) = (i % 3, i / 3);
        Rect::from_points(vec2(xs[c], ys[r]), vec2(xs[c + 1], ys[r + 1]))
    });
    let around = Rect::from_points(vec2(xs[0], ys[0]), vec2(xs[3], ys[3]));
    let scene = |p: &mut Painter<'_>| {
        p.fill(
            &Shape::rect(FIELD),
            Gradient::linear(vec2(FIELD.min.x, FIELD.min.y), vec2(FIELD.max.x, FIELD.max.y))
                .stop(0.0, Color::rgb_u32(0x102040))
                .stop(1.0, Color::rgb_u32(0xF0C060)),
        );
        for i in 0..12 {
            let x = -275.0 + i as f32 * 50.0;
            p.fill(&Shape::rect(Rect::from_xywh(x, -200.0, 6.0, 400.0)), Color::WHITE);
        }
    };
    let mut optic = OpticalGlass::new(&Dispersion::SAPPHIRE).with_profile(Profile {
        thickness: 18.0,
        bevel: 30.0,
        base: 6.0,
        exponent: 2.0,
    });
    optic.absorption = [0.004, 0.002, 0.001];
    let mut frosted = optic;
    frosted.frost = 0.6;
    // (name, paint, the layer's frost sigma): frost samples the backdrop well past the quad.
    let paints: [(&str, fh6_kit::Paint, f32); 3] = [
        ("optic", optic.into(), 0.0),
        ("liquid", fh6_kit::Glass::default().into(), 0.0),
        ("optic_frosted", frosted.into(), 12.0),
    ];
    for (name, paint, sigma) in paints {
        let whole = render(&mut kit, &ctx, &format!("bands_whole_{name}"), |p| {
            scene(p);
            p.layer(LayerOptions::glass(sigma), |p| {
                p.scoped(|p| {
                    p.clip(around, 0.0);
                    p.fill(&Shape::round_rect(lens, 36.0), paint);
                });
            });
        });
        let banded = render(&mut kit, &ctx, &format!("bands_tiled_{name}"), |p| {
            scene(p);
            p.layer(LayerOptions::glass(sigma), |p| {
                for tile in tiles {
                    p.scoped(|p| {
                        p.clip(tile, 0.0);
                        p.fill(&Shape::round_rect(lens, 36.0), paint);
                    });
                }
            });
        });
        let (mut differ, mut worst) = (0_usize, 0_u8);
        for (a, b) in whole.pixels.iter().zip(&banded.pixels) {
            differ += usize::from(a != b);
            worst = worst.max(a.abs_diff(*b));
        }
        assert!(
            worst <= 1 && differ * 10_000 <= whole.pixels.len(),
            "{name}: {differ} bytes differ between the tiled and whole lens, by up to {worst}"
        );
        // The lens really shows (so the check above is not vacuous).
        let plain = render(&mut kit, &ctx, &format!("bands_plain_{name}"), |p| scene(p));
        let moved = whole.pixels.iter().zip(&plain.pixels).filter(|(a, b)| a != b).count();
        assert!(moved > 10_000, "{name}: the lens changed only {moved} bytes");
    }
}

/// A disc whose outer bevel tilts past 45°, so its edge mirrors the plane around it (§7).
const MIRROR_RADIUS: f32 = 100.0;
const MIRROR_PROFILE: Profile = Profile {
    thickness: 45.0,
    bevel: 100.0,
    base: 24.0,
    exponent: 2.0,
};

#[test]
fn far_content_mirrored_in_the_bevel_is_filtered_not_point_sampled() {
    // optics.md §7, the plane under the piece, and the pixel footprint. Past 45° the bevel
    // mirrors the plane around the piece, minified many times over: one pixel there mirrors a
    // long strip of the plane. A thin bright bar 80 px outside the disc must show there as that
    // strip's average, a faint reflection that holds still when the bar moves by two pixels,
    // never as point-sampled specks that jump on and off (the stray glyph fragments and dotted
    // arcs of the VernierLoupe panel and the pilot's gear lens). Nothing reaches past the outline.
    let (ctx, mut kit) = setup();
    let scene = |bar_x: f32| {
        move |p: &mut Painter<'_>| {
            p.fill(&Shape::rect(Rect::from_xywh(bar_x, -60.0, 6.0, 120.0)), Color::WHITE);
            p.layer(LayerOptions::glass(0.0), |p| {
                p.fill(
                    &Shape::circle(Vec2::ZERO, MIRROR_RADIUS),
                    dark_sapphire().with_profile(MIRROR_PROFILE),
                );
            });
        }
    };
    let a = render(&mut kit, &ctx, "mirror_far_bar_a", scene(180.0));
    let b = render(&mut kit, &ctx, "mirror_far_bar_b", scene(182.0));
    let (mut jump, mut peak, mut sum_a, mut sum_b) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
    let mut outside = 0.0_f32;
    for yi in -100..100 {
        for xi in 0..175 {
            let q = vec2(xi as f32 + 0.5, yi as f32 + 0.5);
            let r = q.length();
            let (va, vb) = (at(&a, q), at(&b, q));
            if r < MIRROR_RADIUS - 0.5 && r > MIRROR_RADIUS - 20.0 {
                jump = jump.max((va[1] - vb[1]).abs());
                peak = peak.max(va[1]).max(vb[1]);
                sum_a += va[1];
                sum_b += vb[1];
            } else if r > MIRROR_RADIUS + 1.5 && q.x < 178.0 {
                outside = outside.max(va[0].max(va[1]).max(va[2]).max(va[3]));
            }
        }
    }
    assert!(
        jump <= 0.01,
        "a 2 px move of a bar 80 px away changes a bevel pixel by {jump}: the plane is point-sampled"
    );
    assert!(peak <= 0.05, "the bevel shows the far bar at {peak} of its radiance");
    assert!(
        sum_a > 0.05,
        "the bevel no longer mirrors the plane around it at all ({sum_a})"
    );
    assert!(
        (sum_a - sum_b).abs() <= 0.15 * sum_a,
        "the mirrored bar's light should barely change with a 2 px move: {sum_a} vs {sum_b}"
    );
    assert!(outside <= 0.0, "light past the outline away from the bar: {outside}");
}

#[test]
fn a_uniform_plane_mirrored_in_the_bevel_is_the_plane() {
    // optics.md §7 and §8: the bevel past 45° mirrors the plane, so over a uniform plane with no
    // light of its own a piece is invisible there: F of the plane reflected plus 1 - F of it
    // transmitted. A filter that darkened or shifted the mirrored plane would show as a ring.
    let (ctx, mut kit) = setup();
    let level = 0.5_f32;
    let img = render(&mut kit, &ctx, "mirror_uniform_plane", |p| {
        p.fill(&Shape::rect(FIELD), Color::WHITE.lerp(Color::BLACK, 1.0 - level));
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::circle(Vec2::ZERO, MIRROR_RADIUS),
                dark_sapphire().with_profile(MIRROR_PROFILE),
            );
        });
    });
    let reference = at(&img, vec2(-280.0, -200.0));
    let eta = Dispersion::SAPPHIRE.primaries()[1];
    let mut checked = 0;
    for inset in [1.5_f32, 2.5, 3.5, 4.5, 6.5] {
        let sight = view_through(&MIRROR_PROFILE, inset, vec2(1.0, 0.0), eta);
        // Only where the mirrored ray clearly meets the plane (r_z below -0.3), not the studio.
        if 2.0 * sight.normal.z * sight.normal.z - 1.0 > -0.3 {
            continue;
        }
        checked += 1;
        for dir in [vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.6, -0.8)] {
            let got = at(&img, dir * (MIRROR_RADIUS - inset));
            assert!(
                (got[1] - reference[1]).abs() <= 0.012,
                "inset {inset} towards {dir:?}: {} where the plane is {}",
                got[1],
                reference[1]
            );
        }
    }
    assert!(checked >= 3, "too few insets mirror the plane ({checked})");
}

#[test]
fn the_mirrored_plane_reads_nothing_an_earlier_frame_left() {
    // The backdrop's mips are built only round a layer's glass (renderer.rs `backdrop_mips`),
    // so texels further out still hold what an earlier frame drew there. The glass must never
    // read them: the same frame drawn after a bright full-field frame and after a dark one is
    // the same, byte for byte (with too thin a margin round the mips it was not).
    let (ctx, mut kit) = setup();
    let lens = |p: &mut Painter<'_>, at: Vec2| {
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::circle(at, 70.0),
                dark_sapphire().with_profile(Profile {
                    thickness: 40.0,
                    bevel: 70.0,
                    base: 30.0,
                    exponent: 2.0,
                }),
            );
        });
    };
    let frame = |p: &mut Painter<'_>| {
        p.fill(&Shape::rect(Rect::from_xywh(-40.0, 90.0, 80.0, 8.0)), Color::WHITE);
        lens(p, vec2(0.0, 0.0));
    };
    let bright = |p: &mut Painter<'_>| {
        for i in 0..30 {
            let x = -300.0 + i as f32 * 20.0;
            p.fill(&Shape::rect(Rect::from_xywh(x, -220.0, 10.0, 440.0)), Color::WHITE);
        }
        lens(p, vec2(-180.0, 120.0));
    };
    let dark = |p: &mut Painter<'_>| lens(p, vec2(200.0, -150.0));
    let _ = render(&mut kit, &ctx, "stale_bright", bright);
    let after_bright = render(&mut kit, &ctx, "stale_frame_a", frame);
    let _ = render(&mut kit, &ctx, "stale_dark", dark);
    let after_dark = render(&mut kit, &ctx, "stale_frame_b", frame);
    let differ = after_bright
        .pixels
        .iter()
        .zip(&after_dark.pixels)
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(differ, 0, "{differ} bytes of the frame depend on the frame before it");
    // The lens really mirrors the plane here (so the check above is not vacuous): a pixel or
    // two inside its rim, where the bevel turns past 70°, the ray it mirrors meets the bar 20 to
    // 28 px below the lens.
    let lit = (0..16).any(|i| at(&after_dark, vec2(0.5, 70.0 - i as f32 * 0.5))[1] > 0.0);
    assert!(lit, "the lens mirrors nothing of the bar under it");
}

/// The detail plane's rectangle round a lens of `radius` at the centre.
fn plane_round(radius: f32) -> Rect {
    Rect::from_center_size(Vec2::ZERO, vec2(2.0 * radius + 20.0, 2.0 * radius + 20.0))
}

#[test]
fn a_magnifier_reads_the_detail_plane_by_the_same_law() {
    // The contact magnifier of `a_contact_magnifier_magnifies_by_its_law`, with the ramp on the
    // detail plane at 2.5 texels a pixel and the glass reading it (Refraction::Detail): the
    // plane is mapped to the same place, so every traced radius reads the same ramp value.
    let (ctx, mut kit) = setup();
    let radius = 100.0_f32;
    let eta = Dispersion::SAPPHIRE.primaries()[1];
    let profile = Profile::magnifier(radius, 2.5, eta).expect("×2.5 is reachable");
    let img = render(&mut kit, &ctx, "detail_magnifier", |p| {
        p.detail_plane(plane_round(radius), 2.5, |p| {
            ramp_band(p, vec2(-radius, 0.0), vec2(radius, 0.0));
        });
        let mut glass = dark_sapphire().with_profile(profile);
        glass.refraction = Refraction::Detail;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(&Shape::circle(Vec2::ZERO, radius), glass);
        });
    });
    let ramp = |x: f32| ((x + radius) / (2.0 * radius)).clamp(0.0, 1.0);
    for r in [0.5_f32, 10.5, 25.5, 40.5, 55.5, 65.5, 70.5] {
        let x = contact_image_radius(&profile, radius, r, eta);
        let loss = view_through(&profile, radius - r, vec2(1.0, 0.0), eta).reflectance;
        let want = (1.0 - loss) * ramp(x);
        let got = at(&img, vec2(r, 0.5))[1];
        assert!(
            (got - want).abs() <= 0.012,
            "r = {r}: shader {got} vs traced {want} (x = {x})"
        );
    }
    // The plane is not drawn into the scene: outside the lens the frame stays black.
    assert_eq!(at(&img, vec2(0.5, radius + 5.0))[3], 0.0);
}

/// Vertical bars `period` px apart (half of it lit) across the lens, white on nothing.
fn fine_bars(p: &mut Painter<'_>, radius: f32, period: f32) {
    let n = (2.0 * radius / period).ceil() as i32;
    for i in 0..n {
        let x = -radius + i as f32 * period;
        p.fill(
            &Shape::rect(Rect::from_xywh(x, -radius, 0.5 * period, 2.0 * radius)),
            Color::WHITE,
        );
    }
}

/// Lowest and highest green along the lens's centre row, over `half` px either side.
fn row_range(img: &RgbaImage, half: i32) -> (f32, f32) {
    (-half..=half).fold((f32::MAX, f32::MIN), |(lo, hi), x| {
        let g = at(img, vec2(x as f32 + 0.5, 0.5))[1];
        (lo.min(g), hi.max(g))
    })
}

#[test]
fn the_detail_plane_keeps_fine_print_sharp_under_the_lens() {
    // optics.md §4: a ×2.5 lens over bars 1.6 px apart. Drawn into the scene at one texel a
    // pixel, the bars are a grey the lens can only enlarge; drawn on the detail plane at four
    // texels a pixel, the lens shows them as bars 4 px apart.
    let (ctx, mut kit) = setup();
    let radius = 100.0_f32;
    let eta = Dispersion::SAPPHIRE.primaries()[1];
    let profile = Profile::magnifier(radius, 2.5, eta).expect("×2.5 is reachable");
    let lens = |p: &mut Painter<'_>, refraction: Refraction| {
        let mut glass = dark_sapphire().with_profile(profile);
        glass.refraction = refraction;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(&Shape::circle(Vec2::ZERO, radius), glass);
        });
    };
    let blurred = render(&mut kit, &ctx, "bars_backdrop", |p| {
        fine_bars(p, radius, 1.6);
        lens(p, Refraction::OwnLayers);
    });
    let sharp = render(&mut kit, &ctx, "bars_detail", |p| {
        p.detail_plane(plane_round(radius), 4.0, |p| fine_bars(p, radius, 1.6));
        lens(p, Refraction::Detail);
    });
    let (lo_b, hi_b) = row_range(&blurred, 12);
    let (lo_s, hi_s) = row_range(&sharp, 12);
    assert!(hi_s - lo_s > 0.5, "detail plane: bars {lo_s}..{hi_s}");
    assert!(
        hi_s - lo_s > 2.0 * (hi_b - lo_b),
        "detail {lo_s}..{hi_s} vs backdrop {lo_b}..{hi_b}"
    );
}

#[test]
fn glass_that_does_not_ask_ignores_the_detail_plane() {
    // A frame with a detail plane renders every other piece exactly as a frame without one: the
    // plane is not drawn into the scene, and glass that refracts its own layers never reads it.
    let (ctx, mut kit) = setup();
    let radius = 80.0_f32;
    let eta = Dispersion::SAPPHIRE.primaries()[1];
    let profile = Profile::magnifier(radius, 2.0, eta).expect("×2 is reachable");
    let scene = |p: &mut Painter<'_>| {
        ramp_band(p, vec2(-radius, 0.0), vec2(radius, 0.0));
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::circle(Vec2::ZERO, radius),
                OpticalGlass::new(&Dispersion::SAPPHIRE).with_profile(profile),
            );
        });
    };
    let without = render(&mut kit, &ctx, "no_plane", |p| scene(p));
    let with = render(&mut kit, &ctx, "with_plane", |p| {
        p.detail_plane(plane_round(radius), 3.0, |p| {
            p.fill(&Shape::rect(plane_round(radius)), Color::WHITE);
        });
        scene(p);
    });
    for y in 0..H {
        for x in 0..W {
            assert_eq!(without.pixel(x, y), with.pixel(x, y), "pixel ({x}, {y})");
        }
    }
}

#[test]
fn a_second_detail_plane_draws_into_the_scene() {
    // One plane a frame: a second call draws as if there were none, and says so.
    let (_ctx, mut kit) = setup();
    let layout = Layout::centered(vec2(W as f32 * 0.5, H as f32 * 0.5), 1.0, (W, H));
    {
        let mut p = kit.begin_frame(&layout);
        p.detail_plane(plane_round(50.0), 2.0, |p| {
            p.fill(&Shape::circle(Vec2::ZERO, 10.0), Color::WHITE)
        });
        p.detail_plane(plane_round(50.0), 2.0, |p| {
            p.fill(&Shape::circle(Vec2::ZERO, 10.0), Color::WHITE)
        });
    }
    assert_eq!(kit.scene().dropped(), 1);
    // The first plane's draws leave the frame's bounds alone; the second's are in the scene.
    let b = kit.scene().bounds();
    assert!(b.width() < 30.0 && b.height() < 30.0, "bounds {b:?}");
}
