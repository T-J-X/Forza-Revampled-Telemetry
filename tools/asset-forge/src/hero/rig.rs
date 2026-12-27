//! Studio light rigs, in the kit's screen convention.
//!
//! Azimuths are degrees **clockwise from 3 o'clock on screen** (y down), the same convention as
//! `common::VirtualLight`: −135° is upper-left, the kit's resting key. Elevation is degrees above
//! the dial plane. Distances and sizes are local px; Blender gets BU.
//!
//! Power is calibrated, not guessed: an area light of power 1.0 straight above a white diffuse
//! surface (albedo 0.8) renders it at about 0.8 linear, whatever the distance (Blender energy =
//! `power × 10 × d²` with `d` in BU, measured in Cycles with the Standard view). So power 1 is
//! "full exposure" and a rig's powers add up the way a photographer's stops do.
//!
//! Why the defaults look the way they do: in a top-down ortho render a flat polished face
//! mirrors only what is straight above it. Without a big overhead source, metal dials render
//! black and the result looks like vector UI. Every preset therefore carries a broad overhead
//! softbox (the "sky" that flat faces reflect, graded so faces show a sheen gradient), a hard
//! key at the kit's light azimuth for chamfers, ridges and needles, and low rim strips that
//! draw thin highlights round every machined edge.
use super::frame::PX;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// One light.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    /// Name (shows in logs).
    pub name: &'static str,
    /// Screen azimuth (degrees, clockwise from 3 o'clock).
    pub az: f32,
    /// Elevation above the dial plane (degrees).
    pub el: f32,
    /// Distance from the target (local px).
    pub dist: f32,
    /// Softbox width and height (local px). Big = soft.
    pub size: [f32; 2],
    /// Calibrated power (1.0 = full exposure on white).
    pub power: f32,
    /// Linear RGB tint.
    pub color: [f32; 3],
    /// Rotate the softbox's long side to face the target tangentially (strips).
    pub strip: bool,
    /// Stays put in the swing passes: a fixture of the part, not a light that turns with the G
    /// key (a window's overhead strip). Not sent to Blender: only [`super::Scene::rigs`] reads it.
    pub fixed: bool,
}

impl Light {
    /// A softbox.
    #[must_use]
    pub fn soft(name: &'static str, az: f32, el: f32, dist: f32, size: f32, power: f32) -> Self {
        Self {
            name,
            az,
            el,
            dist,
            size: [size, size],
            power,
            color: [1.0, 1.0, 1.0],
            strip: false,
            fixed: false,
        }
    }

    /// A strip box `len × wid` px.
    #[must_use]
    pub fn strip(name: &'static str, az: f32, el: f32, dist: f32, len: f32, wid: f32, power: f32) -> Self {
        Self {
            name,
            az,
            el,
            dist,
            size: [len, wid],
            power,
            color: [1.0, 1.0, 1.0],
            strip: true,
            fixed: false,
        }
    }

    /// Kept still in the swing passes ([`Light::fixed`]).
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// With a tint.
    #[must_use]
    pub fn tint(mut self, rgb: [f32; 3]) -> Self {
        self.color = rgb;
        self
    }

    /// Position in Blender (BU) relative to the target, and the energy in W.
    #[must_use]
    pub fn place(&self) -> ([f32; 3], f32) {
        let (a, e) = (self.az.to_radians(), self.el.to_radians());
        let d = self.dist * PX;
        let pos = [a.cos() * e.cos() * d, -a.sin() * e.cos() * d, e.sin() * d];
        (pos, self.power * 10.0 * d * d)
    }

    fn to_json(&self, target: [f32; 2], z: f32) -> Value {
        let (p, energy) = self.place();
        json!({
            "name": self.name,
            "loc": [target[0] * PX + p[0], -target[1] * PX + p[1], z * PX + p[2]],
            "target": [target[0] * PX, -target[1] * PX, z * PX],
            "size": [self.size[0] * PX, self.size[1] * PX],
            "energy": energy, "color": self.color, "strip": self.strip,
        })
    }
}

/// The exposure of [`Rig::film`] (stops): under a knee from 0.12 to 0.35 the film's own rim keeps 11 of
/// its 12 times from its darkest to its brightest part, and a plate's lip stays near 0.20 (p95).
pub const FILM_STOPS: f32 = -4.5;
/// How much further and larger the film's lights are than the hero rig's.
const FILM_SPREAD: f32 = 2.2;

/// A light rig: lights plus a dim, camera-invisible studio HDRI for reflections in curved parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Rig {
    /// The lights.
    pub lights: Vec<Light>,
    /// HDRI strength (Blender's bundled `studio.exr`; 0 = black world).
    pub hdri: f32,
    /// HDRI rotation about z (degrees).
    pub hdri_rot: f32,
    /// Where the lights aim (local px) and at what height.
    pub target: [f32; 3],
    /// Global exposure in stops (applied as Blender view exposure).
    pub exposure: f32,
    /// A 360 degree picture (2:1, a full path) that metal and glass mirror in place of
    /// `studio.exr`, as bright as `hdri` says and turned by `hdri_rot`; `None` for the studio.
    pub env: Option<PathBuf>,
}

