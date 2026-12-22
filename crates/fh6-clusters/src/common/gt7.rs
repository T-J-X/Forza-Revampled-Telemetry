//! What Gran Turismo 7's dashes share (`Gt7CockpitPro`, `Gt7HoodPro`).
use fh6_kit::Color;

/// The lit run of GT7's rev strip near the top of the revs, `#C84F70` on its Bonnet View still
/// (`gt7_hood_pro/RESEARCH.md`, point 12).
const RED_PINK: [u8; 3] = [200, 79, 112];

/// GT7's red-pink at relative luminance `light`: the strip's run while the limiter holds, at 60% of
/// its light at the shift point (Lead · Design, 2026-12-22, ruling 277).
#[must_use]
pub fn red_pink(light: f32) -> Color {
    let [r, g, b] = RED_PINK;
    let pink = Color::srgb8(r, g, b, 255);
    pink.intensity(light / pink.luminance())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pink_has_the_light_it_is_asked_for_and_keeps_its_hue() {
        for light in [0.1, 0.214, 0.274] {
            let c = red_pink(light);
            assert!((c.luminance() - light).abs() < 1e-4, "{light}: {}", c.luminance());
            // Between GT7's red and white: red leads, and blue stays over green.
            assert!(c.r > c.b && c.b > c.g && c.r <= 1.0, "{light}: {c:?}");
        }
    }
}
