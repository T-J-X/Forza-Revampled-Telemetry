//! MicroLabel (COMPONENTS.md §7, rank 5) and LogoZone (§6, rank 5).
//!
//! MicroLabel: the `text` face (Titillium Web 600/700) in caps at `type.scale.microLabel` (cap 16)
//! or `nano` (12, the floor), +16–30% tracking, in `ink_label`; never glows. "Shy" state labels
//! (TC, ABS, LIM) show their colour only while active.
//!
//! LogoZone: crest ≤ 96 px or wordmark ≤ 220 × 44 px; the dial variant is mono white at alpha 215
//! with a 1 px engraved shadow; the fallback is the brand, then the custom name in the `wide`
//! face (Michroma) caps, ≤ 14 characters (the kit's `logo::draw`).
//!
//! Keyline: a black ring round the strokes of a glyph, never a box, so that a readout floating
//! over the road holds its edge against a bright bonnet or sky (tokens `type.keyline`).
use core::f32::consts::TAU;
use fh6_kit::color::linear_to_srgb;
use fh6_kit::images::OWN_COLOUR_MOST;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::math::finite_or;
use fh6_kit::{Align, Color, FontId, Logo, Painter, Palette, Rect, TextStyle, Tokens, VAlign, Vec2};

/// The micro-label size (tokens `type.scale`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelSize {
    /// Cap 16.
    #[default]
    Micro,
    /// Cap 12 (the floor).
    Nano,
}

/// A micro-label style: `font` (the `text` role), size, tracking from the tokens, label ink,
/// aligned as asked.
#[must_use]
pub fn micro_label(
    tokens: &Tokens,
    font: FontId,
    size: LabelSize,
    palette: &Palette,
    align: Align,
    valign: VAlign,
) -> TextStyle {
    let cap = match size {
        LabelSize::Micro => tokens.type_scale.micro_label,
        LabelSize::Nano => tokens.type_scale.micro_label * 0.75,
    };
    TextStyle::new(font, cap)
        .paint(palette.roles.ink_label)
        .tracking(tokens.type_scale.label_tracking)
        .align(align, valign)
}

/// The colour of a shy state label: `active_color` while `active`, else the quiet label ink.
#[must_use]
pub fn shy(active: bool, active_color: Color, palette: &Palette) -> Color {
    if active {
        active_color
    } else {
        palette.roles.ink_label.fade(0.55)
    }
}

/// Where a logo sits and how it looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogoVariant {
    /// Full colour (or the brand name) on glass or black.
    #[default]
    Full,
    /// The dial variant: mono white at alpha 215 with a 1 px engraved shadow.
    Dial,
}

/// Draws the logo zone in `zone` (≤ 220 × 44 for a wordmark, ≤ 96 px for a crest): the car's
/// logo, else the brand name, else the custom name in the `wide` face.
pub fn logo_zone(p: &mut Painter<'_>, zone: Rect, logo: &Logo, wide: FontId, variant: LogoVariant, palette: &Palette) {
    let (shadow, style) = logo_styles(wide, variant, palette);
    draw_logo(p, zone, logo, shadow, &style);
}

/// [`logo_zone`] with the dash's own limit for the light of TJX's logo ([`LogoStyle::own_light`]).
pub fn logo_zone_within(
    p: &mut Painter<'_>,
    zone: Rect,
    logo: &Logo,
    wide: FontId,
    variant: LogoVariant,
    palette: &Palette,
    own_light: f32,
) {
    let (shadow, style) = logo_styles(wide, variant, palette);
    draw_logo(p, zone, logo, shadow, &LogoStyle { own_light, ..style });
}

/// How a dash prints its logo zone, for [`logo_zone_at`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogoPrint {
    /// The share (0..=1) of its ink's light that a car's logo or a name shows on screen: that of
    /// the labels beside it. The opacity of the label ink is not taken off again.
    pub light: f32,
    /// Whether it stands on a body of the dash's own or on the overlay's clear pixels (as for
    /// [`super::bezel::level_alpha`]).
    pub over_body: bool,
    /// The most light a picture in its own colour (TJX's logo) has ([`LogoStyle::own_light`]): less
    /// than the kit's 0.75 where the logo is wide or the dash has a Face light.
    pub own_light: f32,
}

