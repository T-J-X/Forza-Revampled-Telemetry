//! Hands and needles: one part, lit from all round, and its silhouette for the contact shadow.
//!
//! A hand turns under a light that stands still, so its sprite needs the light from several sides:
//! seen from the hand, the light is at (the light's azimuth - the hand's angle), and the kit mixes the
//! two sprites on either side of that. The two flanks of a blade are flat planes that meet in a crisp
//! ridge, and the studio is brighter on the key's side, so one flank is bright while the other is dark
//! and they swap as the hand passes the light. A flat blade mirrors one spot of the room and reads as
//! paper.
use super::edge::{sweep, EdgeSpec};
use super::frame::Frame;
use super::geom::{cast, round_over, Mesh, Outline, Profile};
use super::mat::{self, Mat};
use super::part::Part;
use super::rig::{Rig, SWING};
use super::{Passes, Scene};
use crate::error::{tool_err, Result};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::f32::consts::FRAC_PI_2;
use std::path::{Path, PathBuf};

/// Empty px round a hand's sprite.
const MARGIN: f32 = 2.0;
/// Height of the flanks' foot over the hand's base (px).
const THICK: f32 = 1.4;
/// How much of the surround is left on the side away from the key.
const FAR_SIDE: f32 = 0.15;

/// A hand, pointing up, its pivot at the origin (local px).
#[derive(Debug, Clone, PartialEq)]
pub struct HandSpec {
    /// From the pivot to the tip.
    pub tip: f32,
    /// Where the blade starts: a narrow stem runs up to there. 0 for a plain needle, widest at its
    /// pivot.
    pub from: f32,
    /// How far it reaches behind the pivot.
    pub tail: f32,
    /// The blade's width at its widest.
    pub width: f32,
    /// Its width at the tip.
    pub point: f32,
    /// How far before the tip the blade starts to narrow; up to there it keeps its full width. 0 for a
    /// blade that narrows all the way.
    pub shoulder: f32,
    /// Radius of the cap over the pivot (0 for none).
    pub hub: f32,
    /// How far the ridge along the middle stands over the edges where the blade is widest. It falls
    /// with the blade's width, so the flanks keep one angle.
    pub ridge: f32,
    /// An opening along the middle: where it starts, where it ends, its width.
    pub slot: Option<[f32; 3]>,
    /// What fills the slot (lume, lacquer). Without it the slot is open.
    pub inlay: Option<Mat>,
    /// The body.
    pub metal: Mat,
    /// The middle of the cap.
    pub cap: Mat,
    /// A painted tip: from how many px off the pivot, and its linear colour.
    pub tip_colour: Option<(f32, [f32; 3])>,
}

impl HandSpec {
    /// A plain tapered needle in one metal: a tail of 0.22 of its length, a cap a little wider than
    /// the blade, a ridge of 0.3 of its width.
    #[must_use]
    pub fn new(tip: f32, width: f32, metal: Mat) -> Self {
        Self {
            tip,
            from: 0.0,
            tail: tip * 0.22,
            width,
            point: 1.0,
            shoulder: 0.0,
            hub: width * 0.9,
            ridge: width * 0.3,
            slot: None,
            inlay: None,
            cap: metal.clone(),
            metal,
            tip_colour: None,
        }
    }

    /// The right side's corners, tail to tip: half width and y.
    fn side(&self) -> Vec<[f32; 2]> {
        let h = self.width * 0.5;
        let stem = h * 0.4;
        let mut side = if self.from <= 0.0 {
            vec![[h * 0.8, self.tail], [h, 0.0]]
        } else {
            vec![
                [h * 0.9, self.tail],
                [stem, (self.tail * 0.5).min(self.hub.max(1.0))],
                [stem * 0.9, -self.from],
                [h, -self.from - self.width * 0.9],
            ]
        };
        if self.shoulder > 0.0 {
            side.push([h, self.shoulder - self.tip]);
        }
        side.push([(self.point * 0.5).max(0.2), -self.tip]);
        side
    }

    /// The outline.
    #[must_use]
    pub fn outline(&self) -> Outline {
        let right = self.side();
        let left = right.iter().rev().map(|p| [-p[0], p[1]]);
        let corners: Vec<[f32; 2]> = right.iter().copied().chain(left).collect();
        Outline::rounded(&corners, (self.width * 0.12).min(1.5))
    }

