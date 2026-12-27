//! Measured faceplate and moulding of the R4g arcade tube.
//! Coordinates are relative to the horizon. Positive z faces the driver.
//! The picture is behind a closed glass cap, with a separate deposit on
//! the inner surface. The bezel is a sweep between the two board contours.

use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, Mat};
use crate::hero::part::{Part, Seen};
use crate::hero::rig::Rig;
use crate::hero::{Passes, Scene};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum View {
    Cockpit,
    Hood,
    Compact,
}

pub(super) const VIEWS: [View; 3] = [View::Cockpit, View::Hood, View::Compact];

#[derive(Clone, Copy)]
struct Tube {
    half: [f32; 2],
    centre: f32,
    edge: f32,
    top: f32,
    bottom: f32,
    corner: f32,
    radius: f32,
    view: View,
}

impl View {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Cockpit => "cabinet",
            Self::Hood => "visor",
            Self::Compact => "small",
        }
    }

    fn tube(self) -> Tube {
        let (half, centre, edge, top, bottom, corner, radius) = match self {
            Self::Cockpit => ([720., 280.], 0., 664., -248., 244., 28., 3092.),
            Self::Hood => ([880., 200.], 16., 816., -156., 188., 28., 3755.),
            Self::Compact => ([600., 270.], 0., 546., -236., 236., 80., 3092.),
        };
        Tube {
            half,
            centre,
            edge,
            top,
            bottom,
            corner,
            radius,
            view: self,
        }
    }
}

type Point = [f32; 2];
const ROOF: usize = 320;
const CORNER: usize = 80;
const SIDE: usize = 112;
const QUARTER: usize = ROOF + CORNER + SIDE;
const COUNT: usize = QUARTER * 4;
const GLASS: f32 = 5.25;
const SEAT: f32 = 4.4;

// The wall catches the studio key at both lower corners. Keep its gloss
// narrow, but return less light than the polished radius above it.
pub(super) const RETURN_SPEC: f32 = 0.22;

fn empty() -> Mesh {
    Mesh {
        verts: vec![],
        faces: vec![],
        mats: vec![],
        smooth: true,
    }
}

fn quad(m: &mut Mesh, points: [u32; 4], slot: u8) {
    m.faces.push(points.to_vec());
    m.mats.push(slot);
}

impl Tube {
    /// Stable at the crown where subtracting equal radii loses precision.
    fn cap(&self, x: f32, y: f32) -> f32 {
        let r2 = x * x + (y - self.centre).powi(2);
        -r2 / (self.radius + (self.radius.powi(2) - r2).sqrt())
    }

    /// The outer mould and picture meet the same radial station in each
    /// quadrant. Follow the board's two quadratic corners and shallow bow.
    /// The hood has a shallower bow and a shorter corner.
    fn rails(&self, i: usize) -> (Point, Point) {
        let quadrant = i / QUARTER;
        let k = i % QUARTER;
        let k = if quadrant.is_multiple_of(2) { k } else { QUARTER - k };
        let sx = if quadrant >= 2 { -1. } else { 1. };
        let lower = matches!(quadrant, 1 | 2);
        let [w, h] = self.half;
        let gap = if self.view == View::Hood { 28. } else { 36. };
        let c = self.corner;
        let edge = self.edge;
        let bow = if self.view == View::Hood { 16. } else { 24. };
        let curve = 4.;
        let half = (self.bottom - self.top) * 0.5;
        let (ax, ay, bx, by) = if k < ROOF {
            let t = k as f32 / ROOF as f32;
            ((edge - gap) * t, bow * t * t, (w - c) * t, 0.)
        } else if k < ROOF + CORNER {
            let t = (k - ROOF) as f32 / CORNER as f32;
            let (a, b) = (std::f32::consts::FRAC_PI_2 * t).sin_cos();
            (
                edge - gap * (1. - t).powi(2),
                bow + 2. * curve * t * (1. - t) + gap * t * t,
                w - c + c * a,
                c * (1. - b),
            )
        } else {
            let t = (k - ROOF - CORNER) as f32 / SIDE as f32;
            (edge, bow + gap + t * (half - bow - gap), w, c + t * (h - c))
        };
        let a = if lower { self.bottom - ay } else { self.top + ay };
        let b = self.centre + if lower { h - by } else { by - h };
        ([sx * ax, a], [sx * bx, b])
    }

    /// Outward normal to the opening in screen pixels. The cabinet wall
    /// slopes towards its own corner. Following that slope also for the
    /// rim would pinch the 4.4 px seat at the top of the shallow visor.
    fn seat(&self, i: usize, width: f32) -> Point {
        let [x, y] = self.rails(i).0;
        let [a, b] = self.rails((i + COUNT - 1) % COUNT).0;
        let [c, d] = self.rails((i + 1) % COUNT).0;
        let s = width / (c - a).hypot(d - b);
        [x + (d - b) * s, y - (c - a) * s]
    }