impl LogoPrint {
    /// A print at `light`, with the kit's limit for a picture in its own colour.
    #[must_use]
    pub const fn new(light: f32, over_body: bool) -> Self {
        Self {
            light,
            over_body,
            own_light: OWN_COLOUR_MOST,
        }
    }
}

/// [`logo_zone`] for a dash that prints it dimmer than the label ink, or that holds TJX's logo to
/// less light. A mark in the ink goes through the painter's opacity. A picture that keeps its own
/// colour takes the light in the ink it is painted with: the kit makes three times that of it
/// (`fh6_kit::images::OWN_COLOUR_LIGHT`), and a low opacity would grey its pearl.
pub fn logo_zone_at(
    p: &mut Painter<'_>,
    zone: Rect,
    logo: &Logo,
    wide: FontId,
    variant: LogoVariant,
    palette: &Palette,
    print: LogoPrint,
) {
    let own_colour = logo.image.is_some_and(|image| p.images().keeps_colour(image));
    let (shadow, style) = logo_styles(wide, variant, palette);
    let (style, opacity) = at_light(style, print, own_colour);
    p.scoped(|p| {
        p.set_opacity(opacity);
        draw_logo(p, zone, logo, shadow, &style);
    });
}

fn draw_logo(p: &mut Painter<'_>, zone: Rect, logo: &Logo, shadow: Option<LogoStyle>, style: &LogoStyle) {
    if let Some(shadow) = shadow {
        // Engraved: a 1 px dark copy below-right first.
        let off = Rect::from_points(zone.min + Vec2::new(1.0, 1.0), zone.max + Vec2::new(1.0, 1.0));
        logo::draw(p, off, logo, &shadow);
    }
    logo::draw(p, zone, logo, style);
}

/// How a logo zone printed as `print` says is painted: its style and the painter's opacity.
fn at_light(style: LogoStyle, print: LogoPrint, own_colour: bool) -> (LogoStyle, f32) {
    let ink = style.tint.with_alpha(1.0);
    let light = finite_or(print.light, 0.0).clamp(0.0, 1.0);
    if own_colour {
        let (tint, own_light) = (ink.intensity(light), print.own_light);
        return (
            LogoStyle {
                tint,
                own_light,
                ..style
            },
            1.0,
        );
    }
    let (tint, text) = (ink, ink.into());
    let opacity = if print.over_body { light } else { linear_to_srgb(light) };
    (LogoStyle { tint, text, ..style }, opacity)
}

/// The most light TJX's own logo has on a dash whose logo zone lies on the overlay's clear pixels, as
/// a share of its file's. The label ink is dim by its opacity, and at the kit's 0.75 the logo keeps a
/// part of that: over the black of a dash blocker it then shows a fifth more light than over clear
/// pixels, 6.6:1 at the glance. At this light it is opaque and the same on both, 5.5:1 at most
/// (Lead · Design, 2026-12-23).
pub const OWN_LOGO_LIGHT: f32 = 0.50;

/// [`OWN_LOGO_LIGHT`] where the logo is wide or small live figures stand beside it: it never reads
/// stronger than a live reading.
pub const QUIET_LOGO_LIGHT: f32 = 0.40;

/// The logo zone's engraved shadow (the dial variant only) and its logo style. A logo image
/// takes the same ink as the wordmark, so the car's logo and its name look alike.
fn logo_styles(wide: FontId, variant: LogoVariant, palette: &Palette) -> (Option<LogoStyle>, LogoStyle) {
    let (ink, own_light) = match variant {
        LogoVariant::Full => (palette.roles.ink_label, OWN_LOGO_LIGHT),
        LogoVariant::Dial => (palette.roles.ink.with_alpha(215.0 / 255.0), OWN_COLOUR_MOST),
    };
    let shadow = (variant == LogoVariant::Dial).then(|| {
        let dark = palette.roles.oled_black.with_alpha(0.8);
        LogoStyle {
            tint: dark,
            text: dark.into(),
            ..LogoStyle::new(wide)
        }
    });
    let style = LogoStyle {
        tint: ink,
        text: ink.into(),
        own_light,
        ..LogoStyle::new(wide)
    };
    (shadow, style)
}

