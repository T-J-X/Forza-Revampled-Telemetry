//! The look of DriftGlass's plates as numbers: the studio, the finishes, the exposure and the
//! ComfyUI prompts. [`Look::default`] is what ships.
//!
//! Tuning light is a dozen renders of a few seconds each, and a rebuild between them costs far
//! more than the render. So a JSON file named by `DRIFT_GLASS_LOOK` may override any of these
//! numbers. A run with that file is a trial: it writes to the scratch folder and never to
//! `assets/`.
use crate::error::{tool_err, Result};
use crate::hero::mat::Mat;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// One softbox. Sizes and distance are shares of the frame's longer side.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamp {
    /// Screen azimuth, degrees clockwise from 3 o'clock.
    pub az: f32,
    /// Elevation above the road, degrees.
    pub el: f32,
    /// Distance.
    pub dist: f32,
    /// Width (along the horizon) and height.
    pub size: [f32; 2],
    /// Calibrated power (1 = full exposure on white).
    pub power: f32,
    /// Linear tint.
    #[serde(default = "white")]
    pub tint: [f32; 3],
}

fn white() -> [f32; 3] {
    [1.0; 3]
}

/// Some of a trial's lamps, rendered by themselves.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Group {
    /// The lamps; the first one leads the turn.
    pub lamps: Vec<Lamp>,
    /// Strength of the studio HDRI.
    pub hdri: f32,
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
            expose: 0.5,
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
    /// The studio. The first lamp is the key; the others keep their angle to it.
    pub lamps: Vec<Lamp>,
    /// Strength of the studio HDRI seen in curved parts.
    pub hdri: f32,
    /// The car's development.
    pub car: Develop,
    /// The front wheel's.
    pub wheel: Develop,
    /// The kerb's.
    pub kerb: Develop,
    /// Extra or changed keys per material name.
    pub mats: BTreeMap<String, Map<String, Value>>,
    /// The ComfyUI pictures.
    pub pictures: Vec<Picture>,
    /// A trial's own car, cast by the shape previewer.
    pub mesh: Option<PathBuf>,
    /// A trial's lamps a few at a time, each group under its own name. Light adds up, so one run
    /// holds every mix of them.
    pub groups: BTreeMap<String, Group>,
}

impl Default for Look {
    fn default() -> Self {
        let lamp = |az, el, dist, w, h, power, tint| Lamp {
            az,
            el,
            dist,
            size: [w, h],
            power,
            tint,
        };
        Self {
            scale: 4.0,
            samples: 256,
            step: 15.0,
            yaws: Vec::new(),
            lamps: vec![
                lamp(-135.0, 42.0, 2.2, 0.9, 0.5, 1.1, [1.0, 0.97, 0.92]),
                lamp(45.0, 26.0, 1.9, 1.5, 0.35, 0.55, [0.85, 0.93, 1.0]),
                lamp(-40.0, 30.0, 2.2, 1.6, 0.8, 0.22, [1.0, 1.0, 1.0]),
                lamp(135.0, 30.0, 2.2, 1.6, 0.8, 0.22, [1.0, 1.0, 1.0]),
                lamp(-120.0, 62.0, 2.2, 1.8, 0.35, 0.12, [0.92, 0.96, 1.0]),
            ],
            hdri: 0.04,
            car: Develop::default(),
            wheel: Develop::default(),
            kerb: Develop::default(),
            mats: BTreeMap::new(),
            pictures: super::pictures(),
            mesh: None,
            groups: BTreeMap::new(),
        }
    }
}

impl Look {
    /// This look under the lamps of one group.
    #[must_use]
    pub fn under(&self, g: &Group) -> Self {
        Self {
            lamps: g.lamps.clone(),
            hdri: g.hdri,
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
        assert_eq!(look.lamps, Look::default().lamps);
        let m = look.finish(Mat::new("metal", "dg_paint").rough(0.4));
        assert_eq!(m.v.get("rough").and_then(Value::as_f64), Some(0.3));
        assert!(serde_json::from_str::<Look>(r#"{"scael": 2}"#).is_err());
    }

    #[test]
    fn a_group_brings_its_own_lamps_and_nothing_else() {
        let text = r#"{"samples": 64, "groups": {"key": {"lamps": [{"az": -135, "el": 38, "dist": 4.8, "size": [0.8, 0.8], "power": 1.6}]}}}"#;
        let look: Look = serde_json::from_str(text).unwrap();
        let one = look.under(&look.groups["key"]);
        assert_eq!((one.lamps.len(), one.hdri, one.samples), (1, 0.0, 64));
        assert_eq!(one.lamps[0].tint, [1.0; 3]);
        assert!(one.groups.is_empty());
        assert_eq!(one.car, look.car);
    }
}
