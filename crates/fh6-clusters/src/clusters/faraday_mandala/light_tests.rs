//! The light on the liquid metal, worked out on the CPU as the kit's shader does it
//! (`docs/specs/optics.md` section 7: the waves' slope, the mirrored lamps, the metal's reflectance),
//! so the net and its light are held by tests that need no GPU.
use super::tests::{bare, brands, revs, Drive};
use super::*;
use fh6_kit::color::srgb_to_linear;
use fh6_kit::images::decode_png;
use fh6_kit::math::{vec3, Vec3};
use std::sync::OnceLock;

/// The metal shows from the gear's collar to the bezel; the net is counted a little inside both (the count
/// of `SKILLS.md`).
const SEEN: (f32, f32) = hardware::DISH;
const COUNTED: (f32, f32) = (125.0, 196.0);

/// One of the dash's square pictures as it ships: its side in pixels, and its pixels.
fn square(name: &str) -> (usize, Vec<[u8; 4]>) {
    let file = format!(
        "{}/../../assets/clusters/faraday_mandala/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(file).expect("the picture ships with the dash");
    let (w, h, rgba) = decode_png(&bytes).expect("the picture is a PNG");
    assert_eq!(w, h, "{name} is square");
    let pixels = rgba.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]);
    (w as usize, pixels.collect())
}

/// The value at (`u`, `v`) (0 to 1) of a square picture of `side` pixels a side, between the four nearest.
fn sample(side: usize, values: &[f32], u: f32, v: f32) -> f32 {
    let at = |t: f32| (t * side as f32 - 0.5).clamp(0.0, (side - 1) as f32);
    let (x, y) = (at(u), at(v));
    let (left, top) = (x as usize, y as usize);
    let pixel = |x: usize, y: usize| values[y.min(side - 1) * side + x.min(side - 1)];
    let row = |y: usize| pixel(left, y) + (pixel(left + 1, y) - pixel(left, y)) * x.fract();
    row(top) + (row(top + 1) - row(top)) * y.fract()
}

/// The lamp's picture as it ships: its side in pixels, and its light, white being
/// [`metal::LAMP_RANGE`] times the light in its middle.
fn lamp_picture() -> &'static (usize, Vec<f32>) {
    static PICTURE: OnceLock<(usize, Vec<f32>)> = OnceLock::new();
    PICTURE.get_or_init(|| {
        let (side, pixels) = square("lamp_head_env.png");
        let light = pixels.iter().map(|p| srgb_to_linear(f32::from(p[0]) / 255.0));
        (side, light.collect())
    })
}

/// The share of its light that the liquid keeps at `p` (local px) under the shade's picture, which turns with
/// the virtual light at `angle`.
fn kept(p: Vec2, angle: f32) -> f32 {
    static PICTURE: OnceLock<(usize, Vec<f32>)> = OnceLock::new();
    let (side, light) = PICTURE.get_or_init(|| {
        let (side, pixels) = square("shade.png");
        let light = pixels.iter().map(|p| 1.0 - f32::from(p[3]) / 255.0);
        (side, light.collect())
    });
    let (s, c) = (angle + deg(135.0)).sin_cos();
    let (x, y) = (c * p.x + s * p.y, c * p.y - s * p.x);
    let at = |v: f32| 0.5 + 0.5 * v / hardware::SHADE_HALF;
    sample(*side, light, at(x), at(y))
}

/// The lamp's light towards `dir`, read from its picture as the shader reads it: the octahedral
/// layout, between the four nearest pixels.
fn lamp(dir: Vec3) -> f32 {
    let (side, light) = lamp_picture();
    let sum = dir.x.abs() + dir.y.abs() + dir.z.abs();
    let (u, v) = (dir.x / sum, dir.y / sum);
    let (u, v) = if dir.z < 0.0 {
        ((1.0 - v.abs()).copysign(u), (1.0 - u.abs()).copysign(v))
    } else {
        (u, v)
    };
    sample(*side, light, 0.5 * u + 0.5, 0.5 * v + 0.5)
}

