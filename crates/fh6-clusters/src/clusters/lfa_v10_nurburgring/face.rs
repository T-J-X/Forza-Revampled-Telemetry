//! Which face the dash shows. The real car changes it with the drive mode (owner's manual,
//! p. 58); the game sends no mode, so it is the driver's setting. A car with a single gear gets
//! the AUTO face whatever the setting says: SPORT's scale is laid out round a shift.
use super::scale::Face;
use fh6_core::AppConfig;
use fh6_kit::{Gear, Signals};

/// The setting in `config.json`: `"Sport"` (the default) or `"Auto"`.
pub const FACE_KEY: &str = "LfaV10NurburgringFace";

impl Face {
    /// The face the driver chose.
    #[must_use]
    pub fn chosen(cfg: &AppConfig) -> Self {
        match cfg.extra.get(FACE_KEY).and_then(|v| v.as_str()) {
            Some(s) if s.eq_ignore_ascii_case("auto") => Self::Auto,
            _ => Self::Sport,
        }
    }
}

/// What is known of this car's gearbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Gearbox {
    #[default]
    Unknown,
    /// One forward gear: an electric car.
    Single,
    /// A gear above first was seen.
    Geared,
}

/// Follows the car, so that its face does not change with the gear it stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CarFace {
    car: i32,
    gearbox: Gearbox,
}

impl CarFace {
    /// The face to draw for this frame's car.
    pub fn update(&mut self, chosen: Face, sig: &Signals) -> Face {
        if sig.car_ordinal != self.car {
            *self = Self {
                car: sig.car_ordinal,
                gearbox: Gearbox::Unknown,
            };
        }
        self.gearbox = match (self.gearbox, sig.gear) {
            (_, Gear::Forward(n)) if n > 1 => Gearbox::Geared,
            // No shift cue in first, reverse or neutral: the profile says so, or first is the
            // only gear.
            (Gearbox::Unknown, _) if sig.no_shift_cue => Gearbox::Single,
            (known, _) => known,
        };
        match self.gearbox {
            Gearbox::Single => Face::Auto,
            Gearbox::Unknown | Gearbox::Geared => chosen,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::ClusterTheme;

    fn cfg(face: Option<&str>) -> AppConfig {
        let mut cfg = AppConfig::default();
        if let Some(face) = face {
            cfg.extra.insert(FACE_KEY.into(), face.into());
        }
        cfg
    }

    fn sig(car: i32, gear: Gear, no_shift_cue: bool) -> Signals {
        Signals {
            car_ordinal: car,
            gear,
            no_shift_cue,
            ..Default::default()
        }
    }

    #[test]
    fn sport_is_the_face_unless_the_setting_says_auto() {
        for (setting, want) in [
            (None, Face::Sport),
            (Some("Sport"), Face::Sport),
            (Some("Auto"), Face::Auto),
            (Some("auto"), Face::Auto),
            (Some("Wet"), Face::Sport),
        ] {
            assert_eq!(Face::chosen(&cfg(setting)), want, "{setting:?}");
        }
    }

    #[test]
    fn the_setting_carries_the_dashs_name() {
        assert!(FACE_KEY.starts_with(&format!("{:?}", ClusterTheme::LfaV10Nurburgring)));
    }

    #[test]
    fn a_car_with_one_gear_gets_the_auto_face_and_keeps_it() {
        let mut f = CarFace::default();
        // The profile says so before the car has moved.
        for gear in [Gear::Neutral, Gear::Forward(1), Gear::Reverse, Gear::Neutral] {
            assert_eq!(f.update(Face::Sport, &sig(7, gear, true)), Face::Auto, "{gear:?}");
        }
        // Learned in first gear, then kept in reverse, where no gear is the top one.
        let mut f = CarFace::default();
        assert_eq!(f.update(Face::Sport, &sig(7, Gear::Forward(1), false)), Face::Sport);
        assert_eq!(f.update(Face::Sport, &sig(7, Gear::Forward(1), true)), Face::Auto);
        assert_eq!(f.update(Face::Sport, &sig(7, Gear::Reverse, false)), Face::Auto);
    }

    #[test]
    fn a_car_with_gears_keeps_the_drivers_face() {
        let mut f = CarFace::default();
        for (gear, top) in [(1, false), (2, false), (6, true), (1, true), (2, false)] {
            let got = f.update(Face::Sport, &sig(7, Gear::Forward(gear), top));
            assert_eq!(got, Face::Sport, "gear {gear}, top {top}");
        }
        assert_eq!(f.update(Face::Auto, &sig(7, Gear::Forward(3), false)), Face::Auto);
    }

    #[test]
    fn another_car_starts_over() {
        let mut f = CarFace::default();
        assert_eq!(f.update(Face::Sport, &sig(7, Gear::Forward(1), true)), Face::Auto);
        assert_eq!(f.update(Face::Sport, &sig(8, Gear::Forward(1), false)), Face::Sport);
        assert_eq!(f.update(Face::Sport, &sig(8, Gear::Forward(2), false)), Face::Sport);
        assert_eq!(f.update(Face::Sport, &sig(7, Gear::Forward(1), true)), Face::Auto);
    }
}
