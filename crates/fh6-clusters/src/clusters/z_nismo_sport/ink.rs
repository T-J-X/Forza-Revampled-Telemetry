//! The board's colours in the kit's light.
//!
//! The board's picture mixes encoded values and the kit mixes light, so an opacity of the board is
//! never used as it is: 0.55 there is 0.27 of the light. [`Ink`] lays colours over each other the
//! board's way and hands the kit the result, opaque.
use fh6_kit::Color;

/// Layers of the board over black, as encoded red, green and blue (0 to 1).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Ink([f32; 3]);

impl Ink {
    /// `rgb` at opacity `alpha`, over black.
    #[must_use]
    pub fn new(rgb: u32, alpha: f32) -> Self {
        Self::default().with(rgb, alpha)
    }

    /// The same with `rgb` at opacity `alpha` on top.
    #[must_use]
    pub fn with(self, rgb: u32, alpha: f32) -> Self {
        let [_, r, g, b] = rgb.to_be_bytes().map(|c| f32::from(c) / 255.0);
        let a = alpha.clamp(0.0, 1.0);
        let [r0, g0, b0] = self.0;
        Self([r0 + (r - r0) * a, g0 + (g - g0) * a, b0 + (b - b0) * a])
    }

    /// The colour for the kit.
    #[must_use]
    pub fn color(self) -> Color {
        let [r, g, b] = self.0;
        Color::srgb(r, g, b, 1.0)
    }
}

/// `rgb` at opacity `alpha` over black, for the kit.
#[must_use]
pub(super) fn board(rgb: u32, alpha: f32) -> Color {
    Ink::new(rgb, alpha).color()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_mixes_encoded_values_like_the_boards_picture() {
        assert_eq!(board(0xFF_FFFF, 1.0), Color::WHITE);
        assert_eq!(board(0xFF_FFFF, 0.0), Color::BLACK);
        assert_eq!(board(0xFF_FFFF, 0.55).to_srgb8(), [140, 140, 140, 255]);
        // White at 0.7 over the dark groove at 0.95, worked out by hand: 0.7 * 241 + 0.3 * 56.
        assert_eq!(
            Ink::new(0x3B_3536, 0.95).with(0xF1_F1F4, 0.70).color().to_srgb8()[0],
            186
        );
    }

    #[test]
    fn half_an_opacity_is_a_quarter_of_the_light() {
        let light = board(0xFF_FFFF, 0.55).luminance();
        assert!((light - 0.263).abs() < 0.002, "{light}");
    }
}