/// The light of the metal at `p` (local px), with the shade and the gear change's front over it.
fn colour_at(c: &FaradayMandala, p: Vec2) -> [f32; 3] {
    let (g, m) = (&COCKPIT, &c.metal);
    let slope = m.standing.sample(p).gradient;
    let nz = 1.0 / (slope.dot(slope) + 1.0).sqrt();
    let seen = vec3(-2.0 * nz * nz * slope.x, -2.0 * nz * nz * slope.y, 2.0 * nz * nz - 1.0);
    let map = lamp(vec3(
        m.env_rotation[0].dot(seen),
        m.env_rotation[1].dot(seen),
        m.env_rotation[2].dot(seen),
    ));
    let (ring, metal) = (m.ring.radiance_toward(seen, 0.0), Conductor::mercury().reflectance(nz));
    let rgb: [f32; 3] = core::array::from_fn(|i| metal[i] * m.env_gain[i] * (map + ring[i]));
    let kept = kept(p - g.dish, c.light.angle());
    let front = c
        .change
        .front(g.metal_r)
        .map_or(0.0, |r| 1.0 - (((p - g.dish).length() - r) / FRONT_W).clamp(0.0, 1.0));
    rgb.map(|v| v * kept * (1.0 - front))
}

/// The luminance of the metal at `p` (local px).
fn light_at(c: &FaradayMandala, p: Vec2) -> f32 {
    let [r, g, b] = colour_at(c, p);
    Color::linear(r, g, b, 1.0).luminance()
}

/// `light` between the radii `ring`, on a grid of points `step` px apart: a square of `side` points
/// a side, `None` outside the ring.
fn over(ring: (f32, f32), step: f32, light: impl Fn(Vec2) -> f32) -> (usize, Vec<Option<f32>>) {
    let side = (2.0 * ring.1 / step).ceil() as usize + 1;
    let at = |i: usize| i as f32 * step - ring.1;
    let points = (0..side * side).map(|i| {
        let p = vec2(at(i % side), at(i / side));
        let r = p.length();
        (r >= ring.0 && r <= ring.1).then(|| light(p))
    });
    (side, points.collect())
}

/// The metal's luminance between the radii `ring`, on the grid of [`over`].
fn picture(c: &FaradayMandala, ring: (f32, f32), step: f32) -> (usize, Vec<Option<f32>>) {
    over(ring, step, |p| if c.metal_dark { 0.0 } else { light_at(c, p) })
}

/// The grid's own noise between two pictures of the same light.
const GRID_NOISE: f32 = 1.015;

/// The metal's mean light, as an eye that does not follow single lines takes it. A point every 3 px
/// measures it to within 1%; every 7 px, against waves of 22 px, was up to 13% off.
fn mean_light(c: &FaradayMandala) -> f32 {
    let (_, points) = picture(c, SEEN, 3.0);
    let seen: Vec<f32> = points.into_iter().flatten().collect();
    seen.iter().sum::<f32>() / seen.len() as f32
}

/// The dash after a second at `sig`, every part at rest.
fn settled(d: &Drive, sig: &Signals) -> FaradayMandala {
    let mut c = bare();
    for _ in 0..60 {
        d.step(&mut c, sig, 1.0 / 60.0);
    }
    c
}

/// Runs `frames` from rest at the first and checks that no frame's mean light stands above both the
/// settled picture before them and the one after.
fn assert_no_flare(name: &str, frames: impl IntoIterator<Item = Signals>) {
    let d = Drive::new();
    let frames: Vec<Signals> = frames.into_iter().collect();
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
        panic!("{name}: no frames");
    };
    let mut c = settled(&d, first);
    let before = mean_light(&c);
    let after = mean_light(&settled(&d, last));
    let most = before.max(after) * GRID_NOISE + 1e-4;
    for (i, sig) in frames.iter().enumerate() {
        d.step(&mut c, sig, 1.0 / 60.0);
        let now = mean_light(&c);
        assert!(
            now <= most,
            "{name}, frame {i}: the metal flares to {now:.4}, from {before:.4} to {after:.4}"
        );
    }
}

/// `held` with its throttle going from `from` to `to` in `over` frames, then staying there.
fn pedal(held: Signals, from: f32, to: f32, over: usize) -> impl Iterator<Item = Signals> {
    (0..=over + 24).map(move |i| Signals {
        throttle: from + (to - from) * (i as f32 / over as f32).min(1.0),
        ..held
    })
}