/// Draws a label/value pair right-aligned at `right` (value) with the label to its left, e.g.
/// `BOOST  21.7`. The value is an integer of `cells` tabular cells; no allocation.
#[allow(clippy::too_many_arguments)]
pub fn metric(
    p: &mut Painter<'_>,
    right: Vec2,
    label: &str,
    value: i64,
    cells: u8,
    value_style: &TextStyle,
    label_style: &TextStyle,
    gap: f32,
) {
    let style = TextStyle {
        align: Align::Right,
        valign: VAlign::CapMiddle,
        ..*value_style
    };
    let r = p.number(right, value, cells, &style, None);
    let ls = TextStyle {
        align: Align::Right,
        valign: VAlign::CapMiddle,
        ..*label_style
    };
    p.text(Vec2::new(r.min.x - gap, right.y), label, &ls);
}

/// The width of a keyline per cap height, its narrowest and its widest (local px).
const KEYLINE_PER_CAP: f32 = 0.1;
pub const KEYLINE_MIN: f32 = 3.0;
const KEYLINE_MAX: f32 = 8.0;
/// The coverage of a keyline (alpha 230).
pub const KEYLINE_ALPHA: f32 = 0.9;

/// How a keyline is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Keyline {
    /// One hard ring.
    #[default]
    Hard,
    /// The hard ring inside a wider, soft one, so that a hero's edge holds over a sunlit road.
    Soft,
}

impl Keyline {
    /// The rings: copies, radius in keyline widths and coverage, the outermost first.
    const fn rings(self) -> &'static [(usize, f32, f32)] {
        match self {
            Self::Hard => &[(8, 1.0, KEYLINE_ALPHA)],
            Self::Soft => &[(12, 1.7, 0.25), (8, 1.0, KEYLINE_ALPHA)],
        }
    }
}

/// The width of the keyline for a cap height.
#[must_use]
pub fn keyline_width(cap: f32) -> f32 {
    (cap * KEYLINE_PER_CAP).clamp(KEYLINE_MIN, KEYLINE_MAX)
}

/// The offset of copy `i` of the `n` that make a ring of radius `r`.
#[must_use]
pub fn keyline_offset(i: usize, n: usize, r: f32) -> Vec2 {
    Vec2::polar(Vec2::ZERO, r, i as f32 * TAU / n.max(1) as f32)
}

/// Draws the keyline of a text run: copies in `black` round `pos`. Draw the run itself over it.
pub fn keyline_text(p: &mut Painter<'_>, pos: Vec2, text: &str, style: &TextStyle, black: Color, keyline: Keyline) {
    let width = keyline_width(style.cap);
    for &(n, k, alpha) in keyline.rings() {
        let key = style.paint(black.with_alpha(alpha));
        for i in 0..n {
            p.text(pos + keyline_offset(i, n, width * k), text, &key);
        }
    }
}

