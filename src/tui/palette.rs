use crate::state::TuiAccent;
use ratatui::style::Color;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn lerp(self, other: Rgb, amount: f32) -> Rgb {
        let mix = |from: u8, to: u8| {
            (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
        };
        Rgb(
            mix(self.0, other.0),
            mix(self.1, other.1),
            mix(self.2, other.2),
        )
    }

    pub fn scale(self, factor: f32) -> Rgb {
        let scaled = |channel: u8| (f32::from(channel) * factor).clamp(0.0, 255.0) as u8;
        Rgb(scaled(self.0), scaled(self.1), scaled(self.2))
    }

    pub fn color(self) -> Color {
        Color::Rgb(self.0, self.1, self.2)
    }
}

const OPAQUE_BACKGROUND: Rgb = Rgb(0x16, 0x13, 0x1f);
const OPAQUE_TEXT: Rgb = Rgb(0xe6, 0xe3, 0xee);
const DIM_TEXT: Rgb = Rgb(0x9a, 0x96, 0xa6);
const ERROR_TEXT: Rgb = Rgb(0xff, 0x55, 0x55);
const HIGHLIGHT_AMOUNT: f32 = 0.75;

#[derive(Clone, Copy)]
pub struct Palette {
    pub top: Rgb,
    pub bottom: Rgb,
    pub background: Color,
    pub text: Color,
    pub dim: Color,
    pub error: Color,
    pub highlight: Color,
}

impl Palette {
    pub fn new(accent: TuiAccent, transparent: bool) -> Self {
        let (top, bottom) = gradient(accent);
        let (background, text) = if transparent {
            (Color::Reset, Color::Reset)
        } else {
            (OPAQUE_BACKGROUND.color(), OPAQUE_TEXT.color())
        };
        Self {
            top,
            bottom,
            background,
            text,
            dim: DIM_TEXT.color(),
            error: ERROR_TEXT.color(),
            highlight: top.lerp(bottom, HIGHLIGHT_AMOUNT).color(),
        }
    }
}

fn gradient(accent: TuiAccent) -> (Rgb, Rgb) {
    match accent {
        TuiAccent::Quadra => (Rgb(0x6c, 0x1d, 0xb4), Rgb(0xff, 0x4f, 0x68)),
        TuiAccent::Ocean => (Rgb(0x1d, 0x4e, 0xd8), Rgb(0x22, 0xd3, 0xee)),
        TuiAccent::Forest => (Rgb(0x16, 0x7a, 0x4a), Rgb(0xa3, 0xe6, 0x35)),
        TuiAccent::Sunset => (Rgb(0xdc, 0x26, 0x26), Rgb(0xfb, 0xbf, 0x24)),
        TuiAccent::Mono => (Rgb(0x70, 0x70, 0x70), Rgb(0xf0, 0xf0, 0xf0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Choice;

    #[test]
    fn transparent_palette_uses_the_terminals_own_colors() {
        let palette = Palette::new(TuiAccent::Quadra, true);
        assert_eq!(palette.background, Color::Reset);
        assert_eq!(palette.text, Color::Reset);
    }

    #[test]
    fn opaque_palette_fills_with_a_color() {
        let palette = Palette::new(TuiAccent::Quadra, false);
        assert_ne!(palette.background, Color::Reset);
    }

    #[test]
    fn every_accent_has_a_distinct_gradient() {
        let gradients: Vec<_> = TuiAccent::ALL
            .iter()
            .map(|accent| gradient(*accent))
            .collect();
        for (index, gradient) in gradients.iter().enumerate() {
            assert!(!gradients[..index].contains(gradient));
        }
    }

    #[test]
    fn lerp_reaches_both_ends() {
        let (from, to) = (Rgb(0, 0, 0), Rgb(200, 100, 50));
        assert_eq!(from.lerp(to, 0.0), from);
        assert_eq!(from.lerp(to, 1.0), to);
    }
}
