//! The look of DriftGlass's plates as numbers: the studio, the finishes, the exposure and the
//! ComfyUI prompts. [`Look::default`] is what ships.
//!
//! Tuning light is a dozen renders of a few seconds each, and a rebuild between them costs far
//! more than the render. So a JSON file named by `DRIFT_GLASS_LOOK` may override any of these
//! numbers. A run with that file is a trial: it writes to the scratch folder and never to
//! `assets/`.
use crate::error::{tool_err, Result};
use crate::hero::mat::Mat;
use crate::img::Img;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A long panel of light on the studio's ceiling. Its places are tangents off the vertical: 1 is
/// 45 degrees over, so a face tilted 15 degrees that way mirrors what lies at 0.58.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pane {
    /// Left and right border.
    pub x: [f32; 2],
    /// Upper and lower border.
    pub y: [f32; 2],
    /// How far the left border, the right one and the two short ones fade out.
    pub soft: [f32; 3],
    /// Radiance (1 = white paper in full light).
    pub light: f32,
    /// Linear tint.
    #[serde(default = "white")]
    pub tint: [f32; 3],
}

/// A band of light all round the car at one height. A shoulder mirrors it as one thin line from
/// nose to tail, whichever way the car stands.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    /// Height over the road, degrees.
    pub el: f32,
    /// From its lower border to its upper one, degrees.
    pub high: f32,
    /// How far its borders fade out, degrees.
    pub soft: f32,
    /// Screen azimuth where it is brightest, degrees clockwise from 3 o'clock.
    pub lead: f32,
    /// What is left of its light on the other side (0 to 1).
    pub back: f32,
    /// Radiance where it is brightest.
    pub light: f32,
    /// Linear tint.
    #[serde(default = "white")]
    pub tint: [f32; 3],
}

fn white() -> [f32; 3] {
    [1.0; 3]
}

/// The studio: everything the car can mirror. The screens mirror what stands 28 to 46 degrees high,
/// whichever way the car turns, so a bright lamp there lies as a white patch on the glass.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tent {
    /// Panels on the ceiling.
    pub panes: Vec<Pane>,
    /// Bands round the walls.
    pub bands: Vec<Band>,
    /// The air above the horizon: what the dark parts mirror.
    pub air: f32,
}

/// 0 well below the border, 1 well above it, over about `soft`.
fn border(x: f32, soft: f32) -> f32 {
    1.0 / (1.0 + (-4.0 * x / soft.max(1e-3)).clamp(-40.0, 40.0).exp())
}

impl Tent {
    /// Linear radiance from screen azimuth `az` and height `el` (degrees).
    #[must_use]
    pub fn at(&self, az: f32, el: f32) -> [f32; 3] {
        const AIR: [f32; 3] = [0.86, 0.93, 1.0];
        let (a, e) = (az.to_radians(), el.to_radians());
        let dir = [a.cos() * e.cos(), a.sin() * e.cos(), e.sin()];
        let mut out = AIR.map(|c| c * self.air * border(el, 14.0));
        let mut add = |light: f32, tint: [f32; 3]| {
            for (o, t) in out.iter_mut().zip(tint) {
                *o += light * t;
            }
        };
        if dir[2] > 0.02 {
            let (x, y) = (dir[0] / dir[2], dir[1] / dir[2]);
            for p in &self.panes {
                let across = border(x - p.x[0], p.soft[0]) * border(p.x[1] - x, p.soft[1]);
                let along = border(y - p.y[0], p.soft[2]) * border(p.y[1] - y, p.soft[2]);
                add(p.light * across * along, p.tint);
            }
        }
        for b in &self.bands {
            let round = 0.5 + 0.5 * (az - b.lead).to_radians().cos();
            let high = border(b.high * 0.5 - (el - b.el).abs(), b.soft);
            add(b.light * high * (b.back + (1.0 - b.back) * round), b.tint);
        }
        out
    }

    /// The studio as Blender takes it: a 360 degree picture `h` px high, and the radiance of its
    /// white. The middle of the picture is the right of the screen; it turns clockwise to the right.
    #[must_use]
    pub fn picture(&self, h: usize) -> (Img, f32) {
        let w = 2 * h;
        let step = 180.0 / h as f32;
        let mut im = Img::from_fn(w, h, 3, |x, y| {
            let [r, g, b] = self.at((x as f32 + 0.5) * step - 180.0, 90.0 - (y as f32 + 0.5) * step);
            [r, g, b, 1.0]
        });
        let top = im.data.iter().copied().fold(1e-6, f32::max);
        for v in &mut im.data {
            *v = crate::img::srgb_encode(*v / top);
        }
        (im, top)
    }
}

