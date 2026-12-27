//! Lenses, lamp caps and stones, and the light they throw on the metal round them.
//!
//! A lens is a body of glass that swells out of a machined opening ([`super::edge`]). Unlit it is
//! dark, clearly darker than its metal (about 0.016 linear on a real cluster), with one soft
//! highlight and a thin catch at the rim that walks round with the key. A flat disc in the metal's
//! own tone reads as a sticker, and two strip lights crossing in every lens read as CG (Asset
//! check, FaradayMandala v18 and v19).
//!
//! Light adds up, so a lit lens is the unlit plate plus one light layer: the lens itself and what it
//! throws on its seat, in neutral white, at every light angle. The kit tints it and sets how bright
//! it is. Lamps that switch on their own go into groups, three to a pass ([`channel`],
//! [`crate::img::split_groups`]).
use super::edge::{EdgeSpec, Plate};
use super::frame::Frame;
use super::geom::{cast, on_border, Mesh, Outline};
use super::mat::{self, metal, Mat};
use super::part::Part;
use super::rig::{Rig, SWING};
use super::Scene;
use crate::error::{tool_err, Result};
use crate::paths::Paths;
use serde_json::json;
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};

/// The dark joint between a lens and its seat (px).
const JOINT: f32 = 0.5;
/// How far the reflector and the joint reach down under the lens's border (px).
const WELL: f32 = 3.0;
/// The lamp's brightness at the rim of a lit lens; its middle is 2.2 times that, so just white.
const RIM_LIGHT: f32 = 0.45;
/// How much brighter than white the bare die behind a clear lens burns.
const DIE_LIGHT: f32 = 4.0;

/// The shape of a lens's opening, in local px round its own centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Form {
    /// A round lens of this radius.
    Round(f32),
    /// A bar or a pill.
    Rect {
        /// Width.
        w: f32,
        /// Height.
        h: f32,
        /// Corner radius.
        corner: f32,
    },
    /// A hexagon with a flat top, this far from the middle to a corner.
    Hex(f32),
    /// A drop with its point up.
    Drop {
        /// Radius of the round end.
        r: f32,
        /// From the middle of the round end to the tip.
        len: f32,
    },
}

impl Form {
    /// The outline, `grow` px outside the opening (negative: inside it).
    #[must_use]
    pub fn outline(&self, grow: f32) -> Outline {
        match *self {
            Self::Round(r) => circle((r + grow).max(0.1)),
            Self::Rect { w, h, corner } => {
                Outline::rrect(0.0, 0.0, w + 2.0 * grow, h + 2.0 * grow, (corner + grow).max(0.1), 16)
            }
            Self::Hex(r) => {
                let far = r + grow / (PI / 6.0).cos();
                let corners: Vec<[f32; 2]> = (0..6)
                    .map(|k| {
                        let a = k as f32 * PI / 3.0;
                        [far * a.cos(), far * a.sin()]
                    })
                    .collect();
                Outline::rounded(&corners, (r * 0.12 + grow).max(0.1))
            }
            Self::Drop { r, len } => {
                // The round end and a small round tip, and the two lines that touch both.
                let tip = r * 0.16;
                let far = (len - tip).max(r);
                let lean = ((r - tip) / far).clamp(-1.0, 1.0).asin();
                let arc = |radius: f32, y: f32, from: f32, to: f32| {
                    (0..=48).map(move |k| {
                        let a = from + (to - from) * k as f32 / 48.0;
                        [radius * a.cos(), y + radius * a.sin()]
                    })
                };
                Outline::closed(
                    arc((r + grow).max(0.1), 0.0, -lean, PI + lean)
                        .chain(arc((tip + grow).max(0.05), -far, PI + lean, TAU - lean))
                        .collect(),
                )
            }
        }
    }
}

fn circle(r: f32) -> Outline {
    Outline::closed(
        (0..180)
            .map(|k| {
                let a = TAU * k as f32 / 180.0;
                [r * a.cos(), r * a.sin()]
            })
            .collect(),
    )
}

/// What the lens is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glass {
    /// Smoked acrylic over a lamp: near black until it is lit. Most tell-tales and shift lights.
    Smoked,
    /// Clear resin over a die in a polished reflector.
    Clear,
    /// A polished stone (ruby, sapphire) of this linear colour.
    Stone([f32; 3]),
}

/// A lens, its glass and its seat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LensSpec {
    /// The opening it stands in.
    pub form: Form,
    /// Its glass.
    pub glass: Glass,
    /// How far it swells over its border (px). At 0.3 of the radius the rim catches the studio.
    pub dome: f32,
    /// The machined edge round the opening.
    pub seat: EdgeSpec,
}

