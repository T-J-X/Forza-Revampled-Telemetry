//! Measured faceplate and moulding of the R4f arcade tube.
//! Coordinates are relative to the horizon. Positive z faces the driver.
//! The picture is behind a closed glass cap, with a separate deposit on
//! the inner surface. The bezel is a sweep between the two board contours.

use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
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
    hood: bool,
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
            Self::Hood => ([880., 200.], 20., 850., -172., 212., 10., 3755.),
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
            hood: self == Self::Hood,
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
    /// The hood keeps the square slot with a 1.5 px tool radius.
    fn rails(&self, i: usize) -> (Point, Point) {
        let quadrant = i / QUARTER;
        let k = i % QUARTER;
        let k = if quadrant.is_multiple_of(2) { k } else { QUARTER - k };
        let sx = if quadrant >= 2 { -1. } else { 1. };
        let lower = matches!(quadrant, 1 | 2);
        let [w, h] = self.half;
        let gap = if self.hood { 1.5 } else { 36. };
        let c = self.corner;
        let edge = self.edge;
        let bow = if self.hood { 0. } else { 24. };
        let curve = if self.hood { 0. } else { 4. };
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

    /// A ray from the picture to the outer mould crosses the shadow
    /// gap, the glossy return, a rounded highlight and satin stipple.
    /// The front land of the deep tube stays 60 px ahead of the crown.
    /// The narrow visor has 8 px for the entire profile at the roof.
    fn mould(&self) -> Mesh {
        let mut m = empty();
        let mut stride = 0;
        for i in 0..COUNT {
            let ([x, y], [xx, yy]) = self.rails(i);
            let (dx, dy) = (xx - x, yy - y);
            let width = dx.hypot(dy);
            let z = self.cap(x, y);
            let front = if self.hood { 9. } else { 60. };
            let k = if self.hood {
                (width / 30.).clamp(0.255, 0.72)
            } else {
                1.
            };
            let land = width - 8. * k;
            let mut row = Vec::with_capacity(36);
            let mut station = |s: f32, depth: f32, mat: u8| {
                row.push(([x + dx * (s / width), y + dy * (s / width), depth], mat));
            };
            station(0., z - GLASS - 2., 0);
            station(0., z + 0.55 * k, 0);
            station(0.3 * k, z + 1.1 * k, 0);
            station(1.2 * k, z + 1.45 * k, 0);
            station(3.4 * k, z + 1.45 * k, 0);
            station(4. * k, z + 1.8 * k, 1);
            station(4.4 * k, z + 2.8 * k, 1);
            let hi = front - 4. * k;
            let lo = z + 2.8 * k;
            for t in [0.035, 0.2, 0.45, 0.7, 0.955, 1.] {
                station(
                    4.4 * k + t * (land - 8.4 * k),
                    lo + (hi - lo) * t,
                    if t == 1. { 2 } else { 1 },
                );
            }
            for j in 1..=12 {
                let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_2 / 12.).sin_cos();
                station(land - 4. * k * c, hi + 4. * k * s, if j == 12 { 3 } else { 2 });
            }
            station(land + 0.7 * k, front, 3);
            station(width - 3. * k, front, 3);
            for j in 1..=8 {
                let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_2 / 8.).sin_cos();
                station(width - 3. * k * (1. - s), front - 3. * k * (1. - c), 3);
            }
            station(width, -122., 3);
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
    /// pass. Cells are at most 8 px wide in the actual cabinet.
    fn surface(&self, bounds: [f32; 4], offset: f32, thickness: f32) -> Mesh {
        let [x0, y0, x1, y1] = bounds;
        let (nx, ny) = (((x1 - x0) / 8.).ceil() as usize, ((y1 - y0) / 8.).ceil() as usize);
        let mut m = empty();
        let sheet = |x: usize, y: usize| (y * (nx + 1) + x) as u32;
        let count = ((nx + 1) * (ny + 1)) as u32;
        let closed = thickness > 0.;
        for layer in 0..=usize::from(closed) {
            for j in 0..=ny {
                let y = y0 + (y1 - y0) * j as f32 / ny as f32;
                for i in 0..=nx {
                    let x = x0 + (x1 - x0) * i as f32 / nx as f32;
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

    fn film(&self, label: &str, stock: &Path) -> Scene {
        let [w, h] = self.half;
        let frame = Frame::rect(-w, self.centre - h, w * 2., h * 2.).scaled(2.);
        let mut scene = Scene::new(&format!("synthwave_outrun_r4f_{label}"), frame);
        scene.samples = 320;
        scene.passes = Passes {
            swing: true,
            ..Passes::BEAUTY
        };
        let shroud = vec![
            mat::matte([0.002, 0.002, 0.002]).named("light_trap").set("spec", 0.),
            mat::matte([0.012, 0.012, 0.014]).named("abs_return").rough(0.22),
            mat::matte([0.016, 0.017, 0.020]).named("rolled_lip").rough(0.15),
            stock_material(stock, "abs_stipple", 0.50, 1.20, [0.23, 0.24, 0.26]),
        ];
        scene.add(Part::mesh("moulding", [0., 0.], 0., self.mould(), shroud));
        let e = self.edge + 2.;
        let bounds = [-e, self.top - 2., e, self.bottom + 2.];
        let panel = self.surface(bounds, -GLASS - 0.45, 0.7);
        scene.add(Part::mesh(
            "phosphor_bed",
            [0., 0.],
            0.,
            panel,
            vec![stock_material(stock, "p22_powder", 0.84, 0.44, [0.027, 0.027, 0.032])],
        ));
        let window = mat::glass([0.947, 0.965, 0.970])
            .named("smoked_faceplate")
            .rough(0.03)
            .set("ior", 1.52);
        scene.add(Part::mesh(
            "picture_tube",
            [0., 0.],
            0.,
            self.surface(bounds, 0., GLASS),
            vec![window],
        ));
        scene
    }
}

/// The library's textured dielectric uses the supplied scan for both
/// colour and relief. Disable its fabric sheen on the mould and powder.
fn stock_material(root: &Path, label: &str, rough: f32, grain: f32, tint: [f32; 3]) -> Mat {
    mat::leather([0.016, 0.017, 0.020], grain)
        .named(label)
        .set(
            "texture",
            root.join(format!("{label}.png")).to_string_lossy().into_owned(),
        )
        .set("tile_px", 1500.)
        .set("tint", serde_json::json!(tint))
        .rough(rough)
        .set("sheen", 0.)
}

impl View {
    pub(super) fn scene(self, stock: &Path) -> Scene {
        self.tube().film(self.label(), stock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;
    use std::collections::BTreeMap;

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
            if !t.hood {
                assert_eq!(t.rails(ROOF).0, [t.edge - 36., t.top + 24.]);
            }
            let m = t.mould();
            let stride = m.verts.len() / COUNT;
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
}