    /// A ray from the picture to the outer mould crosses the shadow
    /// gap, the glossy return, a rounded highlight and satin stipple.
    /// The front land of the deep tube stays 60 px ahead of the crown.
    /// All three have 20 px of face. Scale only the inner roll where the roof narrows.
    fn mould(&self, cabinet: bool) -> Mesh {
        let mut m = empty();
        let mut stride = 0;
        for i in 0..COUNT {
            let ([x, y], [xx, yy]) = self.rails(i);
            let (dx, dy) = (xx - x, yy - y);
            let width = dx.hypot(dy);
            let z = self.cap(x, y);
            // A moulded fascia falls away along the brow and down each
            // cheek. Only depth changes. Both projected rails stay fixed.
            let fall = 0.088 * xx.powi(2) / self.half[0] + 0.064 * (yy - self.centre).powi(2) / self.half[1];
            let front = if self.view == View::Hood { 24. } else { 60. } - fall;
            let land = width - 20.;
            let k = (land / 13.).clamp(0.52, 1.);
            let rim = self.seat(i, SEAT);
            let mut row = Vec::with_capacity(if cabinet { 52 } else { 8 });
            let mut station = |at: Point, depth: f32, mat: u8| {
                row.push(([at[0], at[1], depth], mat));
            };
            let at = |s: f32| [x + dx * (s / width), y + dy * (s / width)];
            let blend = |a: Point, b: Point, t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            let start = [x, y];
            station(start, z - GLASS - 2., 0);
            station(start, z + 0.55 * k, 0);
            station(blend(start, rim, 0.3 / SEAT), z + 1.1 * k, 0);
            station(blend(start, rim, 1.2 / SEAT), z + 1.45 * k, 0);
            station(blend(start, rim, 3.4 / SEAT), z + 1.45 * k, 0);
            station(blend(start, rim, 4. / SEAT), z + 1.8 * k, 1);
            station(rim, z + 2.8 * k, 1);
            if cabinet {
                let hi = front - 4. * k;
                let lo = z + 2.8 * k;
                let end = at(land - 4. * k);
                // The deep ABS reveal turns gently toward the driver. Leave
                // its seat, outer radius and the clear aperture on their rails.
                for j in 1..=12 {
                    let t = j as f32 / 12.;
                    let rise = t + 0.81 * t * (1. - t);
                    station(blend(rim, end, t), lo + (hi - lo) * rise, if j == 12 { 2 } else { 1 });
                }
                for j in 1..=12 {
                    let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_2 / 12.).sin_cos();
                    station(at(land - 4. * k * c), hi + 4. * k * s, if j == 12 { 3 } else { 2 });
                }
                // A shallow crown carries the reflection over the brow and
                // sill. The rounded edges still finish at the original depth.
                let span = width - 3. * k - land;
                for j in 1..=12 {
                    let u = j as f32 / 12.;
                    let crown = 10.4 * u * (1. - u);
                    station(at(land + span * u), front + crown, 3);
                }
                for j in 1..=8 {
                    let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_2 / 8.).sin_cos();
                    station(at(width - 3. * k * (1. - s)), front - 3. * k * (1. - c), 3);
                }
                station(at(width), -122., 3);
            } else {
                // Close the return behind the powder. Nothing remains
                // outside this lip when the cabinet is off.
                station(rim, z - GLASS - 2., 0);
            }
            stride = row.len();
            for (j, (v, material)) in row.into_iter().enumerate() {
                m.verts.push(v);
                let next = (j + 1) % stride;
                let a = (i * stride) as u32;
                let b = ((i + 1) % COUNT * stride) as u32;
                quad(
                    &mut m,
                    [a + j as u32, b + j as u32, b + next as u32, a + next as u32],
                    material,
                );
            }
        }
        debug_assert_eq!(stride * COUNT, m.verts.len());
        m
    }

    /// A parallel section of the same sphere, in board coordinates. The
    /// closed shell has a narrow return beyond the visible picture. A
    /// single sheet is also used for the reflection sources in a separate
    /// pass. The rectangular light sources are sampled every 8 px or less.
    fn surface(&self, bounds: [f32; 4], offset: f32, thickness: f32) -> Mesh {
        let [x0, y0, x1, y1] = bounds;
        let (nx, ny) = (((x1 - x0) / 8.).ceil() as usize, ((y1 - y0) / 8.).ceil() as usize);
        self.sheet(nx, ny, offset, thickness, |i, j| {
            [
                x0 + (x1 - x0) * i as f32 / nx as f32,
                y0 + (y1 - y0) * j as f32 / ny as f32,
            ]
        })
    }

    /// Use the four sides of the rolled opening as the boundary curves
    /// of a Coons patch. Both layers end inside the seal. A rectangular
    /// sheet would protrude at all four corners with the cabinet off.
    fn face(&self, offset: f32, thickness: f32) -> Mesh {
        const STEP: usize = 4;
        const CUT: usize = ROOF + CORNER / 2;
        const NX: usize = CUT * 2 / STEP;
        const NY: usize = (QUARTER - CUT) * 2 / STEP;
        let rim: Vec<_> = (0..COUNT).step_by(STEP).map(|i| self.seat(i, 1.35)).collect();
        let n = rim.len();
        let a = rim[n - CUT / STEP];
        let b = rim[CUT / STEP];
        let d = rim[(2 * QUARTER - CUT) / STEP];
        self.sheet(NX, NY, offset, thickness, |i, j| {
            let top = rim[(n - CUT / STEP + i) % n];
            let base = rim[(2 * QUARTER + CUT) / STEP - i];
            let left = rim[n - CUT / STEP - j];
            let right = rim[CUT / STEP + j];
            let u = i as f32 / NX as f32;
            let v = j as f32 / NY as f32;
            // Opposite sides are mirrors in x and have the same
            // y profile. Subtract the corners counted by both sweeps.
            [
                top[0] + (1. - u) * (left[0] - a[0]) + u * (right[0] - b[0]),
                top[1] + v * (base[1] - top[1]) + right[1] - (b[1] + v * (d[1] - b[1])),
            ]
        })
    }

    fn sheet(&self, nx: usize, ny: usize, offset: f32, thickness: f32, at: impl Fn(usize, usize) -> Point) -> Mesh {
        let mut m = empty();
        let sheet = |x: usize, y: usize| (y * (nx + 1) + x) as u32;
        let count = ((nx + 1) * (ny + 1)) as u32;
        let closed = thickness > 0.;
        for layer in 0..=usize::from(closed) {
            for j in 0..=ny {
                for i in 0..=nx {
                    let [x, y] = at(i, j);
                    m.verts.push([x, y, self.cap(x, y) + offset - layer as f32 * thickness]);
                    if i > 0 && j > 0 {
                        let a = layer as u32 * count;
                        let mut f = [sheet(i - 1, j - 1), sheet(i - 1, j), sheet(i, j), sheet(i, j - 1)].map(|p| p + a);
                        if layer == 1 {
                            f.reverse();
                        }
                        quad(&mut m, f, 0);
                    }
                }
            }
        }
        if closed {
            let mut edge = |p: u32, q: u32| quad(&mut m, [p, q, q + count, p + count], 0);
            for i in 0..nx {
                edge(sheet(i, 0), sheet(i + 1, 0));
                edge(sheet(i + 1, ny), sheet(i, ny));
            }
            for j in 0..ny {
                edge(sheet(nx, j), sheet(nx, j + 1));
                edge(sheet(0, j + 1), sheet(0, j));
            }
        }
        m
    }

    /// Retain the film colour temperatures and curved studio surround.
    /// Distances and the two softbox dimensions scale with the outer mould.
    /// The shallower visor needs its window lower in the reflection.
    fn studio(&self) -> Rig {
        let span = 2. * self.half[0];
        let mut rig = Rig::film(span).at(0., self.centre, 0.);
        rig.hdri = 0.033;
        // The glass reflects a finite window. Keep its centre off the
        // readout and its ends on the glass through both light swings.
        let compact = self.view == View::Compact;
        // Separate the key from the return on the two wide tubes. The
        // compact mould already has a strong edge from its closer strips.
        let (key, rim, kick) = if compact {
            (5.05, 2.20, 1.20)
        } else {
            (6.35, 1.85, 0.72)
        };
        for light in &mut rig.lights {
            // Azimuth, elevation, throw, width, height and calibrated power.
            let (az, el, dist, w, h, power) = match light.name {
                "key" => (-117., 35., 1.93, 1.15, 0.43, key),
                // A raking fill keeps the dark tube graded without a second window.
                "sky" => (-132., 62., 1.38, 0.51, 0.64, 0.015),
                // The two shallower views need a thinner streak. Keep the
                // window's luminance and its travel as the aperture changes.
                "sky2" if self.view == View::Cockpit => (-169., 56., 3.30, 0.095, 0.505, 0.00198),
                "sky2" if self.view == View::Hood => (-179., 56., 3.30, 0.078, 0.54, 0.00172),
                "sky2" => (-169., 56., 3.30, 0.078, 0.54, 0.00172),
                "rim" => (39., 20., 2., 1.66, 0.28, rim),
                "kick" => (-45., 18., 1.90, 1.18, 0.18, kick),
                // The smaller tube has the same radius but less sweep.
                // Bring the four strips in to carry light across the return.
                // Aim the short case diagonally so its narrow outer walls
                // keep modelling under both 1.25 degree light swings.
                "cyc_n" if compact => (-70., 24., 1.19, 0.58, 0.43, 1.53),
                "cyc_e" if compact => (-8., 14., 1.14, 0.49, 0.46, 0.82),
                "cyc_s" if compact => (75., 27., 1.08, 0.53, 0.36, 1.85),
                "cyc_w" if compact => (200., 13., 1.26, 0.57, 0.42, 0.98),
                "cyc_n" => (-88., 24., 2.41, 1.75, 1.10, 1.95),
                "cyc_e" => (6., 14., 3.20, 1.55, 0.75, 0.32),
                "cyc_s" => (94., 27., 2.48, 1.90, 0.94, 1.62),
                "cyc_w" => (175., 13., 3.65, 1.25, 0.85, 0.35),
                _ => continue,
            };
            light.az = az;
            light.el = el;
            light.dist = span * dist;
            light.size = [span * w, span * h];
            light.power = power;
        }
        rig
    }

    fn film(&self, label: &str, stock: &Path, cabinet: bool) -> Scene {
        let [w, h] = self.half;
        let frame = Frame::rect(-w, self.centre - h, w * 2., h * 2.).scaled(2.);
        let mut scene = Scene::new(&format!("synthwave_outrun_r4g_{label}"), frame);
        scene.samples = 320;
        scene.rig = self.studio();
        // A full 25 degree turn sends the window behind the visor.
        // A short turn moves it by about 10 px per key. Adjacent
        // reflections then overlap even on the compact glass.
        let key = scene.rig.lights[0].az;
        scene.swing = vec![key - 1.25, key + 1.25];
        scene.eye = Some([0., self.centre - 246., 2250.]);
        scene.passes = Passes {
            swing: true,
            ..Passes::BEAUTY
        };
        let mut shroud = vec![
            // The black seat absorbs most of the light. The moulded
            // radius still catches a thin strip even without the fascia.
            mat::matte([0.002, 0.002, 0.002])
                .named("light_trap")
                .rough(0.27)
                .set("spec", 0.18),
            mat::matte([0.019, 0.019, 0.021])
                .named("abs_return")
                .rough(0.17)
                .set("spec", RETURN_SPEC),
        ];
        if cabinet {
            shroud.extend([
                mat::matte([0.025, 0.026, 0.031]).named("rolled_lip").rough(0.167),
                stock_material(stock, "abs_stipple", 0.45, 1.14, [0.117, 0.119, 0.127], 2360.),
            ]);
        }
        scene.add(Part::mesh("moulding", [0., 0.], 0., self.mould(cabinet), shroud));
        let panel = self.face(-GLASS - 0.45, 0.7);
        scene.add(Part::mesh(
            "phosphor_bed",
            [0., 0.],
            0.,
            panel,
            vec![stock_material(
                stock,
                "p22_powder",
                0.84,
                0.44,
                [0.019, 0.019, 0.024],
                1090.,
            )],
        ));
        let window = mat::glass([0.947, 0.965, 0.970])
            .named("smoked_faceplate")
            .rough(0.035)
            .set("ior", 1.52);
        // The front reflects the room. The powder-facing surface of the
        // same glass scatters the return instead of forming a second image.
        // Preserve the polished perimeter where the two layers join.
        let deposit_side = window.clone().named("inner_glass").rough(0.32);
        let mut cap = self.face(0., GLASS);
        let back = cap.verts.len() as u32 / 2;
        for (face, slot) in cap.faces.iter().zip(&mut cap.mats) {
            if face.iter().all(|&i| i >= back) {
                *slot = 1;
            }
        }
        scene.add(Part::mesh(
            "picture_tube",
            [0., 0.],
            0.,
            cap,
            vec![window, deposit_side],
        ));
        scene
    }

    /// One channel each for the sun, the two cheeks and the foot of the
    /// digit. No direct picture and no strobe in the return plate. The
    /// source lies just outside the last interface to model the light
    /// already transmitted by the glass, exactly where the picture sits.
    fn spill(&self, scene: Scene) -> Scene {
        let mut scene = scene.light_pass();
        // The panels below are already the transmitted picture. Keep
        // the tube and deposit in the light paths, but never photograph
        // their reflections of the calibration sun, horizon or digit.
        for part in &mut scene.parts {
            part.seen = if part.name == "moulding" { Seen::Yes } else { Seen::No };
        }
        let mut patch = |name: &str, bounds: [f32; 4], colour: [f32; 3], strength: f32| {
            let source = self.surface(bounds, 0.20, 0.);
            scene.add(
                Part::mesh(
                    name,
                    [0., 0.],
                    0.,
                    source,
                    vec![mat::emissive(colour, strength).named(name)],
                )
                .unseen(),
            );
        };
        let r: f32 = if self.view == View::Hood { 116. } else { 168. };
        for i in 0..14 {
            let y = -12. - i as f32 * if self.view == View::Hood { 8. } else { 12. };
            let b = y + if self.view == View::Hood || i < 7 { 4. } else { 8. };
            let half = (r * r - b * b).sqrt().round();
            patch(&format!("slat_{i}"), [-half, y, half, b], [1., 0., 0.], 1.);
        }
        // Only the horizon is stationary. Road paint meets the wall at
        // moving contacts and must never leave a permanent ladder here.
        // Leave 3 px under the seal. The short end beyond the speed
        // key resumes at the same x and 40% drive as the live picture.
        let end = self.edge - 3.;
        let resume = if self.view == View::Hood {
            636.
        } else if self.half[0] < 640. {
            488.
        } else {
            630.
        };
        patch("left_line", [-end, 0., -end + 192., 4.], [0., 1., 0.], 1.);
        patch("right_line", [resume, 0., end, 4.], [0., 1., 0.], 0.4);
        let h = if self.view == View::Hood {
            136.
        } else if self.half[0] < 640. {
            176.
        } else {
            208.
        };
        // Broad lower stroke and short right return of the calibration 5.
        // Runtime values drive this low-frequency spill under the gear.
        let y = h + 16.;
        patch("foot", [-0.315 * h, y - 0.18 * h, 0.152 * h, y], [0., 0., 1.], 1.);
        patch(
            "ankle",
            [0.051 * h, y - 0.40 * h, 0.268 * h, y - 0.18 * h],
            [0., 0., 1.],
            1.,
        );
        scene
    }
}

