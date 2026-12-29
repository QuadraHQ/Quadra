use super::motion::gliding;
use super::palette::{ThreeColors, worked_out};
use super::style::Look;
use iced::Color;

const SHIFTS_FOR: f32 = 0.82;
const PANELS_WAIT: f32 = 0.09;
const ACCENT_WAITS: f32 = 0.18;
const TURNS_OVER_FOR: f32 = 0.7;
const NEARLY_GREY: f32 = 0.012;
const CHROMA_KEPT: f32 = 0.96;
const ROUNDING: f32 = 0.0005;

#[derive(Debug, Clone, Copy)]
struct Oklab {
    lightness: f32,
    a: f32,
    b: f32,
}

impl Oklab {
    fn of(color: Color) -> Self {
        let [red, green, blue, _] = color.into_linear();
        let long = (0.412_221_46 * red + 0.536_332_55 * green + 0.051_445_995 * blue).cbrt();
        let medium = (0.211_903_5 * red + 0.680_699_5 * green + 0.107_396_96 * blue).cbrt();
        let short = (0.088_302_46 * red + 0.281_718_85 * green + 0.629_978_7 * blue).cbrt();
        Self {
            lightness: 0.210_454_26 * long + 0.793_617_8 * medium - 0.004_072_047 * short,
            a: 1.977_998_5 * long - 2.428_592_2 * medium + 0.450_593_7 * short,
            b: 0.025_904_037 * long + 0.782_771_77 * medium - 0.808_675_77 * short,
        }
    }

    fn chroma(self) -> f32 {
        self.a.hypot(self.b)
    }

    fn linear(self) -> [f32; 3] {
        let Self { lightness, a, b } = self;
        let long = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let medium = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let short = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        [
            4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short,
            -1.268_438 * long + 2.609_757_4 * medium - 0.341_319_38 * short,
            -0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short,
        ]
    }

    fn shown(mut self) -> Color {
        let fits = |light: [f32; 3]| {
            light
                .iter()
                .all(|it| (-ROUNDING..=1.0 + ROUNDING).contains(it))
        };
        while !fits(self.linear()) && self.chroma() > ROUNDING {
            self.a *= CHROMA_KEPT;
            self.b *= CHROMA_KEPT;
        }
        let [red, green, blue] = self.linear().map(|light| light.clamp(0.0, 1.0));
        Color::from_linear_rgba(red, green, blue, 1.0)
    }
}

fn between(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn mix_straight(from: Color, to: Color, share: f32) -> Color {
    let (start, end) = (Oklab::of(from), Oklab::of(to));
    let mixed = Oklab {
        lightness: between(start.lightness, end.lightness, share),
        a: between(start.a, end.a, share),
        b: between(start.b, end.b, share),
    };
    Color {
        a: between(from.a, to.a, share),
        ..mixed.shown()
    }
}

fn shift_around_the_wheel(from: Color, to: Color, share: f32) -> Color {
    if share <= 0.0 {
        return from;
    }
    if share >= 1.0 {
        return to;
    }
    let (start, end) = (Oklab::of(from), Oklab::of(to));
    if start.chroma().min(end.chroma()) < NEARLY_GREY {
        return mix_straight(from, to, share);
    }
    let hue = start.b.atan2(start.a);
    let turn = end.b.atan2(end.a) - hue;
    let shortest = turn - (turn / std::f32::consts::TAU).round() * std::f32::consts::TAU;
    let hue = hue + shortest * share;
    let chroma = between(start.chroma(), end.chroma(), share);
    Oklab {
        lightness: between(start.lightness, end.lightness, share),
        a: chroma * hue.cos(),
        b: chroma * hue.sin(),
    }
    .shown()
}

fn three_colors_of(look: &Look) -> ThreeColors {
    ThreeColors {
        background: look.window,
        panels: look.surface,
        accent: look.accent,
    }
}

pub struct ColorShift {
    from: Look,
    to: Look,
    first: Look,
    last: Look,
}

impl ColorShift {
    pub fn between(from: Look, to: Look) -> Self {
        Self {
            from,
            to,
            first: worked_out(three_colors_of(&from), to),
            last: worked_out(three_colors_of(&to), to),
        }
    }

    pub fn target(&self) -> Look {
        self.to
    }

    pub fn at(&self, time_share: f32) -> Look {
        if time_share >= 1.0 {
            return self.to;
        }
        if self.from.dark != self.to.dark {
            let share = gliding(time_share / TURNS_OVER_FOR);
            return self
                .to
                .with_colors(|of| mix_straight(of(&self.from), of(&self.to), share));
        }
        let (from, to) = (three_colors_of(&self.from), three_colors_of(&self.to));
        let after = |wait: f32| gliding((time_share - wait) / SHIFTS_FOR);
        let colors = ThreeColors {
            background: shift_around_the_wheel(from.background, to.background, after(0.0)),
            panels: shift_around_the_wheel(from.panels, to.panels, after(PANELS_WAIT)),
            accent: shift_around_the_wheel(from.accent, to.accent, after(ACCENT_WAITS)),
        };
        let look = worked_out(colors, self.to);
        let share = gliding(time_share);
        self.to.with_colors(|of| {
            let own = |channel: fn(Color) -> f32| {
                let before = channel(of(&self.from)) - channel(of(&self.first));
                let after = channel(of(&self.to)) - channel(of(&self.last));
                (channel(of(&look)) + between(before, after, share)).clamp(0.0, 1.0)
            };
            Color {
                r: own(|color| color.r),
                g: own(|color| color.g),
                b: own(|color| color.b),
                a: own(|color| color.a),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::imported_theme::hex;
    use crate::components::palette::{contrast_of, shuffled};
    use iced::color;

    fn look(random: u64) -> Look {
        let colors = shuffled(random.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        worked_out(colors, Look::fallback(true))
    }

    fn is_close(first: Color, second: Color) -> bool {
        let [first, second] = [first, second].map(Color::into_rgba8);
        first
            .iter()
            .zip(second)
            .all(|(one, other)| one.abs_diff(other) <= 1)
    }

    #[test]
    fn colors_survive_the_way_there_and_back() {
        for random in 0..100 {
            for color in [look(random).window, look(random).accent] {
                assert!(is_close(Oklab::of(color).shown(), color), "{}", hex(color));
            }
        }
    }

    #[test]
    fn blue_turns_orange_through_pink_instead_of_grey() {
        let (blue, orange) = (color!(0x5f96f2), color!(0xf29b5f));
        for step in 0..=10 {
            let color = shift_around_the_wheel(blue, orange, step as f32 / 10.0);
            assert!(Oklab::of(color).chroma() > 0.1, "{}", hex(color));
        }
    }

    #[test]
    fn a_shift_starts_and_ends_on_its_looks_and_stays_readable_between() {
        let looks: Vec<Look> = (0..40).map(look).collect();
        for pair in looks.windows(2).filter(|pair| pair[0].dark == pair[1].dark) {
            let shift = ColorShift::between(pair[0], pair[1]);
            assert!(is_close(shift.at(0.0).window, pair[0].window));
            assert!(is_close(shift.at(0.0).text, pair[0].text));
            assert_eq!(shift.at(1.0), pair[1]);
            for step in 0..=20 {
                let look = shift.at(step as f32 / 20.0);
                for behind in [look.window, look.surface] {
                    assert!(contrast_of(look.text, behind) >= 4.4);
                }
            }
        }
    }
}
