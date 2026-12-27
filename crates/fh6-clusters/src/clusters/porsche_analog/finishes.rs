//! Board R1 colour choices. Parse the three entries and the legacy spelling on
//! change only. Material, exposure and UI are outside this test-only module.

use fh6_core::AppConfig;
use fh6_kit::Color;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Needle {
    #[default]
    White,
    Yellow,
    Palette,
    Red,
    Custom(Color),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Backlight {
    #[default]
    White,
    Heritage,
    Amber,
    Gt3,
    Custom(Color),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Face {
    #[default]
    Black,
    Slate,
    Primary,
    Custom(Color),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Finishes {
    needle: Needle,
    backlight: Backlight,
    face: Face,
}

/// Only the documented opaque format. The kit also accepts shorthand and alpha.
fn custom(value: &str) -> Option<Color> {
    let digits = value.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Color::from_hex(value).ok()
}

impl Finishes {
    fn parse([needle, backlight, face, legacy]: [Option<&str>; 4]) -> Self {
        let needle = match needle.unwrap_or_default().trim() {
            n if n.eq_ignore_ascii_case("Yellow") => Needle::Yellow,
            n if n.eq_ignore_ascii_case("Palette") => Needle::Palette,
            n if n.eq_ignore_ascii_case("Red") => Needle::Red,
            n => custom(n).map(Needle::Custom).unwrap_or_default(),
        };
        let backlight = match backlight.map(str::trim) {
            Some(b) if b.eq_ignore_ascii_case("Heritage") => Backlight::Heritage,
            Some(b) if b.eq_ignore_ascii_case("Amber") => Backlight::Amber,
            Some(b) if b.eq_ignore_ascii_case("GT3") => Backlight::Gt3,
            Some(b) => custom(b).map(Backlight::Custom).unwrap_or_default(),
            None if legacy.is_some_and(|v| v.trim().eq_ignore_ascii_case("Heritage")) => Backlight::Heritage,
            None => Backlight::White,
        };
        let face = match face.unwrap_or_default().trim() {
            f if f.eq_ignore_ascii_case("Slate") => Face::Slate,
            f if f.eq_ignore_ascii_case("Primary") => Face::Primary,
            f => custom(f).map(Face::Custom).unwrap_or_default(),
        };
        Self {
            needle,
            backlight,
            face,
        }
    }
}

#[derive(Debug, Default)]
struct FinishCache {
    last: [Option<String>; 4],
    value: Finishes,
}

impl FinishCache {
    fn refresh(&mut self, cfg: &AppConfig) -> bool {
        let keys = [
            "PorscheAnalogNeedle",
            "PorscheAnalogBacklight",
            "PorscheAnalogFace",
            "PorscheAnalogNumerals",
        ];
        let raw = keys.map(|key| cfg.extra.get(key).map(|v| v.as_str().unwrap_or_default()));
        if raw == self.last.each_ref().map(|v| v.as_deref()) {
            return false;
        }
        self.value = Finishes::parse(raw);
        self.last = raw.map(|s| s.map(str::to_owned));
        true
    }
}

#[test]
fn the_legacy_setting_only_fills_an_absent_backlight_key() {
    let mut cfg = AppConfig::default();
    let mut cache = FinishCache::default();
    assert!(!cache.refresh(&cfg));
    cfg.extra.insert("PorscheAnalogNumerals".into(), " HERITAGE ".into());
    assert!(cache.refresh(&cfg));
    assert_eq!(cache.value.backlight, Backlight::Heritage);
    for explicit in ["white".into(), "unknown".into(), 42.into()] {
        cfg.extra.insert("PorscheAnalogBacklight".into(), explicit);
        cache.refresh(&cfg);
        assert_eq!(cache.value.backlight, Backlight::White);
    }
    cfg.extra.remove("PorscheAnalogBacklight");
    assert!(cache.refresh(&cfg));
    assert_eq!(cache.value.backlight, Backlight::Heritage);
    cfg.extra.clear();
    assert!(cache.refresh(&cfg));
    assert_eq!(cache.value, Finishes::default());
}

#[test]
fn each_stock_has_its_own_colours_and_an_opaque_override() {
    for (a, b, c, needle, backlight, face) in [
        (" yellow ", "GT3", "Slate", Needle::Yellow, Backlight::Gt3, Face::Slate),
        ("red", "amber", "PRIMARY", Needle::Red, Backlight::Amber, Face::Primary),
        (
            "Palette",
            "Heritage",
            "Black",
            Needle::Palette,
            Backlight::Heritage,
            Face::Black,
        ),
    ] {
        assert_eq!(
            Finishes::parse([Some(a), Some(b), Some(c), None]),
            Finishes {
                needle,
                backlight,
                face
            }
        );
    }
    let rgb = Color::rgb_u32(0x1234AB);
    assert_eq!(
        Finishes::parse([Some(" #1234aB "); 4]),
        Finishes {
            needle: Needle::Custom(rgb),
            backlight: Backlight::Custom(rgb),
            face: Face::Custom(rgb),
        }
    );
    for s in ["", "#FFF", "1234ab", "#00ff00ff", "#xycdef", "#é1234"] {
        assert_eq!(Finishes::parse([Some(s); 4]), Finishes::default());
    }
}

#[test]
fn unrelated_changes_never_reparse_and_a_steady_frame_allocates_nothing() {
    let mut cfg = AppConfig::default();
    let mut cache = FinishCache::default();
    cfg.extra.insert("PorscheAnalogFace".into(), "#102030".into());
    assert!(cache.refresh(&cfg));
    cfg.extra.insert("PorscheAnalogLeft".into(), "Power".into());
    assert!(!cache.refresh(&cfg));
    let work = allocation_counter::measure(|| {
        for _ in 0..120 {
            assert!(!cache.refresh(std::hint::black_box(&cfg)));
        }
    });
    assert_eq!(work.count_total, 0);
    assert_eq!(cache.value.face, Face::Custom(Color::rgb_u32(0x102030)));
}
