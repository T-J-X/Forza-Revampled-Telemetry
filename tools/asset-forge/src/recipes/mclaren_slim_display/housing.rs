//! The Track face and the top edge of the same moulding. Section stations follow
//! the measured outer and inner curves independently. A rounded corner can change
//! its radius without moving the straight run on the other side of the wall.
use super::{mat, metal, stage, Level, Mat, Mesh, Part, Path, Piece};

type Point = [f32; 2];
type Corner = [f32; 3];

fn mix(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Start on the centreline at the very top. The quadratic is tangent to
/// both edges and cannot eat more than half of a short run.
fn boundary(v: &[Corner], n: usize) -> Vec<Point> {
    let mut curve = Vec::new();
    let point = |i: usize| [v[i % v.len()][0], v[i % v.len()][1]];
    for i in 0..v.len() {
        let p = point(i);
        let prev = point(i + v.len() - 1);
        let next = point(i + 1);
        let a = distance(prev, p);
        let b = distance(next, p);
        let dot = ((prev[0] - p[0]) * (next[0] - p[0]) + (prev[1] - p[1]) * (next[1] - p[1])) / (a * b);
        let reach = (v[i][2] * ((1. + dot).max(0.) / (1. - dot).max(0.00001)).sqrt()).min(0.49 * a.min(b));
        let u = mix(p, prev, reach / a);
        let w = mix(p, next, reach / b);
        let steps = (reach * 6.).ceil().clamp(2., 480.) as usize;
        for j in 0..=steps {
            let k = j as f32 / steps as f32;
            curve.push(mix(mix(u, p, k), mix(p, w, k), k));
        }
    }
    let first = curve
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let f = |p: &Point| p[1] + p[0].abs();
            f(a).total_cmp(&f(b))
        })
        .map_or(0, |(i, _)| i);
    curve.rotate_left(first);
    curve.push(curve[0]);
    let mut running = 0.;
    let mut lengths = vec![0.];
    for edge in curve.windows(2) {
        running += distance(edge[0], edge[1]);
        lengths.push(running);
    }
    let mut left = 0;
    (0..n)
        .map(|i| {
            let s = i as f32 * running / n as f32;
            while left + 2 < lengths.len() && lengths[left + 1] <= s {
                left += 1;
            }
            let t = (s - lengths[left]) / (lengths[left + 1] - lengths[left]).max(1e-6);
            mix(curve[left], curve[left + 1], t)
        })
        .collect()
}

fn outline(folded: bool, aperture: bool) -> Vec<Corner> {
    let mut v = match (folded, aperture) {
        (false, false) => vec![
            [-655., 199., 22.],
            [-716., 92., 90.],
            [-728., -6., 110.],
            [-692., -96., 130.],
        ],
        (false, true) => vec![
            [-606., 187., 12.],
            [-660., 86., 80.],
            [-672., -24., 70.],
            [-650., -112., 54.],
        ],
        (true, false) => vec![[-640., 199., 60.], [-716., 170., 40.], [-702., 128., 60.]],
        (true, true) => vec![[-640., 124., 5.]],
    };
    let side = v.len();
    for i in -30..=30 {
        let x = i as f32 * if folded && aperture { 560. / 30. } else { 20. };
        let y = if aperture {
            if folded {
                78. + 11. * (x / 560.).powi(4)
            } else {
                -167. + 34. * (x.abs() / 600.).powf(3.4)
            }
        } else {
            (if folded { 56. } else { -199. }) + 38. * (x.abs() / 610.).powf(3.2)
        };
        v.push([x, y, 60.]);
    }
    for i in (0..side).rev() {
        let [x, y, r] = v[i];
        v.push([-x, y, r]);
    }
    if folded && aperture {
        v.extend([[560., 170., 120.], [0., 171., 900.], [-560., 170., 120.]]);
    }
    v
}