/// Unlit.
pub const OFF: [f32; 3] = [0.0; 3];
/// A lamp on its own: neutral white, tinted by the kit.
pub const WHITE: [f32; 3] = [1.0; 3];

/// The light of lamp group `group` in light pass `pass`: groups 0 to 2 are the red, green and blue of
/// pass 0, groups 3 to 5 of pass 1, and so on. Dark in every other pass.
#[must_use]
pub fn channel(group: usize, pass: usize) -> [f32; 3] {
    let mut c = OFF;
    if group / 3 == pass {
        c[group % 3] = 1.0;
    }
    c
}

impl LensSpec {
    /// A lens of `form` and `glass` with a dome of 0.3 of its half width and a seat of 0.4 of it (at
    /// most 10 px).
    #[must_use]
    pub fn new(form: Form, glass: Glass) -> Self {
        let half = half_width(&form.outline(0.0));
        Self {
            form,
            glass,
            dome: half * 0.3,
            seat: EdgeSpec::opening((half * 0.4).min(10.0)),
        }
    }

    /// With another dome.
    #[must_use]
    pub fn dome(mut self, px: f32) -> Self {
        self.dome = px;
        self
    }

    /// With another seat.
    #[must_use]
    pub fn seat(mut self, seat: EdgeSpec) -> Self {
        self.seat = seat;
        self
    }

    /// The opening to cut for this lens at `at`: `plate.opening(lens.hole(at), lens.seat)`.
    #[must_use]
    pub fn hole(&self, at: [f32; 2]) -> Outline {
        let mut o = self.form.outline(0.0);
        for p in &mut o.points {
            *p = [p[0] + at[0], p[1] + at[1]];
        }
        o
    }

    /// The parts that stand in the opening at `at` of a plate whose face is at height `top`: the
    /// glass, the dark joint round it and, behind clear glass, the reflector and the die. `light` is
    /// [`OFF`], [`WHITE`] or a group's [`channel`].
    #[must_use]
    pub fn parts(&self, name: &str, at: [f32; 2], top: f32, light: [f32; 3]) -> Vec<Part> {
        let border = top + self.seat.height(0.0) - 0.2;
        let o = self.form.outline(-JOINT);
        let half = half_width(&o);
        let step = (half / 24.0).clamp(0.2, 1.0);
        let film = Film::over(&o, step);
        let body = |bottom: f32, swell: f32| -> Mesh {
            cast(
                film.bounds,
                step,
                Some((bottom, 0)),
                |x, y| o.inner(x, y),
                |x, y, d| border + if d > 0.0 { swell * film.at(x, y) } else { 0.0 },
                |_, _, _| 0,
            )
        };
        let lit = light.iter().any(|v| *v > 0.0);
        // How far a clear lens's bowl reaches down. The joint lies under all of the lens: right below the
        // border it would cover the bowl and the die.
        let deep = if self.glass == Glass::Clear {
            (half * 0.55).max(WELL)
        } else {
            0.0
        };
        let mut parts = vec![Part::extrude(
            &format!("{name}_joint"),
            self.hole(at),
            border - WELL.max(2.0 * deep + 0.7) - 1.0,
            1.0,
            0.0,
            mat::matte([0.002, 0.002, 0.002]).named("lens_joint"),
        )];
        if self.glass == Glass::Clear {
            parts.push(Part::mesh(
                &format!("{name}_reflector"),
                at,
                -deep,
                body(border - deep - 0.5, -deep),
                vec![mat::polished(metal::CHROME).rough(0.12).named("lens_reflector")],
            ));
            let die = if lit {
                mat::emissive(light, DIE_LIGHT).named(&lit_name("lens_die", light, 0.0))
            } else {
                mat::matte([0.05, 0.047, 0.036]).named("lens_die")
            };
            parts.push(Part::face(
                &format!("{name}_die"),
                at,
                border - 2.0 * deep + 0.3,
                half * 0.24,
                die,
            ));
            parts.push(Part::mesh(
                name,
                at,
                0.0,
                body(border - 0.4, self.dome),
                vec![mat::glass([1.0; 3]).named("lens_clear")],
            ));
            return parts;
        }
        let (x0, y0, x1, y1) = o.bounds();
        // The hot middle of a round lens; along a bar the light is even.
        let reach = 0.5 * (x1 - x0).hypot(y1 - y0) / 2.0_f32.sqrt();
        let glass = match self.glass {
            _ if lit => mat::led_cap(OFF, RIM_LIGHT)
                .set("emit", json!(light))
                .set("radius", reach)
                .named(&lit_name("lens_lit", light, reach)),
            Glass::Stone(c) => mat::jewel(c, 0.0, reach).named(&lit_name("lens_stone", c, 0.0)),
            _ => Mat::new("dielectric", "lens_smoked")
                .color([0.012, 0.013, 0.015])
                .rough(0.4)
                .set("coat", 1.0)
                .set("coat_rough", 0.1),
        };
        parts.push(Part::mesh(name, at, 0.0, body(border - WELL, self.dome), vec![glass]));
        parts
    }