impl Rig {
    /// The hero product rig, aimed at a part of about `span` px across, with the key at screen
    /// azimuth `key_az` (the kit's rest light is −135°; render −160° and −110° too for the
    /// lateral-G swing). The key is hot (1.6) so chamfers and needle facets glint; the sky is
    /// dim (0.14) because a big source is seen *directly* in every flat mirror-like face: at
    /// 0.14 a piano-black face reflects ≈ 2 % grey and a dark sunray dial a deep anthracite, so
    /// the key's anisotropic wedge reads. Raise the sky and every metal face goes white.
    #[must_use]
    pub fn hero(span: f32, key_az: f32) -> Self {
        let s = span.max(100.0);
        Self {
            lights: vec![
                // Hard key at the kit's light azimuth: chamfers, ridges, needle facets.
                Light::soft("key", key_az, 38.0, s * 2.2, s * 0.35, 1.6).tint([1.0, 0.97, 0.92]),
                // Broad overhead sky: what flat polished and brushed faces mirror.
                Light::soft("sky", key_az + 20.0, 76.0, s * 2.0, s * 1.6, 0.14),
                // Second, smaller overhead source offset the other way: a sheen gradient
                // rather than a flat grey.
                Light::soft("sky2", key_az + 180.0, 64.0, s * 2.2, s * 0.6, 0.06).tint([0.9, 0.95, 1.0]),
                // Low cool rim opposite the key: thin edge highlights round every bezel.
                Light::strip("rim", key_az + 180.0, 14.0, s * 1.8, s * 1.4, s * 0.08, 1.2).tint([0.85, 0.93, 1.0]),
                // Warm low kicker from the side: separates stacked parts.
                Light::strip("kick", key_az + 95.0, 18.0, s * 1.8, s * 1.0, s * 0.08, 0.6).tint([1.0, 0.9, 0.8]),
            ],
            hdri: 0.08,
            hdri_rot: key_az,
            target: [0.0, 0.0, 0.0],
            exposure: 0.0,
            env: None,
        }
    }

    /// The swatch rig: even across a tile (every light is twelve spans away) but not symmetric,
    /// so grain and weave read. The key sits 25° off the diagonal (at −160°), so a 2x2 twill's
    /// x and y tows catch it differently and a brushed or anisotropic finish shows its lobe (the
    /// hero rig's diagonal key lit both tow directions alike and the twill read flat grey); a
    /// faint overhead sky gives flat faces a mid-tone to streak against, and a cool kicker from
    /// the other side lifts the opposite flanks.
    #[must_use]
    pub fn swatch(span: f32) -> Self {
        let s = span.max(100.0);
        Self {
            lights: vec![
                Light::soft("key", -160.0, 48.0, s * 12.0, s * 3.0, 1.1).tint([1.0, 0.97, 0.93]),
                Light::soft("sky", -120.0, 82.0, s * 12.0, s * 9.0, 0.08),
                Light::soft("kick", -45.0, 40.0, s * 12.0, s * 2.0, 0.35).tint([0.88, 0.94, 1.0]),
            ],
            hdri: 0.06,
            hdri_rot: -160.0,
            target: [0.0, 0.0, 0.0],
            // A polished or brushed metal mirrors the overhead sky straight into the camera, so
            // the sky stays faint and the whole rig sits a little under (batch 3: bright metals
            // and the anodise clipped to white or mid-grey at 0 stops with a 0.32 sky).
            exposure: -0.8,
            env: None,
        }
    }

    /// One raking light (low elevation) for texture and relief proofs.
    #[must_use]
    pub fn raking(span: f32, az: f32) -> Self {
        let s = span.max(100.0);
        Self {
            lights: vec![Light::soft("rake", az, 12.0, s * 2.0, s * 0.2, 3.0)],
            hdri: 0.05,
            hdri_rot: 0.0,
            target: [0.0, 0.0, 0.0],
            exposure: 0.0,
            env: None,
        }
    }

    /// Adds something bright for the metal to mirror: four big soft lights round a plate `span` px
    /// across. Machined edges, rolled rims and lips show only what stands round them, and in the hero
    /// rig's dark studio they go black (94 % of KoenigseggGyro's rounded shoulder did). They turn with
    /// the swing like the rest. Bright metal under this rig belongs at an exposure of about -4.5
    /// stops, or -3 for a named real part whose highlights may reach 0.75.
    #[must_use]
    pub fn surround(mut self, span: f32) -> Self {
        let s = span.max(100.0);
        for (name, az) in [("cyc_n", -90.0), ("cyc_e", 0.0), ("cyc_s", 90.0), ("cyc_w", 180.0)] {
            self.lights.push(Light::soft(name, az, 30.0, s * 2.2, s * 1.3, 0.30));
        }
        self
    }

    /// Every light `k` times as far away and `k` times as large. As bright as before and with highlights
    /// of the same size, but the light falls more evenly over a wide cluster.
    #[must_use]
    pub fn spread(mut self, k: f32) -> Self {
        for l in &mut self.lights {
            l.dist *= k;
            l.size = l.size.map(|v| v * k);
        }
        self
    }