    /// Half the blade's width at `y`.
    fn half(&self, y: f32) -> f32 {
        let s = self.side();
        let k = s.windows(2).position(|w| y >= w[1][1]).unwrap_or(s.len() - 2);
        let (a, b) = (s[k], s[k + 1]);
        let t = ((y - a[1]) / (b[1] - a[1]).min(-1e-3)).clamp(0.0, 1.0);
        a[0] + (b[0] - a[0]) * t
    }

    /// Height of the flanks at `(x, y)`; `core` is the line where they begin.
    fn flank(&self, core: &Outline, x: f32, y: f32) -> f32 {
        THICK + self.ridge / (0.5 * self.width) * (reach(core, y) - x.abs()).max(0.0)
    }

    /// One flank (`side` 1 right, -1 left): the strip from the ridge, or from the slot, out to the
    /// rolled edge, with the walls of the slot and of both ends. Slots: metal, painted tip, walls. A
    /// body of its own per flank keeps the ridge crisp.
    fn flank_mesh(&self, core: &Outline, slot: Option<&Outline>, side: f32) -> Mesh {
        let (_, top, _, bottom) = core.bounds();
        let mut ys: Vec<f32> = core.points.iter().map(|p| p[1]).collect();
        ys.extend(slot.iter().flat_map(|o| o.points.iter().map(|p| p[1])));
        ys.extend(self.tip_colour.map(|(from, _)| -from));
        ys.retain(|y| (top..=bottom).contains(y));
        ys.sort_by(f32::total_cmp);
        ys.dedup_by(|b, a| *b - *a < 1e-3);
        let mut m = Mesh {
            smooth: true,
            ..Mesh::default()
        };
        // Per row: where the strip starts and ends, and the same two points for the walls.
        let rows: Vec<(f32, f32, f32)> = ys
            .iter()
            .map(|&y| (y, slot.map_or(0.0, |o| reach(o, y)).min(reach(core, y)), reach(core, y)))
            .collect();
        for &(y, a, b) in &rows {
            m.verts.push([side * a, y, self.flank(core, a, y)]);
            m.verts.push([side * b, y, THICK]);
        }
        let mut quad = |v: [[f32; 3]; 4]| {
            let first = m.verts.len() as u32;
            m.verts.extend(v);
            m.faces.push((first..first + 4).collect());
            m.mats.push(2);
        };
        for w in rows.windows(2) {
            let ((y0, a0, _), (y1, a1, _)) = (w[0], w[1]);
            if a0.max(a1) > 0.0 {
                quad([
                    [side * a0, y0, self.flank(core, a0, y0)],
                    [side * a1, y1, self.flank(core, a1, y1)],
                    [side * a1, y1, 0.0],
                    [side * a0, y0, 0.0],
                ]);
            }
        }
        for &(y, a, b) in rows.first().iter().chain(&rows.last()) {
            quad([
                [side * a, *y, self.flank(core, *a, *y)],
                [side * b, *y, THICK],
                [side * b, *y, 0.0],
                [side * a, *y, 0.0],
            ]);
        }
        let from = self.tip_colour.map_or(f32::MAX, |(from, _)| from);
        for (k, w) in rows.windows(2).enumerate() {
            let k = 2 * k as u32;
            m.faces.push(vec![k, k + 1, k + 3, k + 2]);
            m.mats.push(u8::from(-0.5 * (w[0].0 + w[1].0) > from));
        }
        m
    }