    /// The lens in a collar of its own, `rim` px of metal round the seat, seen square on at 2x: a lamp
    /// that is not part of a plate. `mats` as in [`Part::machined`]. Its span shows the light on the
    /// collar too.
    pub fn scene(&self, name: &str, rim: f32, mats: [Mat; 5], light: [f32; 3]) -> Result<Scene> {
        let edge = self.seat.width + rim;
        if rim < 1.0 {
            return Err(tool_err(
                "lens",
                format!("{name}: a collar of {rim} px is too thin, take 1 px or more"),
            ));
        }
        let border = EdgeSpec::rolled((rim * 0.5).min(4.0));
        let outer = self.form.outline(edge);
        let (x0, y0, x1, y1) = outer.bounds();
        let span = (x1 - x0).max(y1 - y0) + 4.0;
        let thick = (self.seat.roll + self.seat.wall).max(border.roll) + 2.0;
        let plate = Plate::new(outer, thick)
            .border(border)
            .opening(self.hole([0.0, 0.0]), self.seat)
            .crowned(0.0, 0.0);
        let at = [0.5 * (x0 + x1), 0.5 * (y0 + y1)];
        let mut s = Scene::new(name, Frame::square(at[0], at[1], span).scaled(2.0));
        s.passes = super::Passes {
            swing: true,
            ..super::Passes::BEAUTY
        };
        s.rig = Rig::hero(span, SWING[0]).surround(span).at(at[0], at[1], 0.0);
        s.rig.exposure = -4.5;
        s.add(Part::machined(&format!("{name}_collar"), 0.0, &plate, &mats)?);
        for p in self.parts(name, [0.0, 0.0], thick, light) {
            s.add(p);
        }
        Ok(s)
    }
}

/// Px from the border to the middle of the widest place.
fn half_width(o: &Outline) -> f32 {
    let (x0, y0, x1, y1) = o.bounds();
    let mut best = 0.0_f32;
    for i in 1..32 {
        for j in 1..32 {
            let (u, v) = (i as f32 / 32.0, j as f32 / 32.0);
            best = best.max(o.inner(x0 + (x1 - x0) * u, y0 + (y1 - y0) * v));
        }
    }
    best.max(0.1)
}

/// A name per colour and size: a scene keeps only one material of each name.
fn lit_name(base: &str, c: [f32; 3], r: f32) -> String {
    let b = c.map(|v| (v * 255.0).round() as i32);
    format!("{base}_{}_{}_{}_{}", b[0], b[1], b[2], (r * 10.0).round() as i32)
}

/// A soap film blown out over an outline: 0 at the border, 1 at the top. It is what a moulded lens
/// swells to, and it has no crease anywhere for a mirror coat to show, unlike a height taken from the
/// distance to the border.
struct Film {
    bounds: [f32; 4],
    step: f32,
    nx: usize,
    h: Vec<f32>,
}

