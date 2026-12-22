//! Hands and needles: one part, lit from all round, and its silhouette for the contact shadow.
//!
//! A hand turns under a light that stands still, so its sprite needs the light from several sides:
//! seen from the hand, the light is at (the light's azimuth - the hand's angle), and the kit mixes the
//! two sprites on either side of that. The two flanks of a blade meet in a crisp ridge, so one is
//! bright while the other is dark and they swap as the hand passes the light. A flat blade mirrors
//! one spot of the room and reads as paper.
use super::frame::Frame;
use super::geom::{cast, round_over, Outline, Profile};
use super::mat::{self, Mat};
use super::part::Part;
use super::rig::Rig;
use super::{Passes, Scene};
use crate::error::{tool_err, Result};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::f32::consts::FRAC_PI_2;
use std::path::{Path, PathBuf};

/// Empty px round a hand's sprite.
const MARGIN: f32 = 2.0;
/// The lowest point of a hand's blade over its base (px): what the wall round it shows.
const THICK: f32 = 1.4;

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
    /// Radius of the cap over the pivot (0 for none).
    pub hub: f32,
    /// How far the ridge along the middle stands over the edges.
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
        let end = [(self.point * 0.5).max(0.2), -self.tip];
        if self.from <= 0.0 {
            return vec![[h * 0.8, self.tail], [h, 0.0], end];
        }
        let stem = h * 0.4;
        vec![
            [h * 0.9, self.tail],
            [stem, (self.tail * 0.5).min(self.hub.max(1.0))],
            [stem * 0.9, -self.from],
            [h, -self.from - self.width * 0.9],
            end,
        ]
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

    /// Height of the flanks at `(x, y)`.
    fn flank(&self, x: f32, y: f32) -> f32 {
        THICK + self.ridge * (1.0 - x.abs() / self.half(y)).max(0.0)
    }

    /// The hand's parts, its base `z` px over the dial.
    pub fn parts(&self, name: &str, z: f32) -> Result<Vec<Part>> {
        let fault = |why: &str| Err(tool_err("hand", format!("{name}: {why}")));
        if self.tip <= self.from + self.width || self.width <= 0.0 {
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
        let roll = (self.width * 0.08).min(0.6);
        let field = |x: f32, y: f32| {
            let d = o.inner(x, y);
            slot.as_ref().map_or(d, |s| d.min(-s.inner(x, y)))
        };
        let paint = self.tip_colour;
        let (_, top, right, bottom) = o.bounds();
        let mut parts = Vec::new();
        // One body for each flank, so that the ridge between them stays crisp.
        for (side, s) in [("right", 1.0_f32), ("left", -1.0)] {
            let bounds = if s > 0.0 {
                [-step, top - step, right + step, bottom + step]
            } else {
                [-(right / step).ceil() * step - step, top - step, step, bottom + step]
            };
            let m = cast(
                bounds,
                step,
                Some((0.0, 2)),
                |x, y| field(x, y).min(s * x),
                |x, y, _| self.flank(x, y) - roll + round_over(field(x, y).max(0.0), roll),
                |_, y, _| u8::from(paint.is_some_and(|(from, _)| -y > from)),
            );
            let tip = paint.map_or_else(
                || self.metal.clone(),
                |(_, c)| mat::enamel(c).named(&format!("{name}_tip_paint")),
            );
            parts.push(Part::mesh(
                &format!("{name}_{side}"),
                [0.0, 0.0],
                z,
                m,
                vec![self.metal.clone(), tip, self.metal.clone()],
            ));
        }
        if let (Some(s), Some(fill), Some([_, _, w])) = (&slot, &self.inlay, self.slot) {
            let (x0, y0, x1, y1) = s.bounds();
            let m = cast(
                [x0 - step, y0 - step, x1 + step, y1 + step],
                step,
                Some((0.0, 0)),
                |x, y| s.inner(x, y) - 0.12,
                |_, y, d| self.flank(0.5 * w, y) - 0.7 + 0.5 * round_over(d, 0.8),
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
        s.rig = Rig::hero(span, first).surround(span).at(0.0, 0.5 * (down - up), 0.0);
        s.rig.exposure = -3.0;
        s.swing = rest.to_vec();
        s.passes = Passes {
            swing: !rest.is_empty(),
            ..Passes::BEAUTY
        };
        s.parts = self.parts(name, 2.0)?;
        Ok(s)
    }
}

/// `n` light azimuths all round, starting at the rest key.
#[must_use]
pub fn all_round(n: usize) -> Vec<f32> {
    let n = n.max(1);
    (0..n)
        .map(|k| super::rig::SWING[0] + 360.0 * k as f32 / n as f32)
        .collect()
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
    use super::super::geom::Mesh;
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
    }

    #[test]
    fn the_two_flanks_meet_in_a_crisp_ridge_that_leans_both_ways() {
        let h = HandSpec::new(180.0, 9.0, mat::machined_alu());
        let parts = h.parts("needle", 2.0).unwrap();
        let (right, left) = (mesh(&parts[0]), mesh(&parts[1]));
        for (m, s) in [(right, 1.0), (left, -1.0)] {
            assert!(m.verts.iter().all(|v| v[0] * s >= -1e-4), "a flank stays on its side");
            assert!(m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()));
            let ridge: Vec<f32> = m
                .verts
                .iter()
                .filter(|v| v[0].abs() < 1e-4 && v[1] < -2.0 && v[1] > -170.0 && v[2] > 0.0)
                .map(|v| v[2])
                .collect();
            assert!(ridge.len() > 100);
            assert!(ridge.iter().all(|z| (z - THICK - h.ridge).abs() < 1e-3), "{ridge:?}");
        }
        // Half way out, half the height is gone.
        let mid = 0.5 * h.half(-60.0);
        assert!((h.flank(mid, -60.0) - THICK - 0.5 * h.ridge).abs() < 1e-3);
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
        assert_eq!(filled.len(), 4, "two flanks, the inlay and the cap");
        assert!(covers(&filled[2], 0.3, -120.0) && !covers(&filled[0], 0.3, -120.0));
        assert!(covers(&filled[0], 0.3, -170.0), "metal past the slot");
        h.inlay = None;
        assert_eq!(h.parts("hour", 2.0).unwrap().len(), 3);
        h.slot = Some([90.0, 190.0, 4.0]);
        assert!(h.parts("hour", 2.0).is_err(), "no metal left beside it at the tip");
        // The painted tip starts where it says.
        let m = mesh(&filled[0]);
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