    /// The hand's parts, its base `z` px over the dial.
    pub fn parts(&self, name: &str, z: f32) -> Result<Vec<Part>> {
        let fault = |why: &str| Err(tool_err("hand", format!("{name}: {why}")));
        if self.tip - self.shoulder <= self.from + self.width || self.width <= 0.0 {
            return fault("the tip has to be further out than the blade's start and its width");
        }
        let o = self.outline();
        let slot = self
            .slot
            .map(|[a, b, w]| Outline::rrect(0.0, -0.5 * (a + b), w, b - a, w * 0.5, 8));
        if let Some([a, b, w]) = self.slot {
            if [a, b].iter().any(|y| self.half(-y) < 0.5 * w + 0.6) || b - a < w {
                return fault("the slot does not leave 0.6 px of metal on either side");
            }
        }
        let step = (self.width / 24.0).clamp(0.2, 0.8);
        // The outer edge is rolled for a hairline of light; the flanks begin inside it.
        let roll = EdgeSpec::rolled((self.width * 0.06).clamp(0.2, 0.6));
        let mut rim = Mesh {
            smooth: true,
            ..Mesh::default()
        };
        let Some(core) = sweep(&mut rim, &o, false, &roll, &|_, _| THICK, 0.0) else {
            return fault("it is too narrow for its rolled edge");
        };
        let mut parts = vec![Part::mesh(
            &format!("{name}_rim"),
            [0.0, 0.0],
            z,
            rim,
            vec![self.metal.clone(); 5],
        )];
        let paint = self.tip_colour.map_or_else(
            || self.metal.clone(),
            |(_, c)| mat::enamel(c).named(&format!("{name}_tip_paint")),
        );
        for (side, s) in [("right", 1.0), ("left", -1.0)] {
            parts.push(Part::mesh(
                &format!("{name}_{side}"),
                [0.0, 0.0],
                z,
                self.flank_mesh(&core, slot.as_ref(), s),
                vec![self.metal.clone(), paint.clone(), self.metal.clone()],
            ));
        }
        if let (Some(s), Some(fill), Some([_, _, w])) = (&slot, &self.inlay, self.slot) {
            let (x0, y0, x1, y1) = s.bounds();
            let m = cast(
                [x0 - step, y0 - step, x1 + step, y1 + step],
                step,
                Some((0.0, 0)),
                |x, y| s.inner(x, y) - 0.12,
                |_, y, d| self.flank(&core, 0.5 * w, y) - 0.7 + 0.5 * round_over(d, 0.8),
                |_, _, _| 0,
            );
            parts.push(Part::mesh(
                &format!("{name}_inlay"),
                [0.0, 0.0],
                z,
                m,
                vec![fill.clone()],
            ));
        }
        if self.hub > 0.0 {
            parts.push(Part::lathe(
                &format!("{name}_cap"),
                [0.0, 0.0],
                z,
                self.cap_profile(),
                vec![
                    self.cap.clone(),
                    mat::matte([0.006, 0.006, 0.007]).named("hand_groove"),
                    self.metal.clone(),
                ],
            ));
        }
        Ok(parts)
    }

    /// The cap: a domed middle, a groove and a rolled collar.
    fn cap_profile(&self) -> Profile {
        let r = self.hub;
        let top = THICK + self.ridge + 0.8;
        let quarter = |k: usize, n: usize| FRAC_PI_2 * k as f32 / n as f32;
        let (mid, collar, roll) = (r * 0.64, r * 0.72, (r * 0.18).min(2.0));
        let mut p = Profile::new();
        for k in 0..=16 {
            let a = quarter(k, 16);
            p = p.line(
                mid * a.sin(),
                top + r * 0.16 * a.cos(),
                if k < 16 { 0 } else { 1 },
                k == 16,
            );
        }
        p = p.sharp(mid, top - 0.8, 1).sharp(collar, top - 0.8, 1);
        for k in 0..=8 {
            let a = quarter(k, 8);
            p = p.line(r - roll + roll * a.sin(), top - roll * (1.0 - a.cos()), 2, k == 0);
        }
        // The groove's outer wall and the flat of the collar.
        let at = p.points.len() - 9;
        p.points.insert(
            at,
            super::geom::ProfilePoint {
                r: collar,
                z: top,
                mat: 2,
                sharp: true,
            },
        );
        p.sharp(r, 0.0, 2)
    }

    /// The hand alone at 2x, with a light at each of `azimuths` (degrees clockwise from 3 o'clock, as
    /// in [`super::rig`]).
    pub fn scene(&self, name: &str, azimuths: &[f32]) -> Result<Scene> {
        let Some((&first, rest)) = azimuths.split_first() else {
            return Err(tool_err("hand", format!("{name}: no light azimuth")));
        };
        let half = (0.5 * self.width).max(self.hub).ceil() + MARGIN;
        let (up, down) = (self.tip.ceil() + MARGIN, self.tail.max(self.hub).ceil() + MARGIN);
        let mut s = Scene::new(name, Frame::rect(-half, -up, 2.0 * half, up + down).scaled(2.0));
        let span = up + down;
        s.rig = studio(span, first).at(0.0, 0.5 * (down - up), 0.0);
        s.swing = rest.to_vec();
        s.passes = Passes {
            swing: !rest.is_empty(),
            ..Passes::BEAUTY
        };
        s.parts = self.parts(name, 2.0)?;
        Ok(s)
    }
}