impl Film {
    fn over(o: &Outline, step: f32) -> Self {
        let (x0, y0, x1, y1) = o.bounds();
        let bounds = [x0 - step, y0 - step, x1 + step, y1 + step];
        let nx = ((bounds[2] - bounds[0]) / step).ceil() as usize + 1;
        let ny = ((bounds[3] - bounds[1]) / step).ceil() as usize + 1;
        let d: Vec<f32> = (0..nx * ny)
            .map(|k| {
                let (x, y) = (bounds[0] + (k % nx) as f32 * step, bounds[1] + (k / nx) as f32 * step);
                on_border(o.inner(x, y), step)
            })
            .collect();
        // Per inside node its four neighbours: which one, and how far off, or the border before it.
        let mut nodes: Vec<(usize, [usize; 4], [f32; 4])> = Vec::new();
        for (k, &here) in d.iter().enumerate() {
            let (i, j) = (k % nx, k / nx);
            if here > 0.0 && i > 0 && j > 0 && i + 1 < nx && j + 1 < ny {
                let near = [k - 1, k + 1, k - nx, k + nx];
                let far = near.map(|n| {
                    if d[n] > 0.0 {
                        1.0
                    } else {
                        (here / (here - d[n])).max(1e-4)
                    }
                });
                nodes.push((k, near, far));
            }
        }
        let mut h = vec![0.0_f32; nx * ny];
        let across = (x1 - x0).min(y1 - y0) / step;
        let over = 2.0 / (1.0 + (PI / across.max(4.0)).sin());
        for _ in 0..4000 {
            let (mut most, mut top) = (0.0_f32, 0.0_f32);
            for (k, near, far) in &nodes {
                let v = [0, 1, 2, 3].map(|q| if d[near[q]] > 0.0 { h[near[q]] } else { 0.0 });
                let (a, b) = (2.0 / (far[0] + far[1]), 2.0 / (far[2] + far[3]));
                let sum = a * (v[0] / far[0] + v[1] / far[1]) + b * (v[2] / far[2] + v[3] / far[3]) + 1.0;
                let new = sum / (2.0 / (far[0] * far[1]) + 2.0 / (far[2] * far[3]));
                let old = h[*k];
                h[*k] = old + over * (new - old);
                most = most.max((h[*k] - old).abs());
                top = top.max(h[*k]);
            }
            if most <= top * 1e-6 {
                break;
            }
        }
        let top = h.iter().copied().fold(1e-6_f32, f32::max);
        for v in &mut h {
            *v /= top;
        }
        Self { bounds, step, nx, h }
    }

    /// The film at a grid node.
    fn at(&self, x: f32, y: f32) -> f32 {
        let i = ((x - self.bounds[0]) / self.step).round().max(0.0) as usize;
        let j = ((y - self.bounds[1]) / self.step).round().max(0.0) as usize;
        self.h.get(j * self.nx + i).copied().unwrap_or(0.0)
    }
}

/// Where a lens set landed.
#[derive(Debug, Clone, PartialEq)]
pub struct LensSet {
    /// The unlit lens at the rest key and the two swing keys (masters: cap and dither them before
    /// they ship).
    pub off: Vec<PathBuf>,
    /// The lit lens and its light on the collar, neutral white on black, to add on top of any of
    /// them.
    pub light: PathBuf,
}

