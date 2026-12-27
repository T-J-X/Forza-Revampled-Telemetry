//! The studio round the dash's look-dev and its still parts: soft lights built as emissive sheets,
//! and lamps for the lights that would stand in the camera's way. Its axes are the rail's: X to the
//! right, Y along the rail's normal, Z toward the viewer along its top face.
use super::liquid::{smooth, EL_DEG};
use crate::hero::geom::Mesh;
use crate::hero::mat;
use crate::hero::part::Part;
use crate::hero::rig::Light;
use serde::Deserialize;

/// The key's colour: a cool daylight.
pub const KEY: [f32; 3] = [0.88, 0.915, 1.0];
/// Steps of a panel's glow and the power they are spaced by.
pub const GLOW: (usize, i32) = (48, 1);

/// One soft light of the studio as the liquid mirrors it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Panel {
    /// Direction of its centre (degrees): `az` 0 toward the viewer and 90 to the right, `el` above
    /// the rail.
    pub az: f64,
    pub el: f64,
    /// Half width and half height (degrees), and its turn about its own centre.
    pub hw: f64,
    pub hh: f64,
    pub roll: f64,
    /// Colour (linear) and radiance at the centre.
    pub col: [f32; 3],
    pub level: f64,
    /// Share of the half size over which the edge fades, and how much darker the corners are.
    pub soft: f64,
    pub fall: f64,
    /// How the light falls from its core across and along the panel: 0 is even, 1 fades to
    /// nothing at the edge, more makes a smaller core.
    pub fade: [f64; 2],
    /// Where that core sits across and along the panel, each −1..1.
    pub skew: [f64; 2],
    /// Distance from the crown's centre (px) instead of the studio's: a near panel makes the
    /// highlights change their width along the rail.
    pub reach: Option<f64>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            az: 0.0,
            el: 45.0,
            hw: 20.0,
            hh: 20.0,
            roll: 0.0,
            col: [1.0, 1.0, 1.0],
            level: 1.0,
            soft: 0.0,
            fall: 0.0,
            fade: [0.0, 0.0],
            skew: [0.0, 0.0],
            reach: None,
        }
    }
}

impl Panel {
    /// Share of the centre's light at (`u`, `v`), each −1..1.
    pub fn glow(&self, u: f64, v: f64) -> f64 {
        let edge = |x: f64| {
            if self.soft > 0.0 {
                1.0 - smooth(1.0 - self.soft, 1.0, x.abs())
            } else {
                1.0
            }
        };
        let fade = |x: f64, k: usize| {
            let core = self.skew[k].clamp(-0.99, 0.99);
            let t = if x > core {
                (x - core) / (1.0 - core)
            } else {
                (core - x) / (1.0 + core)
            };
            (1.0 - t * t).max(0.0).powf(self.fade[k])
        };
        let corner = (1.0 - self.fall * (u * u + v * v) * 0.5).max(0.0);
        edge(u) * edge(v) * corner * fade(u, 0) * fade(v, 1)
    }

    /// The studio direction of (`u`, `v`), not normalised.
    fn toward(&self, u: f64, v: f64, turn: f64) -> [f64; 3] {
        let (sa, ca) = (self.az + turn).to_radians().sin_cos();
        let (se, ce) = self.el.to_radians().sin_cos();
        let (sr, cr) = self.roll.to_radians().sin_cos();
        let (tu, tv) = (self.hw.to_radians().tan() * u, self.hh.to_radians().tan() * v);
        let (x, y) = (tu * cr - tv * sr, tu * sr + tv * cr);
        [
            sa * ce + x * ca - y * sa * se,
            se + y * ce,
            ca * ce - x * sa - y * ca * se,
        ]
    }
}

/// A near, even softbox aimed at the rig's target. It is a lamp and not a sheet, because it hangs
/// where the camera would see it, and only a lamp is hidden from the camera. By default it is the
/// light that travels with the reading: straight in front of the crown's live end, so near that
/// only the last spikes catch it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Lead {
    /// Direction (degrees, as a [`Panel`]'s), half width and half height (degrees), distance (px).
    pub az: f64,
    pub el: f64,
    pub hw: f64,
    pub hh: f64,
    pub reach: f64,
    /// Colour (linear) and radiance.
    pub col: [f32; 3],
    pub level: f64,
}

impl Default for Lead {
    fn default() -> Self {
        Self {
            az: 0.0,
            el: 33.0,
            hw: 13.0,
            hh: 14.0,
            reach: 205.0,
            col: KEY,
            level: 9.0,
        }
    }
}