/// Half the outline's width at `y`.
fn reach(o: &Outline, y: f32) -> f32 {
    let n = o.points.len();
    (0..n)
        .map(|i| (o.points[i], o.points[(i + 1) % n]))
        .filter(|(a, b)| (a[1] - y) * (b[1] - y) <= 0.0)
        .map(|(a, b)| {
            let t = if a[1] == b[1] { 1.0 } else { (y - a[1]) / (b[1] - a[1]) };
            (a[0] + (b[0] - a[0]) * t).max(a[0].min(b[0]))
        })
        .fold(0.0, f32::max)
}

/// The hands' studio: the hero rig with its key at `key`, and a surround that is bright on the key's
/// side only. Lit evenly from all four sides both flanks would shine alike.
#[must_use]
pub fn studio(span: f32, key: f32) -> Rig {
    let mut r = Rig::hero(span, SWING[0]).surround(span);
    for l in &mut r.lights {
        if ["cyc_e", "cyc_s"].contains(&l.name) {
            l.power *= FAR_SIDE;
        }
        l.az += key - SWING[0];
    }
    r.hdri_rot += key - SWING[0];
    r.exposure = -3.0;
    r
}

/// `n` light azimuths all round, starting at the rest key.
#[must_use]
pub fn all_round(n: usize) -> Vec<f32> {
    let n = n.max(1);
    (0..n).map(|k| SWING[0] + 360.0 * k as f32 / n as f32).collect()
}

/// Where a hand set landed.
#[derive(Debug, Clone, PartialEq)]
pub struct HandSet {
    /// One sprite per azimuth.
    pub lit: Vec<PathBuf>,
    /// Black, with the hand's coverage as alpha: blur it for the contact shadow.
    pub shadow: PathBuf,
    /// The sprite's place round the pivot (local px).
    pub frame: Frame,
}

/// Renders a hand ([`HandSpec::scene`]) into `out`.
pub fn hand_set(paths: &Paths, out: &Path, name: &str, spec: &HandSpec, azimuths: &[f32]) -> Result<HandSet> {
    let scene = spec.scene(name, azimuths)?;
    let lit = scene.render(paths, out)?.beauty;
    let first = lit
        .first()
        .ok_or_else(|| tool_err("hand", format!("{name}: no sprite came out")))?;
    let im = img::load(first)?;
    let shadow = out.join("shadow.png");
    let mask = Img::from_fn(im.w, im.h, 4, |x, y| [0.0, 0.0, 0.0, im.get(x, y, 3)]);
    img::save_png(&mask, &shadow, false, true)?;
    Ok(HandSet {
        lit,
        shadow,
        frame: scene.frame,
    })
}

#[cfg(test)]
mod tests {
    use super::super::part::Shape;
    use super::*;

    fn mesh(p: &Part) -> &Mesh {
        match &p.shape {
            Shape::Mesh(m) => m,
            _ => unreachable!("{} is not a mesh", p.name),
        }
    }

    fn baton() -> HandSpec {
        HandSpec {
            from: 60.0,
            slot: Some([90.0, 150.0, 4.0]),
            inlay: Some(mat::lume([0.9, 0.9, 0.8], 0.0)),
            tip_colour: Some((180.0, [0.5, 0.01, 0.01])),
            ..HandSpec::new(200.0, 14.0, mat::machined_alu())
        }
    }

    #[test]
    fn a_hand_reaches_from_its_tail_to_its_tip() {
        for h in [HandSpec::new(180.0, 9.0, mat::machined_alu()), baton()] {
            let (x0, y0, x1, y1) = h.outline().bounds();
            assert!((y0 + h.tip).abs() < 0.4 && (y1 - h.tail).abs() < 0.05, "{y0} {y1}");
            assert!((x1 - 0.5 * h.width).abs() < 0.3 && (x0 + x1).abs() < 1e-3, "{x0} {x1}");
            assert!(h.outline().inner(0.0, 0.0) > 1.5, "the pivot is inside");
        }
        // The stem is narrower than the blade.
        assert!(baton().half(-30.0) < 3.0 && (baton().half(-72.6) - 7.0).abs() < 0.01);
        // With a shoulder the blade is as wide there as where it starts, and still ends in its point.
        let sword = HandSpec {
            shoulder: 30.0,
            ..baton()
        };
        assert!((sword.half(-169.0) - 7.0).abs() < 0.01 && baton().half(-169.0) < 3.0);
        assert!(sword.half(-199.9) < 0.6 && sword.parts("sword", 0.0).is_ok());
        let short = HandSpec {
            shoulder: 130.0,
            ..baton()
        };
        assert!(
            short.parts("short", 0.0).is_err(),
            "the shoulder lies before the blade's widest place"
        );
    }