#[test]
fn the_metal_never_flares_with_the_pedal() {
    // Level metal is the brightest, so waves that lay down under steady lamps would light the whole
    // dish up (gate R0 of board r13, C1). In every pattern, quick and slow, all the way and part of it.
    for rpm in [3000.0, 5200.0, 7600.0] {
        for (from, to, over) in [
            (1.0, 0.0, 1),
            (1.0, 0.0, 9),
            (0.0, 1.0, 1),
            (0.0, 1.0, 9),
            (1.0, 0.3, 6),
        ] {
            assert_no_flare(
                &format!("{rpm} rpm, throttle {from} to {to} in {over} frames"),
                pedal(revs(rpm), from, to, over),
            );
        }
    }
}

#[test]
fn the_metal_never_flares_through_a_gear_change() {
    for (at, down) in [(8460.0, 6420.0), (6600.0, 5000.0), (4300.0, 3250.0)] {
        let fourth = |rpm| Signals {
            gear: Gear::Forward(4),
            ..revs(rpm)
        };
        let fall = [revs(at), fourth(at), fourth(0.5 * (at + down)), fourth(down)];
        let rest = core::iter::repeat_n(fourth(down), 40);
        assert_no_flare(&format!("upshift from {at} to {down}"), fall.into_iter().chain(rest));
    }
}

#[test]
fn the_metal_never_flares_as_the_limiter_cuts() {
    let cut = core::iter::once(revs(8500.0)).chain(core::iter::repeat_n(revs(8650.0), 30));
    assert_no_flare("the limiter's cut", cut);
}

#[test]
fn the_metal_keeps_its_light_at_the_shift_whatever_the_brand() {
    // RL11, gate of 2026-12-22: the metal mirrors the band's colour, and the orange has less than half
    // the light of the pale blue. With too small a share the dish fell back by an eighth on the frame
    // the shift came on, and the limiter was the brighter picture.
    let mut d = Drive::new();
    let shift = mean_light(&settled(&d, &revs(8460.0)));
    let build = mean_light(&settled(&d, &revs(8430.0)));
    let cruise = mean_light(&settled(&d, &revs(5200.0)));
    println!("means: cruise {cruise:.4}, build-up {build:.4}, shift {shift:.4}");
    assert!(
        shift > 1.05 * build,
        "the family's own blue: {build:.4}, then {shift:.4}"
    );
    for (name, palette) in brands() {
        d.palette = palette;
        let build = mean_light(&settled(&d, &revs(8430.0)));
        assert!(
            shift * GRID_NOISE >= build,
            "{name}: the metal falls from {build:.4} to {shift:.4}"
        );
    }
}

#[test]
fn the_shift_orange_never_clips_on_the_metal() {
    // A clipped red would flatten the crests and turn the orange towards yellow (rule G).
    let c = settled(&Drive::new(), &revs(8460.0));
    let (_, red) = over(SEEN, 1.0, |p| colour_at(&c, p)[0]);
    let most = red.into_iter().flatten().fold(0.0, f32::max);
    let limit = srgb_to_linear(250.0 / 255.0);
    println!("most red {most:.3}, mean at the shift {:.4}", mean_light(&c));
    assert!(most < limit, "the brightest crest has {most:.3} red, over {limit:.3}");
}

/// The share of the lit metal that hangs together in one piece, by the count of `SKILLS.md`: lit is
/// over a fifth of the light of its brightest hundredth, and eight neighbours touch.
fn largest_piece(side: usize, points: &[Option<f32>]) -> f32 {
    let mut seen: Vec<f32> = points.iter().flatten().copied().collect();
    seen.sort_by(f32::total_cmp);
    let floor = 0.2 * seen[seen.len() * 99 / 100];
    let mut left: Vec<bool> = points.iter().map(|v| v.is_some_and(|v| v > floor)).collect();
    let lit = left.iter().filter(|&&on| on).count();
    let (mut most, mut stack) = (0, Vec::new());
    for start in 0..left.len() {
        if !core::mem::take(&mut left[start]) {
            continue;
        }
        stack.push(start);
        let mut size = 0;
        while let Some(i) = stack.pop() {
            size += 1;
            let (x, y) = (i % side, i / side);
            for ny in y.saturating_sub(1)..=(y + 1).min(side - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(side - 1) {
                    if core::mem::take(&mut left[ny * side + nx]) {
                        stack.push(ny * side + nx);
                    }
                }
            }
        }
        most = most.max(size);
    }
    most as f32 / lit.max(1) as f32
}