impl Lead {
    /// As a lamp of the hero library, turned by `turn` degrees about the rail's normal.
    pub fn lamp(&self, name: &'static str, gain: f64, turn: f64) -> Light {
        let [w, h] = [self.hw, self.hh].map(|a| 2.0 * a.to_radians().tan());
        let (up, out) = self.el.to_radians().sin_cos();
        let (sa, ca) = (self.az + turn).to_radians().sin_cos();
        let [x, y, z] = to_screen([sa * out, up, ca * out]);
        Light {
            name,
            az: y.atan2(x).to_degrees() as f32,
            el: z.asin().to_degrees() as f32,
            dist: self.reach as f32,
            size: [w, h].map(|side| (side * self.reach) as f32),
            // Cycles gives an area lamp the radiance energy / (4 x area), and the library's energy
            // is 10 x power x distance².
            power: (0.4 * w * h * self.level * gain) as f32,
            color: self.col,
            strip: false,
            fixed: false,
        }
    }
}

/// A studio direction in the hero library's axes: x right, y down the screen, z to the viewer.
pub fn to_screen([x, y, z]: [f64; 3]) -> [f64; 3] {
    let (se, ce) = EL_DEG.to_radians().sin_cos();
    [x, z * se - y * ce, y * se + z * ce]
}

/// The point `reach` px from `at` in studio direction `dir`.
pub fn beyond(at: [f64; 3], dir: [f64; 3], reach: f64) -> [f32; 3] {
    let v = to_screen(dir);
    [0, 1, 2].map(|i| (at[i] + v[i] * reach) as f32)
}

/// An emissive sheet of `n` cells: `at` places a corner and `glow` is a cell's share of `level`,
/// both over 0..1, in `steps` spaced by the power `curve`. Dark cells are left out.
pub fn sheet(
    name: &str,
    n: [usize; 2],
    (col, level): ([f32; 3], f64),
    (steps, curve): (usize, i32),
    at: impl Fn(f64, f64) -> [f32; 3],
    glow: impl Fn(f64, f64) -> f64,
) -> Part {
    let mut m = Mesh::default();
    let share = |i: f64, k: usize| i / n[k] as f64;
    for j in 0..=n[1] {
        for i in 0..=n[0] {
            m.verts.push(at(share(i as f64, 0), share(j as f64, 1)));
        }
    }
    let row = n[0] as u32 + 1;
    for j in 0..n[1] {
        for i in 0..n[0] {
            let g = glow(share(i as f64 + 0.5, 0), share(j as f64 + 0.5, 1)).clamp(0.0, 1.0);
            let step = (g.powf(1.0 / f64::from(curve)) * steps as f64).round() as u8;
            if step == 0 {
                continue;
            }
            let a = j as u32 * row + i as u32;
            m.faces.push(vec![a, a + 1, a + 1 + row, a + row]);
            m.mats.push(step - 1);
        }
    }
    let mats = (1..=steps)
        .map(|k| {
            let share = (k as f64 / steps as f64).powi(curve);
            mat::emissive(col, (level * share) as f32).named(&format!("cmv_{name}_{k}"))
        })
        .collect();
    Part::mesh(name, [0.0, 0.0], 0.0, m, mats)
}

/// A panel seen from `at` and turned by `turn` degrees about the rail's normal; `gain` scales its
/// light, and it stands `reach` px away unless it names its own distance.
pub fn panel_part(name: &str, p: &Panel, (gain, reach): (f64, f64), at: [f64; 3], turn: f64) -> Part {
    let uv = |t: f64| t * 2.0 - 1.0;
    sheet(
        name,
        [64, 64],
        (p.col, p.level * gain),
        GLOW,
        |a, b| beyond(at, p.toward(uv(a), uv(b), turn), p.reach.unwrap_or(reach)),
        |a, b| p.glow(uv(a), uv(b)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::frame::PX;

    #[test]
    fn a_lamp_has_the_radiance_and_the_place_it_names() {
        let lead = Lead::default();
        let lamp = lead.lamp("lead", 1.0, 0.0);
        let ([x, y, z], energy) = lamp.place();
        let area = lamp.size[0] * PX * lamp.size[1] * PX;
        assert!((f64::from(energy / (4.0 * area)) - lead.level).abs() < 1e-3);
        // Straight in front and above: Blender's y runs up the screen.
        assert!(x.abs() < 1e-4 && y > 0.0 && z > y, "{x} {y} {z}");
        let far = (x * x + y * y + z * z).sqrt();
        assert!((f64::from(far / PX) - lead.reach).abs() < 0.1);
        // Behind and to the left, then turned straight behind.
        let back = Lead {
            az: -160.0,
            el: 10.0,
            ..lead
        };
        let ([x, _, z], _) = back.lamp("near_0", 1.0, 0.0).place();
        assert!(x < -0.1 && z < 0.0, "{x} {z}");
        let ([x, _, _], _) = back.lamp("near_0", 1.0, -20.0).place();
        assert!(x.abs() < 1e-3, "{x}");
    }

    #[test]
    fn a_panel_fades_from_its_core() {
        let p = Panel {
            fade: [1.0, 1.0],
            ..Panel::default()
        };
        assert!((p.glow(0.0, 0.0) - 1.0).abs() < 1e-9);
        assert!(p.glow(0.5, 0.0) < 0.8 && p.glow(0.99, 0.0) < 0.05);
        assert!((Panel::default().glow(0.99, 0.99) - 1.0).abs() < 1e-9);
    }
}