/// How a render becomes a runtime plate.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Develop {
    /// Exposure: linear scale on the light as it would be at 0 stops.
    pub expose: f32,
    /// Linear luminance where highlights start to roll off.
    pub knee: f32,
    /// The ceiling they never reach.
    pub cap: f32,
    /// Unsharp amount after the reduction, to pay back what a turned sprite's bilinear sampling
    /// softens.
    pub sharpen: f32,
}

impl Default for Develop {
    fn default() -> Self {
        Self {
            expose: 1.0,
            knee: 0.12,
            cap: 0.34,
            sharpen: 0.35,
        }
    }
}

/// One ComfyUI picture.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    /// Job and file name.
    pub name: String,
    /// Prompt.
    pub prompt: String,
    /// What it rejects.
    pub negative: String,
    /// Seed.
    pub seed: u64,
    /// A seamless tile (true) or a single subject on black.
    #[serde(default)]
    pub tile: bool,
}

/// Every number of the look.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    /// Render px per runtime px.
    pub scale: f32,
    /// Cycles samples.
    pub samples: u32,
    /// Yaw step between two of the car's light plates (degrees); the plates go all the way round.
    pub step: f32,
    /// Only these yaws (a trial's shortcut); empty = the whole circle.
    pub yaws: Vec<f32>,
    /// The studio.
    pub tent: Tent,
    /// The car's development.
    pub car: Develop,
    /// The front wheel's.
    pub wheel: Develop,
    /// The kerb's.
    pub kerb: Develop,
    /// The underglow's light on the car.
    pub ring: Develop,
    /// Extra or changed keys per material name.
    pub mats: BTreeMap<String, Map<String, Value>>,
    /// The carbon's flakes, unlit.
    pub flakes: PathBuf,
    /// The ComfyUI pictures.
    pub pictures: Vec<Picture>,
    /// A trial's own car, cast by the shape previewer.
    pub mesh: Option<PathBuf>,
    /// Parts of a trial's studio, each rendered by itself under its own name. Light adds up, so
    /// one run holds every mix of them.
    pub groups: BTreeMap<String, Tent>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            scale: 4.0,
            samples: 256,
            step: 15.0,
            yaws: Vec::new(),
            tent: Tent {
                panes: vec![
                    // The key: a crisp outer border, the inner one fades towards the roof's middle.
                    Pane {
                        x: [-0.62, -0.30],
                        y: [-3.0, 3.0],
                        soft: [0.03, 0.30, 2.2],
                        light: 3.8,
                        tint: [0.985, 0.993, 1.0],
                    },
                    // A narrower, cooler one on the other side.
                    Pane {
                        x: [0.36, 0.54],
                        y: [-3.0, 3.0],
                        soft: [0.12, 0.03, 2.2],
                        light: 1.7,
                        tint: [0.86, 0.93, 1.0],
                    },
                ],
                bands: vec![Band {
                    el: 20.0,
                    high: 4.0,
                    soft: 1.0,
                    lead: -135.0,
                    back: 0.4,
                    light: 12.0,
                    tint: [0.985, 0.993, 1.0],
                }],
                air: 0.05,
            },
            car: Develop::default(),
            wheel: Develop::default(),
            kerb: Develop::default(),
            ring: Develop {
                expose: 1.0,
                knee: 0.6,
                cap: 0.95,
                sharpen: 0.0,
            },
            mats: BTreeMap::new(),
            flakes: PathBuf::from(super::CARBON),
            pictures: super::pictures(),
            mesh: None,
            groups: BTreeMap::new(),
        }
    }
}

impl Look {
    /// This look in another studio.
    #[must_use]
    pub fn under(&self, tent: &Tent) -> Self {
        Self {
            tent: tent.clone(),
            groups: BTreeMap::new(),
            ..self.clone()
        }
    }

    /// The shipped look, or the trial `DRIFT_GLASS_LOOK` names. The flag says which.
    pub fn load() -> Result<(Self, bool)> {
        let Some(path) = std::env::var_os("DRIFT_GLASS_LOOK").map(PathBuf::from) else {
            return Ok((Self::default(), false));
        };
        let text = std::fs::read_to_string(&path).map_err(|e| crate::error::io_err(&path, e))?;
        let look =
            serde_json::from_str(&text).map_err(|e| tool_err("drift_glass", format!("{}: {e}", path.display())))?;
        Ok((look, true))
    }