/// Renders a free-standing lens ([`LensSpec::scene`]) into `out`: the unlit states and the light.
pub fn lens_set(paths: &Paths, out: &Path, name: &str, spec: &LensSpec, rim: f32, mats: [Mat; 5]) -> Result<LensSet> {
    let off = spec
        .scene(name, rim, mats.clone(), OFF)?
        .render(paths, &out.join("off"))?;
    let light = spec
        .scene(name, rim, mats, WHITE)?
        .light_pass()
        .render(paths, &out.join("light"))?
        .emission
        .ok_or_else(|| tool_err("lens", format!("{name}: the light pass is missing")))?;
    Ok(LensSet { off: off.beauty, light })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORMS: [Form; 4] = [
        Form::Round(20.0),
        Form::Rect {
            w: 90.0,
            h: 22.0,
            corner: 8.0,
        },
        Form::Hex(24.0),
        Form::Drop { r: 18.0, len: 40.0 },
    ];

    fn metals() -> [Mat; 5] {
        let m = mat::machined_alu();
        [m.clone(), m.clone(), m.clone(), m.clone(), m]
    }

    #[test]
    fn every_form_grows_by_the_same_width_all_round() {
        for f in FORMS {
            let (o, big) = (f.outline(0.0), f.outline(6.0));
            assert!(o.area() > 100.0, "{f:?}");
            for p in &o.points {
                let d = big.inner(p[0], p[1]);
                assert!((d - 6.0).abs() < 0.06, "{f:?} at {p:?}: {d}");
            }
        }
        let (_, top, _, bottom) = FORMS[3].outline(0.0).bounds();
        assert!(
            (top + 40.0).abs() < 0.05 && (bottom - 18.0).abs() < 0.05,
            "the point is up: {top} {bottom}"
        );
    }

    #[test]
    fn the_glass_swells_like_a_film_without_a_crease() {
        let r = 20.0;
        let film = Film::over(&circle(r), 0.5);
        for k in 0..36 {
            let (x, y) = (film.bounds[0] + k as f32 * 0.5, film.bounds[1] + 40.0 * 0.5);
            let q = x.hypot(y) / r;
            if q < 1.0 {
                assert!((film.at(x, y) - (1.0 - q * q)).abs() < 0.004, "{q}: {}", film.at(x, y));
            }
        }
        // Along a bar's corner the slope changes evenly: nowhere more than a few times the average.
        let o = FORMS[1].outline(-JOINT);
        let film = Film::over(&o, 0.45);
        let at = |i: usize, j: usize| film.h[j * film.nx + i];
        let (mut most, mut sum, mut n) = (0.0_f32, 0.0, 0);
        for j in 2..film.h.len() / film.nx - 2 {
            for i in 2..film.nx - 2 {
                if (-2..=2).all(|s: i32| at((i as i32 + s) as usize, j) > 0.0) {
                    let bend = (at(i + 1, j) - 2.0 * at(i, j) + at(i - 1, j)).abs();
                    most = most.max(bend);
                    sum += bend;
                    n += 1;
                }
            }
        }
        assert!(n > 5000 && most < 0.006, "{most} against {}", sum / n as f32);
    }

    #[test]
    fn the_joint_of_a_clear_lens_lies_under_its_die() {
        for f in FORMS {
            let parts = LensSpec::new(f, Glass::Clear).parts("lamp", [0.0, 0.0], 20.0, WHITE);
            assert_eq!(parts.len(), 4, "{f:?}: joint, reflector, die, glass");
            let die = parts[2].top();
            assert!(
                parts[0].top() < die,
                "{f:?}: the joint at {} covers the die at {die}",
                parts[0].top()
            );
        }
    }

    #[test]
    fn a_lens_stands_in_its_seat_with_a_dark_joint() {
        for f in FORMS {
            let l = LensSpec::new(f, Glass::Smoked);
            let at = [300.0, -40.0];
            let parts = l.parts("lamp", at, 20.0, OFF);
            assert_eq!(parts.len(), 2, "{f:?}");
            let hole = l.hole([0.0, 0.0]);
            let super::super::part::Shape::Mesh(m) = &parts[1].shape else {
                unreachable!("the glass is a mesh")
            };
            assert_eq!(parts[1].at, at);
            let edge = m.verts.iter().map(|v| hole.inner(v[0], v[1])).fold(f32::MAX, f32::min);
            assert!((edge - JOINT).abs() < 0.05, "{f:?}: the joint is {edge} px");
            let top = m.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
            let border = 20.0 + l.seat.height(0.0) - 0.2;
            assert!((top - border - l.dome).abs() < 0.02, "{f:?}: {top}");
            assert!(
                top > 20.0 + l.seat.height(0.15 * l.seat.width),
                "it stands over the land"
            );
            assert!(m.faces.len() < 30_000, "{f:?}: {} faces", m.faces.len());
        }
    }

    #[test]
    fn each_group_has_a_channel_of_its_own_and_a_material_of_its_own() {
        assert_eq!(channel(4, 1), [0.0, 1.0, 0.0]);
        assert_eq!(channel(4, 0), OFF);
        for glass in [Glass::Smoked, Glass::Clear, Glass::Stone([0.5, 0.02, 0.03])] {
            let l = LensSpec::new(FORMS[0], glass);
            let mut names = std::collections::BTreeSet::new();
            for g in 0..3 {
                let parts = l.parts("lamp", [0.0, 0.0], 20.0, channel(g, 0));
                let lit: Vec<&Mat> = parts
                    .iter()
                    .flat_map(|p| &p.mats)
                    .filter(|m| m.v.get("emit_strength").and_then(serde_json::Value::as_f64) > Some(0.0))
                    .collect();
                assert_eq!(lit.len(), 1, "{glass:?}");
                names.insert(lit[0].name().to_owned());
            }
            assert_eq!(names.len(), 3, "{glass:?}: {names:?}");
            let dark = l.parts("lamp", [0.0, 0.0], 20.0, OFF);
            let glows = |m: &Mat| m.v.get("emit_strength").and_then(serde_json::Value::as_f64) > Some(0.0);
            assert!(!dark.iter().flat_map(|p| &p.mats).any(glows), "{glass:?} is dark");
        }
    }

    #[test]
    fn a_free_lens_has_a_collar_and_a_light_pass() {
        let l = LensSpec::new(FORMS[0], Glass::Smoked);
        let s = l.scene("lamp", 6.0, metals(), OFF).unwrap();
        assert!(
            (s.frame.w - 2.0 * (20.0 + 8.0 + 6.0) - 4.0).abs() < 0.1,
            "{}",
            s.frame.w
        );
        assert_eq!((s.rigs().len(), s.passes.emission), (3, false));
        let light = l.scene("lamp", 6.0, metals(), WHITE).unwrap().light_pass();
        assert_eq!(
            (light.rigs().len(), light.passes.beauty, light.passes.emission),
            (1, false, true)
        );
        assert!(light.rig.exposure.abs() < 1e-6);
        assert!(l.scene("lamp", 0.2, metals(), OFF).is_err());
    }
}