#[test]
fn the_waves_join_into_one_net_with_black_slopes() {
    let d = Drive::new();
    for throttle in [0.10, 0.42, 1.0] {
        let c = settled(
            &d,
            &Signals {
                throttle,
                ..revs(5200.0)
            },
        );
        let (side, points) = picture(&c, COUNTED, 1.0);
        let share = largest_piece(side, &points);
        assert!(
            share > 0.5,
            "at throttle {throttle} the largest piece holds {share:.2} of the net"
        );
        let mut dark: Vec<f32> = points.into_iter().flatten().collect();
        dark.sort_by(f32::total_cmp);
        let slope = dark[dark.len() / 20];
        assert!(
            slope <= 0.005,
            "at throttle {throttle} the darkest twentieth shows {slope:.4}"
        );
    }
}

#[test]
fn two_squares_fit_between_the_collar_and_the_bezel_at_3000_rpm() {
    let c = settled(&Drive::new(), &revs(3000.0));
    let squares = (hardware::DISH.1 - hardware::DISH.0) * c.k / TAU;
    assert!(squares >= 2.0, "{squares:.2} squares");
}

/// RL11, a full-tube proxy. R carries the whole arc. G is the hot part of that same arc,
/// so it gets only the difference between hot and body. Compare equal areas through the real
/// palette and shift latch. The visible sweep, reflection and print still need the frame check.
fn check_lamp_sum(red: f64, green: f64) {
    let family = (FAMILY.to_owned(), Palette::family(&Tokens::default(), FAMILY));
    let sum = |light: TubeLight| {
        (red - green) * f64::from(light.body.luminance()) + green * f64::from(light.hot().luminance())
    };
    let (mut drive, start) = (Drive::new(), bare());
    let mut least = f64::INFINITY;
    for (name, palette) in std::iter::once(family).chain(brands()) {
        let mut c = start.clone();
        drive.palette = palette;
        drive.step(&mut c, &revs(3000.0), 1.0 / 60.0);
        assert!(c.lights.level() == 0.0 && !c.at_shift(), "{name} rest");
        let rest = sum(c.arc_light());
        drive.step(&mut c, &revs(8438.0), 1.0 / 60.0);
        assert!(c.lights.level() > 0.0 && !c.at_shift(), "{name} build-up");
        let build = sum(c.arc_light());
        drive.step(&mut c, &revs(8439.0), 1.0 / 60.0);
        assert!(c.at_shift() && !c.limiter_look(), "{name} shift");
        let shift = sum(c.arc_light());
        assert!(
            rest > 0.0 && build >= rest && shift >= build,
            "{name} rev tube, rest {rest}, build-up {build}, shift {shift}"
        );
        least = least.min(shift / build);
    }
    println!("rev tube R {red:.5}, G {green:.5}, least shift / build {least:.5}");
}

#[test]
fn the_r14_tube_keeps_its_light_at_shift() {
    // Integrated linear weights measured below on the 26 December r14B recovery.
    check_lamp_sum(8840.88247, 4445.65537);
}

#[test]
#[ignore = "Asset check needs the original r14B lamps.png in FH6_FARADAY_LAMPS"]
fn the_recovered_tube_has_the_measured_weights() {
    let file = std::env::var_os("FH6_FARADAY_LAMPS").expect("set FH6_FARADAY_LAMPS to lamps.png");
    let bytes = std::fs::read(file).expect("read the reviewed lamp image");
    let (w, h, pixels) = decode_png(&bytes).expect("lamps.png");
    let frame = hardware::FRAME;
    assert_eq!((w, h), (frame.width() as u32, frame.height() as u32));
    let linear = |v: u8| f64::from(srgb_to_linear(f32::from(v) / 255.0));
    let (mut red, mut green) = (0.0, 0.0);
    for (i, pixel) in pixels.chunks_exact(4).enumerate() {
        let x = i % w as usize;
        let y = i / w as usize;
        let point = frame.min + vec2(x as f32 + 0.5, y as f32 + 0.5);
        if (point.length() - ARC.axis).abs() <= ARC.glass {
            assert_eq!(pixel[3], 255, "transparent light at {x},{y}");
            assert!(pixel[1] <= pixel[0], "top stronger than the whole tube at {x},{y}");
            red += linear(pixel[0]);
            green += linear(pixel[1]);
        }
    }
    // The small allowance covers powf rounding between platforms. A different source
    // needs its own review before changing these weights.
    assert!((red - 8840.88247).abs() < 0.01, "red total {red}");
    assert!((green - 4445.65537).abs() < 0.01, "green total {green}");
    check_lamp_sum(red, green);
}