    /// The car's yaw per light plate, degrees clockwise on screen.
    #[must_use]
    pub fn turns(&self) -> Vec<f32> {
        if !self.yaws.is_empty() {
            return self.yaws.clone();
        }
        let n = (360.0 / self.step.max(1.0)).round() as usize;
        (0..n).map(|i| i as f32 * 360.0 / n as f32).collect()
    }

    /// `m` with this look's changes to it.
    #[must_use]
    pub fn finish(&self, m: Mat) -> Mat {
        match self.mats.get(m.name()) {
            Some(keys) => keys.iter().fold(m.clone(), |m, (k, v)| m.set(k, v.clone())),
            None => m,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plates_go_all_the_way_round() {
        let look = Look::default();
        let turns = look.turns();
        assert_eq!(turns.len(), 24);
        assert!((turns[1] - look.step).abs() < 1e-4);
        assert!(turns.iter().all(|t| (0.0..360.0).contains(t)));
    }

    #[test]
    fn a_trial_overrides_only_what_it_names() {
        let look: Look = serde_json::from_str(r#"{"scale": 2, "mats": {"dg_paint": {"rough": 0.3}}}"#).unwrap();
        assert!((look.scale - 2.0).abs() < 1e-6);
        assert_eq!(look.tent, Look::default().tent);
        let m = look.finish(Mat::new("metal", "dg_paint").rough(0.4));
        assert_eq!(m.v.get("rough").and_then(Value::as_f64), Some(0.3));
        assert!(serde_json::from_str::<Look>(r#"{"scael": 2}"#).is_err());
    }

    #[test]
    fn a_group_brings_its_own_studio_and_nothing_else() {
        let text = r#"{"samples": 64, "groups": {"line": {"bands": [{"el": 20, "high": 4, "soft": 1, "lead": -135, "back": 0.4, "light": 12}]}}}"#;
        let look: Look = serde_json::from_str(text).unwrap();
        let one = look.under(&look.groups["line"]);
        assert_eq!((one.tent.bands.len(), one.tent.panes.len(), one.samples), (1, 0, 64));
        assert_eq!(one.tent.bands[0].tint, [1.0; 3]);
        assert!(one.tent.air == 0.0 && one.groups.is_empty());
        assert_eq!(one.car, look.car);
    }

    #[test]
    fn the_panes_hang_where_they_say() {
        let tent = Look::default().tent;
        let light = |az: f32, el: f32| tent.at(az, el).iter().sum::<f32>() / 3.0;
        // Left of the car a tangent of 0.46 is 65 degrees high: the middle of the key.
        assert!(light(180.0, 65.0) > 2.0);
        // The cool one is on the right and weaker, the vertical between them is dark.
        assert!(light(0.0, 65.0) > 0.8 && light(0.0, 65.0) < light(180.0, 65.0));
        assert!(light(0.0, 90.0) < 0.3, "{}", light(0.0, 90.0));
        // The band is brightest up on the left, and nothing shines from under the road.
        assert!(light(-135.0, 20.0) > 2.0 * light(45.0, 20.0));
        assert!(light(-135.0, -30.0) < 0.01);
    }

    #[test]
    fn no_screen_mirrors_a_white_patch() {
        let tent = Look::default().tent;
        for az in -180..180 {
            for el in 28..=46 {
                // The coat mirrors 4 percent; the highlights roll off from 0.12.
                let glass = 0.04 * tent.at(az as f32, el as f32)[1];
                assert!(glass < 0.15, "{glass} at {az}, {el}");
            }
        }
    }

    #[test]
    fn the_studios_picture_keeps_its_light() {
        let tent = Look::default().tent;
        let (im, top) = tent.picture(180);
        assert_eq!((im.w, im.h, im.c), (360, 180, 3));
        // The picture's middle is the right of the screen, its upper half the sky.
        for (az, el) in [(180.5_f32, 65.5_f32), (0.5, 65.5), (-134.5, 20.5), (90.5, -40.5)] {
            let x = ((az + 180.0).rem_euclid(360.0)) as usize;
            let y = (90.0 - el) as usize;
            let here = crate::img::srgb_decode(im.get(x, y, 0)) * top;
            let want = tent.at(az, el)[0];
            assert!(
                (here - want).abs() < 0.02 * want + 1e-3,
                "{here} for {want} at {az}, {el}"
            );
        }
    }
}