/// [`keyline_text`] for a tabular number of `cells` cells.
pub fn keyline_number(
    p: &mut Painter<'_>,
    pos: Vec2,
    value: i64,
    cells: u8,
    style: &TextStyle,
    black: Color,
    keyline: Keyline,
) {
    let width = keyline_width(style.cap);
    for &(n, k, alpha) in keyline.rings() {
        let key = style.paint(black.with_alpha(alpha));
        for i in 0..n {
            p.number(pos + keyline_offset(i, n, width * k), value, cells, &key, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{Palette, Tokens};

    #[test]
    fn a_logo_print_is_the_light_on_screen_whatever_opacity_the_label_ink_has() {
        let pal = Palette::family(&Tokens::default(), "raceDash");
        let (_, full) = logo_styles(FontId::FALLBACK, LogoVariant::Full, &pal);
        assert!(full.tint.a < 0.5, "the label ink is dim by its opacity");
        let ink = full.tint.with_alpha(1.0);
        // A maker's logo and a name go through the opacity, as every label. Over the dash's own
        // body the opacity is the light; over clear pixels the desktop blends encoded colour.
        for (over_body, want) in [(true, 0.19), (false, 0.4735)] {
            let print = LogoPrint {
                own_light: 0.4,
                ..LogoPrint::new(0.19, over_body)
            };
            let (style, opacity) = at_light(full, print, false);
            assert_eq!((style.tint, style.text), (ink, ink.into()));
            assert!((opacity - want).abs() < 1e-3, "{opacity}");
            // TJX's logo: an opaque ink at that light in both places, from which the kit makes its
            // own, and the most light the dash allows it.
            let (own, opacity) = at_light(full, print, true);
            assert_eq!((own.tint.a, own.own_light, opacity), (1.0, 0.4, 1.0));
            let light = own.tint.luminance() / ink.luminance();
            assert!((light - 0.19).abs() < 1e-3, "{light}");
        }
        assert_eq!(LogoPrint::new(0.19, true).own_light, OWN_COLOUR_MOST);
        let (_, opacity) = at_light(full, LogoPrint::new(f32::NAN, true), false);
        assert_eq!(opacity, 0.0, "a light that is no number draws nothing");
    }

    #[test]
    fn shy_labels_are_quiet_until_active() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        assert_eq!(shy(true, pal.roles.caution, &pal), pal.roles.caution);
        assert!(shy(false, pal.roles.caution, &pal).a < pal.roles.ink_label.a);
    }

    #[test]
    fn a_logo_image_takes_the_wordmark_ink() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let (shadow, style) = logo_styles(FontId::FALLBACK, LogoVariant::Dial, &pal);
        let ink = pal.roles.ink.with_alpha(215.0 / 255.0);
        assert_eq!(
            style.tint, ink,
            "the dial variant is mono white at alpha 215, image or name"
        );
        assert_eq!(style.text, ink.into());
        let shadow = shadow.expect("the dial variant is engraved");
        assert_eq!(
            shadow.tint,
            pal.roles.oled_black.with_alpha(0.8),
            "a dark copy, never a white one"
        );
        let (none, full) = logo_styles(FontId::FALLBACK, LogoVariant::Full, &pal);
        assert!(none.is_none());
        assert_eq!(full.tint, pal.roles.ink_label);
    }

    #[test]
    fn a_keyline_follows_the_cap_between_its_ends() {
        assert_eq!(keyline_width(12.0), KEYLINE_MIN, "a small label keeps an edge");
        assert!((keyline_width(58.0) - 5.8).abs() < 1.0e-5);
        assert_eq!(keyline_width(200.0), KEYLINE_MAX, "a hero never grows a box");
    }

    #[test]
    fn a_keyline_goes_all_the_way_round() {
        for keyline in [Keyline::Hard, Keyline::Soft] {
            let mut wider = f32::MAX;
            for &(n, k, alpha) in keyline.rings() {
                let sum = (0..n).fold(Vec2::ZERO, |sum, i| {
                    let at = keyline_offset(i, n, 5.0 * k);
                    assert!((at.length() - 5.0 * k).abs() < 1.0e-4);
                    sum + at
                });
                assert!(sum.length() < 1.0e-4, "{keyline:?}: no side is thicker than another");
                assert!(
                    k < wider && alpha <= KEYLINE_ALPHA,
                    "{keyline:?}: the outermost ring first"
                );
                wider = k;
            }
            assert_eq!(keyline.rings().last().map(|r| (r.1, r.2)), Some((1.0, KEYLINE_ALPHA)));
        }
        assert_eq!(
            keyline_offset(0, 0, 5.0),
            Vec2::new(5.0, 0.0),
            "an empty ring divides by nothing"
        );
    }

    #[test]
    fn nano_is_the_floor() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let s = micro_label(&t, FontId::FALLBACK, LabelSize::Nano, &pal, Align::Left, VAlign::CapTop);
        assert!(s.cap >= 12.0 - 1e-3, "{}", s.cap);
    }
}