    #[test]
    fn the_two_flanks_meet_in_a_crisp_ridge_that_leans_both_ways() {
        let h = HandSpec::new(180.0, 9.0, mat::machined_alu());
        let parts = h.parts("needle", 2.0).unwrap();
        let (right, left) = (mesh(&parts[1]), mesh(&parts[2]));
        for (m, s) in [(right, 1.0), (left, -1.0)] {
            assert!(m.verts.iter().all(|v| v[0] * s >= -1e-4), "a flank stays on its side");
            assert!(m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()));
            // The ridge falls with the width, so the flank keeps its angle all the way.
            let slope = h.ridge / (0.5 * h.width);
            let ridge: Vec<[f32; 3]> = m
                .verts
                .iter()
                .filter(|v| v[0].abs() < 1e-4 && v[1] < -2.0 && v[1] > -176.0 && v[2] > 0.0)
                .copied()
                .collect();
            assert!(ridge.len() >= 2 && ridge.iter().any(|v| v[1] < -160.0), "{ridge:?}");
            for v in &ridge {
                let want = THICK + slope * (h.half(v[1]) - 0.54);
                assert!((v[2] - want).abs() < 0.02, "{v:?}, not {want}");
            }
        }
        // The key's side is the bright one.
        let rig = studio(200.0, 20.0);
        let power = |az: f32| {
            let near = |l: &&super::super::rig::Light| (l.az - az).abs() < 1e-3 && l.name.starts_with("cyc");
            rig.lights.iter().find(near).map(|l| l.power)
        };
        assert_eq!(rig.lights[0].az, 20.0);
        assert!(power(65.0) > power(155.0) && power(65.0).is_some());
        assert!(right.faces.len() + left.faces.len() < 40_000);
    }

    #[test]
    fn the_slot_is_open_until_it_is_filled() {
        let mut h = baton();
        let covers = |p: &Part, x: f32, y: f32| {
            mesh(p).faces.iter().zip(&mesh(p).mats).any(|(f, slot)| {
                *slot != 2
                    && Outline {
                        points: f
                            .iter()
                            .map(|&i| [mesh(p).verts[i as usize][0], mesh(p).verts[i as usize][1]])
                            .collect(),
                    }
                    .inner(x, y)
                        > 0.0
            })
        };
        let filled = h.parts("hour", 2.0).unwrap();
        assert_eq!(filled.len(), 5, "the rim, two flanks, the inlay and the cap");
        assert!(covers(&filled[3], 0.3, -120.0) && !covers(&filled[1], 0.3, -120.0));
        assert!(covers(&filled[1], 0.3, -170.0), "metal past the slot");
        h.inlay = None;
        assert_eq!(h.parts("hour", 2.0).unwrap().len(), 4);
        h.slot = Some([90.0, 190.0, 4.0]);
        assert!(h.parts("hour", 2.0).is_err(), "no metal left beside it at the tip");
        // The painted tip starts where it says.
        let m = mesh(&filled[1]);
        for (f, slot) in m.faces.iter().zip(&m.mats) {
            let y = f.iter().map(|&i| m.verts[i as usize][1]).fold(f32::MIN, f32::max);
            assert!(*slot != 1 || y < -179.0, "paint at {y}");
        }
        assert!(m.mats.contains(&1));
    }

    #[test]
    fn a_hand_set_has_a_sprite_per_azimuth_round_a_whole_pixel_pivot() {
        let az = all_round(8);
        assert_eq!((az.len(), az[0], az[7]), (8, -135.0, 180.0));
        let s = baton().scene("hour", &az).unwrap();
        assert_eq!(s.rigs().len(), 8);
        assert!((s.rigs()[3].lights[0].az - az[3]).abs() < 1e-3);
        let f = s.frame;
        assert_eq!([f.x.fract(), f.y.fract(), f.w.fract(), f.h.fract()], [0.0; 4]);
        assert!(f.y <= -202.0 && f.y + f.h >= 46.0);
        assert!(baton().scene("hour", &[]).is_err());
    }
}