    /// The light of TJX's Tourbillon film for a part `span` px across: the hero key, its two strips and
    /// two skies, and four big soft lights round it, all 2.2 times as far and as large. The exposure is
    /// for the caps of a plate that stays on the OLED ([`FILM_STOPS`]); the film itself stands at -3.
    /// Give each part the colour of its real metal and leave this exposure alone: aluminium at -4.5
    /// stops is dark metal with gleaming edges, a dark metal at 0 stops is a grey card with none.
    /// Finish the render with [`super::ship::Ship::film`] or [`super::ship::film`].
    #[must_use]
    pub fn film(span: f32) -> Self {
        let mut r = Self::hero(span, SWING[0]).surround(span).spread(FILM_SPREAD);
        r.exposure = FILM_STOPS;
        r
    }

    /// Aims the rig at `(x, y)` local px, height `z` px.
    #[must_use]
    pub fn at(mut self, x: f32, y: f32, z: f32) -> Self {
        self.target = [x, y, z];
        self
    }

    /// Puts a picture of the dash's own round the parts, in place of the studio ([`Rig::env`]).
    #[must_use]
    pub fn with_env(mut self, picture: &Path) -> Self {
        self.env = Some(picture.to_path_buf());
        self
    }

    /// Scales every light's power (and the HDRI) by `k`.
    #[must_use]
    pub fn power(mut self, k: f32) -> Self {
        for l in &mut self.lights {
            l.power *= k;
        }
        self.hdri *= k;
        self
    }

    /// JSON for Blender.
    #[must_use]
    pub fn to_json(&self) -> Value {
        let t = [self.target[0], self.target[1]];
        let mut rig = json!({
            "lights": self.lights.iter().map(|l| l.to_json(t, self.target[2])).collect::<Vec<_>>(),
            "hdri": self.hdri, "hdri_rot": self.hdri_rot.to_radians(), "exposure": self.exposure,
        });
        if let Some(picture) = &self.env {
            rig["env_picture"] = picture.to_string_lossy().into();
        }
        rig
    }
}

/// The azimuths to render for the kit's lateral-G light swing (rest, then ±25°).
pub const SWING: [f32; 3] = [-135.0, -160.0, -110.0];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upper_left_key_sits_upper_left_in_blender() {
        let l = Light::soft("k", -135.0, 40.0, 1000.0, 100.0, 1.0);
        let (p, energy) = l.place();
        // Screen upper-left = Blender −x, +y (y flipped), above the plane.
        assert!(p[0] < 0.0 && p[1] > 0.0 && p[2] > 0.0, "{p:?}");
        // 10 BU away at power 1 → 10 × 10² W.
        assert!((energy - 1000.0).abs() < 1e-2);
    }

    #[test]
    fn hero_rig_has_an_overhead_sky_and_a_rim() {
        let r = Rig::hero(500.0, -135.0);
        assert!(r.lights.iter().any(|l| l.el > 70.0));
        assert!(r.lights.iter().any(|l| l.el < 20.0 && l.strip));
        let j = r.to_json();
        assert_eq!(j["lights"].as_array().map(Vec::len), Some(5));
    }

    #[test]
    fn the_surround_stands_on_all_four_sides_and_the_key_stays_first() {
        let r = Rig::hero(500.0, -135.0).surround(500.0);
        assert_eq!(r.lights.len(), 9);
        // The swing turns every light by what it turns the first one.
        assert_eq!(r.lights[0].name, "key");
        let mut az: Vec<f32> = r.lights[5..].iter().map(|l| l.az).collect();
        az.sort_by(f32::total_cmp);
        assert_eq!(az, [-90.0, 0.0, 90.0, 180.0]);
        assert!(r.lights[5..].iter().all(|l| l.size[0] == 650.0 && l.dist == 1100.0));
    }

    #[test]
    fn the_film_rig_is_as_bright_and_as_soft_as_the_hero_rig_with_its_surround() {
        let (film, near) = (Rig::film(500.0), Rig::hero(500.0, SWING[0]).surround(500.0));
        assert_eq!(film.lights.len(), 9);
        assert_eq!(film.exposure, FILM_STOPS);
        for (f, n) in film.lights.iter().zip(&near.lights) {
            assert_eq!((f.name, f.az, f.el, f.power), (n.name, n.az, n.el, n.power));
            assert!((f.dist / n.dist - FILM_SPREAD).abs() < 1e-4);
            // The same angle, so the highlight keeps its size.
            assert!((f.size[0] / f.dist - n.size[0] / n.dist).abs() < 1e-5);
        }
    }

    #[test]
    fn a_rig_names_a_picture_only_when_it_has_one() {
        let studio = Rig::hero(500.0, -135.0);
        assert!(studio.to_json().get("env_picture").is_none());
        let own = studio.with_env(Path::new("D:/hall.png"));
        assert_eq!(own.to_json()["env_picture"], "D:/hall.png");
        // It keeps its strength and its turn.
        assert!((own.power(2.0).hdri - 0.16).abs() < 1e-6);
    }
}