/// The library's textured dielectric uses the supplied scan for both
/// colour and relief. Disable its fabric sheen on the mould and powder.
fn stock_material(root: &Path, label: &str, rough: f32, grain: f32, tint: [f32; 3], tile_px: f32) -> Mat {
    mat::leather([0.016, 0.017, 0.020], grain)
        .named(label)
        .set(
            "texture",
            root.join(format!("{label}.png")).to_string_lossy().into_owned(),
        )
        .set("tile_px", tile_px)
        .set("tint", serde_json::json!(tint))
        .rough(rough)
        .set("sheen", 0.)
}

impl View {
    pub(super) fn scene(self, stock: &Path) -> Scene {
        self.tube().film(self.label(), stock, true)
    }

    pub(super) fn rim(self, stock: &Path) -> Scene {
        self.tube().film(&format!("{}_rim", self.label()), stock, false)
    }
    pub(super) fn light(self, source: Scene) -> Scene {
        self.tube().spill(source)
    }

    /// The last two pixels can contain filtered light across the seat.
    /// Walk the actual bowed aperture one column at a time, with an
    /// inset on both axes. Reject a baked picture inside that opening.
    fn check_aperture(self, fields: &[crate::img::Img; 3]) -> crate::error::Result<()> {
        let t = self.tube();
        let [w, h] = t.half;
        let origin = t.centre - h;
        let mut station = 0;
        for col in 0..(t.edge as usize - 2) {
            let x = col as f32 + 0.5 + 2.;
            while station < QUARTER && t.rails(station).0[0] < x {
                station += 1;
            }
            let y = t.rails(station).0[1];
            let first = (y - origin + 2.).ceil() as usize;
            let last = (t.bottom - (y - t.top) - origin - 2.).floor() as usize;
            for ix in [w as usize + col, w as usize - 1 - col] {
                for (group, field) in super::GROUPS.into_iter().zip(fields) {
                    if let Some(iy) = (first..last).find(|&iy| field.get(ix, iy, 0) >= 0.5 / 65535.) {
                        return Err(crate::error::tool_err(
                            "Synthwave",
                            format!("{} {group} lights the picture at {ix},{iy}", self.label()),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn wall_returns(self, raw: &crate::img::Img) -> crate::error::Result<[crate::img::Img; 3]> {
        let [w, h] = self.tube().half;
        let fields = super::returns(raw, ((4. * w) as u32, (4. * h) as u32))?;
        self.check_aperture(&fields)?;
        Ok(fields)
    }
}

/// Single-key cabinet studies. Keep these away from the shipping tree
/// and the 320-sample masters. No implicit re-generation of the stock.
pub(super) fn study(ctx: &crate::ctx::Ctx, job: &str) -> crate::error::Result<()> {
    use crate::error::tool_err;
    use crate::hero::ship;
    use crate::img;
    let tiles = super::materials::checked(ctx)?;
    let mut paths = ctx.paths.clone();
    paths.masters = None;
    let folder = ctx.scratch(super::materials::DASH)?.join("look4g");
    for view in VIEWS {
        let rim = matches!(job, "case-rims" | "case-rim-light");
        if job == "case-look" && view != View::Cockpit {
            continue;
        }
        let mut sc = if rim { view.rim(&tiles) } else { view.scene(&tiles) };
        sc.samples = 40;
        sc.passes = Passes::BEAUTY;
        let slot = if rim {
            folder.join(format!("{}_rim", view.label()))
        } else {
            folder.join(view.label())
        };
        if matches!(job, "case-light" | "case-rim-light") {
            let out = view.light(sc).render(&paths, &slot.join("light"))?;
            let raw = img::load(
                out.emission
                    .as_deref()
                    .ok_or_else(|| tool_err("Synthwave", "no emission pass"))?,
            )?;
            let fields = view.wall_returns(&raw)?;
            for (group, field) in super::GROUPS.into_iter().zip(fields) {
                img::save_png(&field, &slot.join(format!("{group}.png")), true, true)?;
            }
            continue;
        }
        // Preview the daylight at its final exposure. Keep the
        // lamp pass and full masters at their original levels.
        sc.rig.exposure += super::DAYLIGHT;
        let draw = |scene: &Scene, dir: &Path| -> crate::error::Result<()> {
            let out = scene.render(&paths, dir)?;
            let film = ship::film(&img::load(&out.beauty[0])?, 0);
            img::save_png(&film, &dir.join("one.png"), false, true)?;
            Ok(())
        };
        draw(&sc, &slot)?;
        if job != "case-look" {
            continue;
        }
        // The left corner includes the rim, return and glass. Hold the
        // lights and the eye fixed as the film window moves to that crop.
        sc.frame = Frame::rect(-720., -280., 254., 180.).scaled(2.);
        for (row, glass) in [0.02_f32, 0.03, 0.06].into_iter().enumerate() {
            for (col, wall) in [0.15_f32, 0.22, 0.32].into_iter().enumerate() {
                let n = 1 + 3 * row + col;
                sc.name = format!("synthwave_outrun_r4g_corner_{n}");
                let m = &mut sc.parts[2].mats[0];
                *m = m.clone().rough(glass);
                let m = &mut sc.parts[0].mats[1];
                *m = m.clone().rough(wall);
                println!("  corner {n}: glass {glass:.2}, wall {wall:.2}");
                draw(&sc, &slot.join(format!("corner_{n}")))?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;
    use std::collections::BTreeMap;

    // On the sphere the normal bisects the directions to the eye and
    // the softbox. Solve for that point on the cap in local screen px.
    fn window_centre(t: Tube, rig: &Rig, mut eye: [f32; 3]) -> Point {
        use crate::hero::frame::PX;
        let window = rig.lights.iter().find(|l| l.name == "sky2").unwrap();
        let ([x, y, z], _) = window.place();
        let src = [x / PX, -y / PX, z / PX];
        eye[1] -= t.centre;
        let unit = |v: [f32; 3]| {
            let len = v[0].hypot(v[1]).hypot(v[2]);
            v.map(|x| x / len)
        };
        let mut p = [0.; 3];
        for _ in 0..16 {
            let a = unit(std::array::from_fn(|i| src[i] - p[i]));
            let b = unit(std::array::from_fn(|i| eye[i] - p[i]));
            let n = unit(std::array::from_fn(|i| a[i] + b[i]));
            let cap = [n[0] * t.radius, n[1] * t.radius, (n[2] - 1.) * t.radius];
            p = std::array::from_fn(|i| (p[i] + cap[i]) * 0.5);
        }
        [p[0], p[1] + t.centre]
    }

    #[test]
    fn small_views_keep_window_radiance_and_the_compact_strips_come_in() {
        let rig = |view: View| {
            let tube = view.tube();
            let span = 2. * tube.half[0];
            let studio = tube.studio();
            let lamp = |name: &str| {
                let l = studio.lights.iter().find(|light| light.name == name).unwrap();
                (l.size.map(|s| s / span), l.dist / span, l.power)
            };
            (lamp("sky2"), ["cyc_n", "cyc_e", "cyc_s", "cyc_w"].map(lamp))
        };
        let (window, strips) = rig(View::Cockpit);
        let (small, close) = rig(View::Compact);
        let (visor, _) = rig(View::Hood);
        for slit in [small, visor] {
            assert!(slit.0[0] < window.0[0] && slit.0[1] > window.0[1]);
            assert!((slit.1 - window.1).abs() < 1e-5);
            let area = |size: [f32; 2]| size[0] * size[1];
            let relative = (slit.2 / area(slit.0)) / (window.2 / area(window.0));
            assert!((relative - 1.).abs() < 0.02);
        }
        for (compact, full) in close.iter().zip(strips) {
            assert!(compact.1 < full.1);
            assert!(compact.0[0] < full.0[0] && compact.0[1] < full.0[1]);
        }
    }

    #[test]
    fn the_compact_return_has_its_own_strip_directions_but_the_same_key_swing() {
        for view in VIEWS {
            let angles = if view == View::Compact {
                [-70., -8., 75., 200.]
            } else {
                [-88., 6., 94., 175.]
            };
            for scene in [view.scene(Path::new("stock")), view.rim(Path::new("stock"))] {
                let light = |name: &str| scene.rig.lights.iter().find(|light| light.name == name).unwrap();
                for (name, expected) in ["cyc_n", "cyc_e", "cyc_s", "cyc_w"].into_iter().zip(angles) {
                    assert!((light(name).az - expected).abs() < 1e-5);
                }
                let key = light("key").az;
                assert_eq!(scene.swing, [key - 1.25, key + 1.25]);
            }
        }
    }

    #[test]
    fn the_seat_keeps_its_weak_reflection_with_and_without_the_fascia() {
        for view in VIEWS {
            let stock = Path::new("stock");
            for scene in [view.scene(stock), view.rim(stock)] {
                let materials = &scene.parts[0].mats;
                let seat = &materials[0].v;
                let return_wall = &materials[1].v;
                let spec = seat["spec"].as_f64().unwrap();
                assert!(spec > 0. && spec < 0.25);
                assert!(seat["rough"].as_f64().unwrap() > return_wall["rough"].as_f64().unwrap());
            }
        }
    }

    #[test]
    fn one_glossy_inner_wall_reflects_the_studio_and_the_tube() {
        for view in VIEWS {
            let stock = Path::new("stock");
            for scene in [view.scene(stock), view.rim(stock)] {
                let wall = &scene.parts[0].mats[1].v;
                let reflected = wall["spec"].as_f64().unwrap();
                assert!((reflected - 0.22).abs() < 1e-6);
                assert!((wall["rough"].as_f64().unwrap() - 0.17).abs() < 1e-6);
                assert!(reflected > scene.parts[0].mats[0].v["spec"].as_f64().unwrap());
                let lamp = view.light(scene.clone());
                let receiver = &lamp.parts[0].mats[1].v;
                for field in ["kind", "name", "rough", "spec"] {
                    assert_eq!(receiver[field], wall[field]);
                }
                // The lamp groups use neutral reflectance so they can be tinted independently.
                let grey = 0.019 * (0.2126 + 0.7152) + 0.021 * 0.0722;
                for c in 0..3 {
                    assert!((receiver["color"][c].as_f64().unwrap() - grey).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn window_moves_in_overlapping_steps_clear_of_the_lip() {
        for view in VIEWS {
            let t = view.tube();
            let scene = view.scene(Path::new("stock"));
            let rigs = scene.rigs();
            let [rest, left, right] = [0, 1, 2].map(|i| {
                let [x, y] = window_centre(t, &rigs[i], scene.eye.unwrap());
                // Allow the window its half width and half height, plus
                // the bow in the top return and the softness of the edge.
                assert!(x > -t.edge + 90. && x < -300., "{view:?} {x}");
                assert!(y > t.top + 32. && y < t.centre - 65., "{view:?} {y}");
                y
            });
            for step in [left - rest, rest - right] {
                assert!((8.0..13.0).contains(&step), "{view:?} {step}");
            }
        }
    }

    #[test]
    fn the_full_tube_falls_eighty_pixels_sideways_but_only_eleven_vertically() {
        let t = View::Cockpit.tube();
        assert_eq!(t.cap(0., 0.), 0.);
        assert!((t.cap(700., 0.) + 80.28).abs() < 0.01);
        assert!((t.cap(0., 260.) + 10.95).abs() < 0.01);
        for v in VIEWS {
            let t = v.tube();
            for x in [0., 285., t.edge] {
                for y in [t.top, t.centre, t.bottom] {
                    let z = t.cap(x, y);
                    let radius = (x * x + (y - t.centre).powi(2) + (z + t.radius).powi(2)).sqrt();
                    assert!((radius - t.radius).abs() < 0.001);
                    assert_eq!(t.cap(-x, y), z);
                }
            }
        }
    }

    #[test]
    fn board_edges_and_rolled_lip_hold_at_all_four_corners_of_every_quad() {
        for v in VIEWS {
            let t = v.tube();
            let (top, brow) = t.rails(0);
            let (side, cheek) = t.rails(QUARTER);
            let (bottom, sill) = t.rails(2 * QUARTER);
            assert_eq!(top, [0., t.top]);
            assert_eq!(side[0], t.edge);
            assert_eq!(bottom, [0., t.bottom]);
            assert_eq!(brow[1], t.centre - t.half[1]);
            assert_eq!(cheek[0], t.half[0]);
            assert_eq!(sill[1], t.centre + t.half[1]);
            if t.view == View::Hood {
                assert_eq!(t.rails(ROOF).0, [t.edge - 28., t.top + 16.]);
            } else {
                assert_eq!(t.rails(ROOF).0, [t.edge - 36., t.top + 24.]);
            }
            let m = t.mould(true);
            let stride = m.verts.len() / COUNT;
            for cross in m.verts.chunks_exact(stride) {
                let [inner, mid, outer] = [cross[30], cross[36], cross[42]];
                assert!((inner[2] - outer[2]).abs() < 1e-4);
                assert!((mid[2] - inner[2] - 2.6).abs() < 1e-4);
                assert!(cross[18][2] > cross[6][2], "{v:?} reveal hits the glass");
            }
            for (i, face) in m.faces.iter().enumerate() {
                let band = i % stride;
                if band == 0 || band + 2 >= stride {
                    continue;
                }
                for offset in 0..4 {
                    let p = |j: usize| m.verts[face[(j + offset) % 4] as usize];
                    let (a, b, c) = (p(0), p(3), p(1));
                    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                    assert!(area > 0., "{v:?} station {} band {band} folds back", i / stride);
                }
            }
        }
    }

    #[test]
    fn two_closed_surfaces_keep_the_air_gap_and_the_dark_plate_has_no_emitters() {
        for v in VIEWS {
            let t = v.tube();
            let scene = v.scene(Path::new("stock"));
            assert_eq!(scene.parts.len(), 3);
            assert_eq!(scene.frame.scale, 2.);
            assert_eq!(scene.frame.centre(), [0., t.centre]);
            assert!(scene.materials().iter().all(|m| m.v["kind"] != "emission"));
            assert!(scene.parts[0].mats[3].v["texture"]
                .as_str()
                .unwrap()
                .ends_with("abs_stipple.png"));
            assert!(scene.parts[1].mats[0].v["texture"]
                .as_str()
                .unwrap()
                .ends_with("p22_powder.png"));
            assert_eq!(scene.parts[2].mats[0].v["kind"], "glass");
            for (ix, offset, depth) in [(1, -GLASS - 0.45, 0.7), (2, 0., GLASS)] {
                let Shape::Mesh(ref m) = scene.parts[ix].shape else {
                    panic!("missing cap")
                };
                assert_eq!(m.mats.len(), m.faces.len());
                let (front, back) = m.verts.split_at(m.verts.len() / 2);
                for pair in front.iter().zip(back) {
                    let (&[x, y, z], &[bx, by, bz]) = pair;
                    assert_eq!([x, y], [bx, by]);
                    assert!((z - bz - depth).abs() < 0.0001);
                    assert!((t.cap(x, y) + offset - z).abs() < 0.0001);
                }
                let mut edges = BTreeMap::new();
                for face in &m.faces {
                    for i in 0..4 {
                        let (a, b) = (face[i], face[(i + 1) % 4]);
                        *edges.entry((a.min(b), a.max(b))).or_insert(0u8) += 1;
                    }
                }
                assert!(edges.values().all(|&n| n == 2), "{v:?} open edge");
            }
        }
    }

    #[test]
    fn only_the_moulding_can_receive_light_on_camera() {
        for view in VIEWS {
            for original in [view.scene(Path::new("stock")), view.rim(Path::new("stock"))] {
                assert!(original.parts.iter().all(|p| p.seen == Seen::Yes));
                let scene = view.light(original);
                let mut visible = scene.parts.iter().filter(|p| p.seen == Seen::Yes);
                assert_eq!(visible.next().unwrap().name, "moulding");
                assert!(visible.next().is_none());
                for name in ["picture_tube", "phosphor_bed"] {
                    assert!(scene.parts.iter().any(|p| p.name == name && p.seen == Seen::No));
                }
            }
        }
    }

    #[test]
    fn no_light_map_can_bake_the_calibration_image_into_the_picture() {
        for view in VIEWS {
            let t = view.tube();
            let [w, h] = t.half.map(|v| v as usize * 2);
            let mut fields = std::array::from_fn(|_| crate::img::Img::new(w, h, 1));
            let y = h / 2;
            let edge = t.edge as usize;
            for side in [w / 2 - edge - 1, w / 2 + edge] {
                fields[1].data[y * w + side] = 0.2;
            }
            // A real return at the crown lies outside the aperture.
            let roof = (t.top - t.centre + t.half[1]) as usize;
            fields[0].data[(roof - 1) * w + w / 2] = 0.1;
            view.check_aperture(&fields).unwrap();
            for (group, x, row) in [
                (0, w / 2, roof + 6),
                (1, w / 2 - edge + 6, y),
                (1, w / 2 + edge - 6, y),
                (2, w / 2, y + 100),
            ] {
                fields[group].data[row * w + x] = 1. / 65535.;
                assert!(view.check_aperture(&fields).is_err());
                fields[group].data[row * w + x] = 0.;
            }
        }
    }

    #[test]
    fn three_light_groups_share_the_same_return_and_never_include_the_flash() {
        for v in VIEWS {
            let sc = v.light(v.scene(Path::new("stock")));
            assert!(sc.passes.emission && !sc.passes.beauty && sc.swing.is_empty());
            let emitters = &sc.parts[3..];
            let mut labels = std::collections::BTreeSet::new();
            let mut counts = [0; 3];
            for panel in emitters {
                assert_eq!(panel.seen, Seen::No);
                assert!(labels.insert(&panel.name));
                let mat = &panel.mats[0].v;
                assert_eq!(mat["kind"], "emission");
                let colour = mat["color"].as_array().unwrap();
                assert_eq!(colour.iter().filter(|c| c.as_f64() == Some(1.)).count(), 1);
                let i = colour.iter().position(|c| c.as_f64() == Some(1.)).unwrap();
                counts[i] += 1;
            }
            assert_eq!(counts, [14, 2, 2]);
            let (left, right, resume) = match v {
                View::Cockpit => (-661., 661., 630.),
                View::Hood => (-813., 813., 636.),
                View::Compact => (-543., 543., 488.),
            };
            for (name, x0, x1, power) in [
                ("left_line", left, left + 192., 1.0_f32),
                ("right_line", resume, right, 0.4),
            ] {
                let panel = emitters.iter().find(|p| p.name == name).unwrap();
                let Shape::Mesh(ref strip) = panel.shape else {
                    panic!("horizon")
                };
                assert_eq!(panel.mats[0].v["color"], serde_json::json!([0., 1., 0.]));
                assert_eq!(panel.mats[0].v["emit_strength"], serde_json::json!(power));
                for [x, y, _] in &strip.verts {
                    assert!((x0..=x1).contains(x) && (0.0..=4.0).contains(y), "{v:?} {name}");
                }
                for corner in [[x0, 0.], [x1, 0.], [x1, 4.], [x0, 4.]] {
                    assert!(strip.verts.iter().any(|p| p[..2] == corner), "{v:?} {name}");
                }
            }
            let Shape::Mesh(ref m) = emitters[13].shape else {
                panic!("slat")
            };
            let roof = if v == View::Hood { -116. } else { -168. };
            assert_eq!(m.verts[0][1], roof);
            assert_eq!(m.verts[0][0], if v == View::Hood { -30. } else { -51. });
        }
    }

    #[test]
    fn only_the_inside_glass_scatters_the_window() {
        for v in VIEWS {
            for scene in [v.scene(Path::new("stock")), v.rim(Path::new("stock"))] {
                let glass = &scene.parts[2];
                let Shape::Mesh(m) = &glass.shape else {
                    panic!("missing glass")
                };
                let outer = &glass.mats[0].v;
                let inner = &glass.mats[1].v;
                assert_eq!(outer["ior"], inner["ior"]);
                assert!(outer["rough"].as_f64().is_some_and(|r| r < 0.08));
                assert!(inner["rough"].as_f64().is_some_and(|r| r > 0.2));
                let mut counts = [0, 0];
                for (face, &material) in m.faces.iter().zip(&m.mats) {
                    let n = face.iter().filter(|&&i| (i as usize) < m.verts.len() / 2).count();
                    assert_eq!(material, u8::from(n == 0));
                    if n == 0 || n == face.len() {
                        counts[usize::from(material)] += 1;
                    }
                }
                assert!(counts[0] > 0 && counts[0] == counts[1]);
            }
        }
    }

    #[test]
    fn the_abs_grain_stops_at_the_rolled_edge() {
        for view in VIEWS {
            let s = view.scene(Path::new("stock"));
            let case = &s.parts[0];
            let Shape::Mesh(m) = &case.shape else {
                panic!("missing moulding")
            };
            assert_eq!(case.mats[3].name(), "abs_stipple");
            assert!(case.mats[3].v["texture"].is_string());
            assert!(case.mats[..3].iter().all(|m| m.v.get("texture").is_none()));
            for section in m.mats.chunks_exact(m.verts.len() / COUNT) {
                let name = |i: usize| case.mats[usize::from(section[i])].name();
                assert!((6..18).all(|i| name(i) == "abs_return"));
                assert!((18..30).all(|i| name(i) == "rolled_lip"));
                assert!((30..section.len()).all(|i| name(i) == "abs_stipple"));
            }
        }
    }

    #[test]
    fn the_shroud_leaves_the_rolled_seat_and_both_full_caps_in_place() {
        for v in VIEWS {
            let t = v.tube();
            let full = v.scene(Path::new("stock"));
            let bare = v.rim(Path::new("stock"));
            assert_eq!(full.eye, bare.eye);
            assert_eq!(full.rig, bare.rig);
            assert_eq!(bare.parts.len(), 3);
            assert_eq!(bare.parts[0].mats.len(), 2);
            assert!(bare.parts[0].mats.iter().all(|m| m.v.get("texture").is_none()));
            fn mesh(scene: &Scene, i: usize) -> &Mesh {
                match &scene.parts[i].shape {
                    Shape::Mesh(m) => m,
                    _ => panic!("missing tube mesh"),
                }
            }
            let complete = mesh(&full, 0);
            let rim = mesh(&bare, 0);
            let long = complete.verts.len() / COUNT;
            assert_eq!(rim.verts.len(), 8 * COUNT);
            for i in 0..COUNT {
                let full_section = &complete.verts[i * long..(i + 1) * long];
                let section = &rim.verts[i * 8..(i + 1) * 8];
                assert_eq!(section[..7], full_section[..7]);
                assert_eq!(section[6][..2], section[7][..2]);
                let x = section[6][0] - section[0][0];
                let y = section[6][1] - section[0][1];
                assert!((x.hypot(y) - SEAT).abs() < 0.0002);
                assert_eq!(section[7][2], section[0][2]);
            }
            for n in [1, 2] {
                let layer = mesh(&bare, n);
                let reference = mesh(&full, n);
                assert_eq!(layer.verts, reference.verts);
                assert_eq!(layer.faces, reference.faces);
                let front = layer.verts.len() / 2;
                // The two broad surfaces use opposite winding. The
                // perimeter quads bridge them without a gap.
                let mut count = 0;
                for face in &layer.faces {
                    if !face.iter().all(|&j| (j as usize) < front) {
                        continue;
                    }
                    count += 1;
                    for i in 0..4 {
                        let point = |k: usize| layer.verts[face[(i + k) % 4] as usize];
                        let ([x, y, _], [a, b, _], [c, d, _]) = (point(0), point(3), point(1));
                        let area = (a - x) * (d - y) - (c - x) * (b - y);
                        assert!(area > 0.25, "{v:?} inverted or collapsed cap near {x}, {y}");
                    }
                }
                assert_eq!(count, 180 * 76);
                // Start at the crown, follow each edge and recover all
                // 512 measured points under the seal.
                for i in (0..COUNT).step_by(4) {
                    let [x, y] = t.seat(i, 1.35);
                    let point = if i <= 360 {
                        90 + i / 4
                    } else if i <= 664 {
                        (i - 360) / 4 * 181 + 180
                    } else if i <= 1384 {
                        76 * 181 + (1384 - i) / 4
                    } else if i <= 1688 {
                        (1688 - i) / 4 * 181
                    } else {
                        (i - 1688) / 4
                    };
                    let [a, b, _] = layer.verts[point];
                    assert!((a - x).hypot(b - y) < 0.0003, "{v:?} {i}: {a},{b} vs {x},{y}");
                }
            }
        }
    }
}