/// Photo 09 and the cockpit fit. All drawing positions here are relative
/// to the tach centre (40 px above the driver's mounting point). The clear
/// opening is ±710, -315 to +222 in mounting coordinates. Keep the upper
/// satin lip just inside the 560 px envelope at the centre. Its shoulders
/// broaden where the roof curves down to meet the sloping sides.
fn cabin_outline(window: bool) -> Vec<Corner> {
    let (sill, width, height) = if window {
        (262., 710., -275.)
    } else {
        (278., 719., -279.)
    };
    let mut v = if window {
        vec![
            [-656., sill, 22.],
            [-width, 22., 98.],
            [-width, -134., 93.],
            [-679., -185., 108.],
            [-596., -239., 104.],
        ]
    } else {
        vec![
            [-676., sill, 28.],
            [-width, 28., 112.],
            [-width, -142., 88.],
            [-692., -200., 104.],
            [-606., -258., 105.],
        ]
    };
    let side = v.len();
    for j in -24..=24 {
        let x = j as f32 / 24.;
        let y = height + if window { 21. } else { 10. } * x.powi(2);
        v.push([x * 504., y, 180.]);
    }
    for i in (0..side).rev() {
        let [x, y, r] = v[i];
        v.push([-x, y, r]);
    }
    v
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Panel {
    Cockpit,
    Compact,
    Track,
    Strip,
}

impl Panel {
    fn has_dial(self) -> bool {
        matches!(self, Self::Cockpit | Self::Compact)
    }

    /// The high strip picks up the two turned lips and the ridge on
    /// the nose. A wider source follows the fold on the two low faces.
    /// Scale the whole room with the opening and keep the target fixed
    /// even when the upholstery comes off.
    fn light(self, scene: &mut super::Scene) {
        let span = scene.frame.w;
        let rig = &mut scene.rig;
        rig.hdri = if self.has_dial() { 0.028 } else { 0.082 };
        for light in &mut rig.lights {
            // Azimuth, elevation, throw, width, height and power.
            let (az, el, dist, w, h, power) = match light.name {
                "key" if self.has_dial() => (-135., 36., 1.86, 0.97, 0.48, 5.7),
                "key" if self == Self::Strip => (-146., 24., 1.9, 2.3, 0.75, 3.76),
                "key" => (-151., 20., 1.88, 1.33, 0.44, 4.25),
                "sky" if self.has_dial() => (-115., 77., 2.1, 3.95, 4.2, 0.065),
                "sky" => (-102., 79., 2.22, 4.65, 4.34, 0.321),
                "sky2" if self.has_dial() => (-49., 43., 2.1, 0.72, 0.53, 2.45),
                "sky2" => (-139., 56., 2.1, 2.25, 1.96, 0.071),
                "rim" if self.has_dial() => (39., 22., 1.83, 1.54, 0.28, 2.56),
                "rim" if self == Self::Strip => (31., 19., 2.13, 2.3, 0.39, 3.31),
                "rim" => (35., 18., 2.18, 1.3, 0.28, 2.79),
                "kick" if self.has_dial() => (-29., 18., 1.92, 1.3, 0.15, 1.02),
                "kick" if self == Self::Strip => (-23., 19., 2.1, 1.7, 0.23, 0.88),
                "kick" => (-28., 26., 2.1, 1.61, 0.31, 1.25),
                "cyc_n" if self.has_dial() => (-33., 61., 2.35, 1.18, 0.21, 0.36),
                "cyc_n" => (-85., 27., 2.9, 1.44, 1.1, 0.11),
                "cyc_e" => (0., 21., 3.4, 1.35, 1.12, 0.13),
                "cyc_s" => (96., 19., 3.1, 1.42, 1.2, 0.14),
                "cyc_w" => (173., 18., 2.92, 1.5, 1.28, 0.37),
                _ => continue,
            };
            light.az = az;
            light.el = el;
            light.dist = span * dist;
            light.size = [span * w, span * h];
            light.power = power;
        }
        // Beyond this sweep the outer lip falls into shadow.
        let key = rig.lights[0].az;
        scene.swing = vec![key - 12., key + 12.];
    }

    fn floor(self) -> f32 {
        match self {
            Self::Cockpit | Self::Compact => -14.,
            Self::Track | Self::Strip => 0.,
        }
    }

    fn edge(self, aperture: bool) -> Vec<Corner> {
        match self {
            Self::Cockpit => cabin_outline(aperture),
            Self::Compact => {
                // Keep the right-hand logo, hairlines and axle tab clear.
                // Top, sides and sill each turn in to the shorter box.
                let (x, h, r) = if aperture { (594., 264., 22.) } else { (599., 269., 26.) };
                vec![
                    [0., -h, 300.],
                    [x, -h + 1., r],
                    [x, 120., r],
                    [x - 14., h, r],
                    [0., h, 300.],
                    [-x + 14., h, r],
                    [-x, 120., r],
                    [-x, -h + 1., r],
                ]
            }
            Self::Track => outline(false, aperture),
            Self::Strip => outline(true, aperture),
        }
    }
}

/// The narrowest cheeks reserve at least 63 percent of the moulding for trim.
fn seat_width(folded: bool, span: f32) -> f32 {
    (if folded { 4.1 } else { 4.8_f32 }).min(span * 0.37)
}

/// Follow each local edge of the opening.
/// A 1.6 px allowance scaled to the cockpit roof showed 0.62 px beyond
/// the bare rim. Limit each overlap by the local land. At the oblique
/// shoulders, measure the width perpendicular to the lip.
fn seated_sheets(panel: Panel) -> [super::Outline; 2] {
    let folded = panel == Panel::Strip;
    let out = boundary(&panel.edge(false), N);
    let window = boundary(&panel.edge(true), N);
    let step = if folded { 2 } else { 4 };
    let mut backing = Vec::with_capacity(N / step);
    let mut glass = Vec::with_capacity(N / step);
    for j in (0..N).step_by(step) {
        let start = inside(&window, j, folded);
        let [ax, ay] = inside(&window, (j + N - 1) % N, folded);
        let [bx, by] = inside(&window, (j + 1) % N, folded);
        let span = distance(start, out[j]).max(1.);
        let land = mix(start, out[j], seat_width(folded, span) / span);
        let (dx, dy) = (bx - ax, by - ay);
        let cross = (land[0] - start[0]) * dy - (land[1] - start[1]) * dx;
        let width = cross.abs() / dx.hypot(dy).max(1e-6);
        backing.push(mix(start, land, (1.6 / width.max(1e-6)).min(0.69)));
        glass.push(mix(start, land, (0.9 / width.max(1e-6)).min(0.56)));
    }
    [super::Outline { points: backing }, super::Outline { points: glass }]
}

/// The dark back sheet sits below a separate cover. The opaque lip
/// casts a shadow through the glass. Leave a small air gap.
fn display_stack(scene: &mut super::Scene, panel: Panel) {
    let [backing, window] = seated_sheets(panel);
    scene.add(Part::extrude(
        "lcd_black_matrix",
        backing,
        panel.floor() - 1.6,
        1.6,
        0.32,
        mat::matte([0.010, 0.009, 0.012])
            .named("black_polariser")
            .set("spec", 0.035)
            .rough(0.64),
    ));
    let ar = mat::glass([0.986, 0.991, 1.0])
        .named("ar_cover_glass")
        .rough(0.067)
        .set("ior", 1.52)
        .set("film_nm", 107.)
        .set("film_ior", 1.38);
    scene.add(Part::extrude("cover_glass", window, 0.7, 3.5, 0.45, ar));
    if panel.has_dial() {
        super::instruments::fit(scene, panel.floor(), panel == Panel::Compact);
    }
}

fn finishes(panel: Panel, tex: Option<&Path>) -> Vec<Mat> {
    let mut materials = Vec::with_capacity(7);
    if let Some(tex) = tex {
        let (twill, nap, grain) = if panel.has_dial() {
            (mat::carbon(4.75).rough(0.355), [2.14, 2.17, 2.26], 3.25)
        } else {
            let cloth = mat::carbon(4.75).color([0.034, 0.035, 0.039]).rough(0.375);
            let (cloth, grain) = if panel == Panel::Strip {
                (cloth.set("aniso", 0.68), 2.2)
            } else {
                (cloth, 3.)
            };
            (cloth, [1.62, 1.65, 1.73], grain)
        };
        materials.extend([
            twill.named("clear_twilled_brow").set("floats", 1.),
            mat::leather([0.025, 0.024, 0.024], grain)
                .named("black_suede_return")
                .set("texture", tex.to_string_lossy().into_owned())
                .set("tile_px", 1460.)
                .set("tint", serde_json::json!(nap))
                .rough(0.92)
                .set("sheen", 1.),
        ]);
    }
    materials.extend([
        mat::polished(metal::CHROME).named("edge_glint").rough(0.149),
        mat::brushed(metal::GUNMETAL)
            .named("lip_land")
            .rough(if panel.has_dial() { 0.229 } else { 0.35 }),
        mat::machined_alu()
            .color(metal::BLACK_CHROME)
            .named("throat_satin")
            .rough(0.43),
        mat::matte([0.012, 0.013, 0.016]).named("inside_wall"),
        mat::piano_black().named("ledge").rough(0.26),
    ]);
    materials
}

const N: usize = 4096;

/// Arc length on the outer rail and the opening progresses at different rates
/// round the cowl. At x=600 the window is already on its sloping shoulder at
/// x=578, not on the horizontal glass at x=530. Ease the four spans towards
/// the tips, leaving the centres and tips in place. The derivative is at
/// least 0.54, so the reparameterisation never reverses a span.
fn inside(window: &[Point], j: usize, folded: bool) -> Point {
    if !folded {
        return window[j];
    }
    let f = j as f32 / N as f32;
    let s = (f + 0.036 * (2. * std::f32::consts::TAU * f).sin()) * N as f32;
    let i = s.floor() as usize;
    mix(window[i % N], window[(i + 1) % N], s.fract())
}

/// Sweep a moulded return from the outer silhouette to the wall of the OLED.
/// The first rows turn the outer edge over. At the screen a 3.4 px satin land
/// breaks the twill, followed by polished aluminium and the dark recess.
fn shell(panel: Panel, with_outer: bool) -> Mesh {
    let folded = panel == Panel::Strip;
    let out = boundary(&panel.edge(false), N);
    let window = boundary(&panel.edge(true), N);
    let mut mesh = Mesh {
        verts: Vec::new(),
        faces: Vec::new(),
        mats: Vec::new(),
        smooth: true,
    };
    for (j, &p) in out.iter().enumerate() {
        let e = inside(&window, j, folded);
        let dx = p[0].abs();
        let side = ((dx - 490.) / 240.).clamp(0., 1.);
        let top = if folded { p[1] < 145. } else { p[1] < -12. };
        let dip = side.powi(2) * if folded { 11. } else { 16. };
        let length = distance(p, e).max(1.);
        let trim = seat_width(folded, length);
        let flat = (length - trim) / length;
        // The material seam can be sharp. The surface and its tangents
        // continue through it, otherwise a key light cuts a stripe in the cheek.
        let upper = ((if folded { 172. } else { 45. } - p[1]) / if folded { 58. } else { 114. }).clamp(0., 1.);
        let upper = upper * upper * (3. - 2. * upper);
        let crown = if folded { 6.6 } else { 4.5 + 3.1 * upper };
        // The open Track shell rolls away under the two cheeks. Keep
        // the upholstery tangent to the carbon at their shared line.
        // Ease out along the sill before reaching the hinge barrels.
        let (cheek, lower) = if panel == Panel::Track {
            let ramp = |v: f32| {
                let x = v.clamp(0., 1.);
                x * x * (3. - 2. * x)
            };
            let upper_roll = 9.5 * ramp((dx - 605.) / 112.) * ramp((p[1] + 140.) / 135.) * ramp((185. - p[1]) / 130.);
            // Carry the roll down the suede as it turns under the display.
            // The lower return fades out before the first hinge at either end.
            let lower_roll = 13.0 * ramp((p[1] - 32.) / 81.) * ramp((dx - 587.) / 72.);
            (upper_roll, lower_roll)
        } else {
            (0., 0.)
        };
        let z = 29. - dip;
        let mut row = Vec::<(f32, f32, u8)>::new();
        // Photo 05 and board 4.2. The folded shell wraps the weave over
        // the lower rail. Only the underside meets the upholstery. The
        // open Track face and the cockpit retain their full suede sill.
        let face = match panel {
            Panel::Cockpit | Panel::Compact => 1,
            Panel::Track if !top => 1,
            _ => 0,
        };
        let under_rail = folded && p[1] > 182.;
        row.push((0., panel.floor() - 2., 5));
        row.push((0., z - 6., if under_rail { 1 } else { face }));
        for i in 0..=16 {
            let u = i as f32 / 16.;
            let rise = (core::f32::consts::PI * (u * 0.84 + 0.045)).sin();
            let blend = u + (u.powf(0.82) - u) * upper;
            // A convex arc gives a single moving reflection in the
            // twill. Its ends meet the same outer wall and inner seat.
            // Bias the crest to the outside, retaining both attachment points.
            let roll = (cheek + lower * (1. + 0.43 * (1. - 2. * u))) * 4. * u * (1. - u);
            let h = z - 4. + crown * rise - 1.6 * blend + roll;
            let material = if under_rail && i < 2 { 1 } else { face };
            row.push(((0.005 + 0.995 * blend) * flat, h, material));
        }
        // Distance from the opening, height, material of the outgoing band.
        let base = row.last().map_or(z, |x| x.1);
        if let Some(r) = row.last_mut() {
            r.2 = 3;
        }
        // The switch reveals the outside of the very same seat. Start
        // at the backing and rise vertically to the land. The last
        // fourteen stations have identical positions with either trim.
        if !with_outer {
            let land = row[row.len() - 1];
            row.clear();
            row.push((land.0, panel.floor() - 2., 5));
            row.push(land);
        }
        for (frac, h, m) in [
            (0.93, -0.08, 3),
            (0.84, -0.22, 4),
            (0.73, -0.58, 4),
            (0.63, -0.65, 3),
            (0.52, -0.35, 2),
            (0.44, -0.19, 2),
            (0.34, -0.24, 2),
            (0.25, -0.41, 3),
            (0.15, -0.78, 4),
            (0.10, -1.35, 4),
            (0.05, -3.0, if folded && !top { 6 } else { 4 }),
            (0.0, (-9.2_f32).max(5.1 - base), 5),
            // At the extremities the cheek is lower. Hold a positive
            // seat above the lid even there, then return to the backing.
            (0.0, panel.floor() - base - 1.8, 5),
        ] {
            row.push((1. - trim * frac / length, base + h, m));
        }
        let m = row.len();
        for (i, &(t, height, material)) in row.iter().enumerate() {
            let [x, y] = mix(p, e, t);
            mesh.verts.push([x, y, height]);
            if i + 1 == m {
                continue;
            }
            let a = (j * m + i) as u32;
            let b = (((j + 1) % N) * m + i) as u32;
            mesh.faces.push(vec![a, a + 1, b + 1, b]);
            // The bare seat has neither a twill nor a nap material slot.
            mesh.mats.push(if with_outer { material } else { material - 2 });
        }
    }
    mesh
}

fn knuckle(x0: f32, x1: f32, cy: f32, zc: f32, r: f32, segs: usize) -> Mesh {
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(2 * (segs + 1));
    for x in [x0, x1] {
        for k in 0..=segs {
            let t = core::f32::consts::PI * k as f32 / segs as f32;
            verts.push([x, cy + r * t.cos(), zc + r * t.sin()]);
        }
    }
    let m = (segs + 1) as u32;
    let mut faces: Vec<Vec<u32>> = (0..segs as u32).map(|k| vec![k, m + k, m + k + 1, k + 1]).collect();
    faces.push((0..m).collect());
    faces.push((0..m).rev().map(|k| m + k).collect());
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The fixed barrels live only on the lower rail when the Track face is up.
/// The folded silhouette presents the soft rolled return instead.
pub(super) fn housing(panel: Panel, tex: &Path) -> Piece {
    assembly(panel, Some(tex))
}

pub(super) fn rim(panel: Panel) -> Piece {
    assembly(panel, None)
}

fn assembly(panel: Panel, tex: Option<&Path>) -> Piece {
    let (name, rect, caption) = match panel {
        Panel::Strip => (
            "cowl",
            [-740., 52., 1480., 148.],
            "folded cover and recessed display, tapered twill and nap",
        ),
        Panel::Track => (
            "track",
            [-740., -200., 1480., 400.],
            "Track cover and shadow under the return, short hinge barrels and suede sill",
        ),
        Panel::Compact => (
            "compact",
            [-600., -270., 1200., 540.],
            "recessed 252 px dial and coated cover for the small opening",
        ),
        Panel::Cockpit => (
            "binnacle",
            [-720., -280., 1440., 560.],
            "720S dial and car behind coated glass, black polariser and Alcantara return",
        ),
    };
    let (name, caption) = if tex.is_some() {
        (name, caption)
    } else {
        let rim = match panel {
            Panel::Cockpit => "binnacle_rim",
            Panel::Track => "track_rim",
            Panel::Strip => "cowl_rim",
            Panel::Compact => "compact_rim",
        };
        (
            rim,
            "glass, recessed polariser and finished black bezel with the outer housing removed",
        )
    };
    let mut scene = stage(name, rect);
    panel.light(&mut scene);
    scene.add(Part::mesh(
        "rolled_bezel",
        [0., 0.],
        0.,
        shell(panel, tex.is_some()),
        finishes(panel, tex),
    ));
    display_stack(&mut scene, panel);
    if tex.is_some() && panel == Panel::Track {
        let metal = mat::brushed(metal::GUNMETAL).rough(0.50).named("satin_barrels");
        for side in [-1., 1.] {
            for i in 0..3 {
                let x = side * (496. + i as f32 * 26.);
                scene.add(Part::mesh(
                    &format!("hinge_{side}_{i}"),
                    [0., 0.],
                    0.,
                    knuckle(x - 12., x + 12., 193.2, 30., 3.6, 28),
                    vec![metal.clone()],
                ));
            }
        }
    }
    Piece {
        stem: name,
        what: caption,
        level: Level::Normal,
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_crossing_or_fold_back_on_either_cheek() {
        // Test all four corners of every section, not just the diagonals.
        // In screen space positive z faces have clockwise-negative area.
        for panel in [Panel::Cockpit, Panel::Compact, Panel::Track, Panel::Strip] {
            for with_outer in [true, false] {
                let mesh = shell(panel, with_outer);
                let stride = mesh.verts.len() / N;
                for (i, face) in mesh.faces.iter().enumerate() {
                    let band = i % (stride - 1);
                    let rim = band == 0 || band + 2 == stride;
                    for k in 0..4 {
                        let at = |j: usize| mesh.verts[face[(k + j) % 4] as usize];
                        let (a, b, c) = (at(0), at(1), at(3));
                        let area = (b[1] - a[1]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[1] - a[1]);
                        if rim {
                            assert!(area.abs() < 0.0001, "wall {panel:?}/{i}/{k} is tilted");
                        } else {
                            assert!(area > 0., "backwards {panel:?}/{i}/{k} area={area}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_track_cheeks_roll_over_between_the_outer_wall_and_the_glass() {
        let shell = shell(Panel::Track, true);
        let mut count = [0, 0];
        for row in shell.verts.chunks_exact(shell.verts.len() / N) {
            let [x, y, _] = row[0];
            if x.abs() > 710. && (0.0..50.0).contains(&y) {
                let z = |i: usize| row[i][2];
                // Take the section across the suede, skipping the two
                // upright wall vertices and the rolled metal seat.
                let high = z(10) - 0.5 * (z(2) + z(18));
                assert!((11.0..16.0).contains(&high), "{x} {y} {high}");
                count[usize::from(x > 0.)] += 1;
            }
        }
        assert!(count.into_iter().all(|n| n >= 30));
    }

    #[test]
    fn lower_track_roll_reaches_both_corners_and_leaves_the_inner_seat_alone() {
        let full = shell(Panel::Track, true);
        let rim = shell(Panel::Track, false);
        let paired = full
            .verts
            .chunks_exact(full.verts.len() / N)
            .zip(rim.verts.chunks_exact(rim.verts.len() / N));
        let mut sides = [0; 2];
        for (row, bare) in paired {
            assert_eq!(&row[18..], &bare[1..]);
            let [x, y, _] = row[0];
            if x.abs() > 652. && (120.0..160.0).contains(&y) {
                let rise = row[10][2] - 0.5 * (row[2][2] + row[18][2]);
                assert!((15.0..24.0).contains(&rise), "{x} {y} {rise}");
                sides[usize::from(x > 0.)] += 1;
            }
        }
        assert!(sides.into_iter().all(|count| count >= 10));
    }

    #[test]
    fn folded_rail_carries_at_least_one_full_twill_repeat_above_the_suede() {
        let mesh = shell(Panel::Strip, true);
        let stride = mesh.verts.len() / N;
        let mut samples = 0;
        for (section, bands) in mesh.verts.chunks_exact(stride).zip(mesh.mats.chunks_exact(stride - 1)) {
            if section[0][1] < 198. || section[0][0].abs() > 500. {
                continue;
            }
            let mut carbon = 0.;
            let mut nap = 0.;
            for (ends, &material) in section.windows(2).zip(bands) {
                let span = (ends[1][1] - ends[0][1]).abs();
                match material {
                    0 => carbon += span,
                    1 => nap += span,
                    _ => {}
                }
            }
            // 4.75 px per tow and four tows to the repeat.
            assert!(
                carbon >= 19.,
                "rail at x={} has only {carbon} px of twill",
                section[0][0]
            );
            assert!((2.5..3.8).contains(&nap), "suede return {nap}");
            samples += 1;
        }
        assert!(samples > 1000);
    }

    #[test]
    fn return_has_no_step_in_height_at_the_material_change() {
        for panel in [Panel::Cockpit, Panel::Compact, Panel::Track, Panel::Strip] {
            let mesh = shell(panel, true);
            let m = mesh.verts.len() / N;
            for (i, p) in mesh.verts.iter().enumerate() {
                let next = mesh.verts[(i + m) % mesh.verts.len()];
                let dz = (p[2] - next[2]).abs();
                assert!(dz < 0.24, "sudden step {panel:?}/{i} {dz}");
            }
        }
    }

    #[test]
    fn cockpit_keeps_the_clear_opening_above_the_actual_mount() {
        let pts = boundary(&Panel::Cockpit.edge(true), N);
        let x = pts.iter().map(|p| p[0].abs()).fold(0_f32, f32::max);
        assert!((x - 710.).abs() < 0.1);
        assert!((pts[0][1] - 40. + 315.).abs() < 0.05);
        assert!((pts[N / 2][1] - 40. - 222.).abs() < 0.1);
        // The wide electric and early-shift readings come closest at
        // these right-hand corners. Leave at least 12 px to the return.
        for mark in [[695., -118.], [694., -121.], [697., -112.]] {
            assert!(pts.iter().all(|&p| distance(p, mark) >= 12.));
        }
        let frame = shell(Panel::Cockpit, true);
        assert!(frame.verts.iter().all(|[x, y, _]| x.abs() < 720. && y.abs() < 280.));
    }

    #[test]
    fn the_real_cover_sits_under_the_lip_on_every_panel() {
        for panel in [Panel::Cockpit, Panel::Compact, Panel::Track, Panel::Strip] {
            let scene = housing(panel, Path::new("nap.png")).scene;
            let backing = &scene.parts[1];
            let pane = &scene.parts[2];
            assert!((backing.top() - panel.floor()).abs() < 0.0001);
            assert!(pane.z > backing.top());
            assert_eq!(pane.mats[0].v["kind"], "glass");
            if matches!(panel, Panel::Cockpit | Panel::Compact) {
                for p in &scene.parts[3..] {
                    assert!(p.z > backing.top(), "buried {}", p.name);
                    assert!(p.top() < pane.z, "cover collision {}", p.name);
                }
                let reach = super::super::instruments::spear(panel == Panel::Compact);
                let needle_bottom = panel.floor() + 8.45;
                assert!(needle_bottom > scene.parts[4].top());
                assert!(needle_bottom + reach.scene.parts[0].top() < pane.z);
            }
            assert!((pane.top() - 4.2).abs() < 0.001);
            let crate::hero::part::Shape::Mesh(m) = &scene.parts[0].shape else {
                panic!("the opening needs its rolled wall");
            };
            let stride = m.verts.len() / N;
            for section in m.verts.chunks_exact(stride) {
                assert!(section[stride - 1][2] <= backing.z);
                assert!(section[stride - 2][2] > pane.top());
            }
        }
    }

    #[test]
    fn outlines_keep_the_two_measured_openings_and_the_hood_box() {
        for (folded, top, bottom) in [(false, -167., 187.), (true, 78., 171.)] {
            let pts = boundary(&outline(folded, true), N);
            assert!(pts[0][0].abs() < 0.05 && (pts[0][1] - top).abs() < 0.05);
            assert!((pts[N / 2][1] - bottom).abs() < 0.1);
            let hw = shell(if folded { Panel::Strip } else { Panel::Track }, true);
            assert!(hw
                .verts
                .iter()
                .all(|[x, y, z]| x.abs() < 740. && y.abs() <= 199.01 && z.is_finite()));
            assert!(hw.mats.contains(&1) && hw.mats.contains(&2));
            assert_eq!(hw.mats.len(), hw.faces.len());
            assert!(hw.faces.iter().flatten().all(|&v| (v as usize) < hw.verts.len()));
        }
    }

    #[test]
    fn removing_the_outer_frame_leaves_the_whole_seat_in_register() {
        for panel in [Panel::Cockpit, Panel::Compact, Panel::Track, Panel::Strip] {
            let full = shell(panel, true);
            let bare = shell(panel, false);
            let stride = full.verts.len() / N;
            let slim = bare.verts.len() / N;
            assert_eq!(slim, 15);
            assert_eq!(bare.faces.len(), N * (slim - 1));
            assert_eq!(bare.mats.len(), bare.faces.len());
            assert!(bare.faces.iter().flatten().all(|&i| (i as usize) < bare.verts.len()));
            for station in 0..N {
                let end = (station + 1) * stride;
                let base = station * slim;
                let wall = &bare.verts[base..base + slim];
                assert_eq!(wall[1..], full.verts[end - slim + 1..end]);
                assert_eq!(wall[0][..2], wall[1][..2]);
                assert!(wall[0][2] < panel.floor() && wall[1][2] > 4.2);
                let start = station * (slim - 1);
                let finish = (station + 1) * (stride - 1);
                assert_eq!(bare.mats[start], 3);
                for j in 1..slim - 1 {
                    let slot = bare.mats[start + j];
                    assert!(slot < 5);
                    assert_eq!(slot + 2, full.mats[finish - (slim - 1) + j]);
                }
            }
        }
    }

    #[test]
    fn bare_glass_keeps_the_dial_and_has_no_hinges_or_trim_materials() {
        for panel in [Panel::Cockpit, Panel::Compact, Panel::Track, Panel::Strip] {
            let full = housing(panel, Path::new("nap.png")).scene;
            let bare = rim(panel).scene;
            assert_eq!(bare.eye, full.eye);
            assert_eq!(bare.rig, full.rig);
            let parts = &bare.parts;
            assert_eq!(parts[0].mats.len(), 5);
            assert_eq!(
                parts.len() + if panel == Panel::Track { 6 } else { 0 },
                full.parts.len()
            );
            // Removing the crown lowers the moulding's highest point.
            // Compare its seat station by station in the test above.
            assert_eq!(parts[0].name, full.parts[0].name);
            assert_eq!(parts[0].z, full.parts[0].z);
            assert!(parts[0].top() < full.parts[0].top());
            for (p, t) in parts.iter().zip(&full.parts).skip(1) {
                assert_eq!((&p.name, p.z, p.top()), (&t.name, t.z, t.top()));
                assert!(!p.name.starts_with("hinge_"));
            }
            for m in &parts[0].mats {
                assert!(!matches!(m.v["kind"].as_str(), Some("carbon" | "leather")));
            }
        }
    }

    #[test]
    fn the_backing_and_glass_end_inside_the_bare_lip_even_between_vertices() {
        // Signed clearance to the nearest point of the actual wall.
        // Sample both the wall and the interpolated sheet at all stations.
        fn clearance(p: Point, ring: &[Point], i: usize) -> f32 {
            let mut best = f32::INFINITY;
            for j in i + N - 24..=i + N + 24 {
                let a = ring[j % N];
                let b = ring[(j + 1) % N];
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let (x, y) = (p[0] - a[0], p[1] - a[1]);
                let t = ((x * dx + y * dy) / (dx * dx + dy * dy).max(1e-8)).clamp(0., 1.);
                let d = distance(p, mix(a, b, t));
                if d < best.abs() {
                    best = if x * dy > y * dx { -d } else { d };
                }
            }
            best
        }
        for panel in [Panel::Cockpit, Panel::Compact, Panel::Track, Panel::Strip] {
            let mesh = shell(panel, false);
            let stride = mesh.verts.len() / N;
            let wall = |j: usize| {
                mesh.verts
                    .chunks_exact(stride)
                    .map(|s| [s[j][0], s[j][1]])
                    .collect::<Vec<_>>()
            };
            let outer = wall(0);
            let opening = wall(stride - 1);
            for (sheet, (min_in, min_out)) in seated_sheets(panel).into_iter().zip([(0.58, 0.30), (0.47, 0.42)]) {
                let points = sheet.points;
                let n = points.len();
                let step = N / n;
                for i in 0..N {
                    let v = mix(
                        points[i / step],
                        points[(i / step + 1) % n],
                        (i % step) as f32 / step as f32,
                    );
                    let margin = clearance(v, &outer, i);
                    let overlap = -clearance(v, &opening, i);
                    assert!(
                        margin >= min_out && overlap >= min_in,
                        "{panel:?} station {i} overlap {overlap}, margin {margin}"
                    );
                }
            }
        }
    }
}
