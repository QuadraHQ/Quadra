use super::look::Look;
use crate::state::{AppState, Client, Pixels};
use gtk::{gdk, glib};

const READABLE_CONTRAST: f32 = 4.5;
const HIGH_CONTRAST_THEME: &str = "High Contrast";
const MIX_STEP: f32 = 0.04;
const MIX_STEPS: usize = 25;
const PANEL_CONTRAST: f32 = 7.0;
const VISIBLE_CONTRAST: f32 = 3.0;
const PANEL_SATURATION_SHARE: f32 = 0.9;
const HUE_BINS: usize = 24;
const DEGREES_PER_BIN: f32 = 360.0 / HUE_BINS as f32;
const GREY_SPREAD: f32 = 0.06;
const MOSTLY_GREY: f32 = 0.6;
const ACCENT_BINS_AWAY: usize = 3;
const VIVID_ENOUGH: f32 = 0.25;
const GREY_PICTURE_SATURATION: f32 = 0.1;
const LEAST_SATURATION: f32 = 0.12;
const SATURATION_REACH: f32 = 0.2;
const MUDDY_HUES: std::ops::RangeInclusive<f32> = 15.0..=45.0;
const MUDDY_SATURATION: f32 = 0.18;
const OWN_HUE_WEIGHT: f32 = 1.01;
const SHUFFLED_ACCENT_TURNS: [f32; 4] = [30.0, 150.0, 180.0, 210.0];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self::from_rgb8(255, 255, 255);
    pub const BLACK: Self = Self::from_rgb8(0, 0, 0);

    pub const fn from_rgb8(red: u8, green: u8, blue: u8) -> Self {
        Self {
            r: red as f32 / 255.0,
            g: green as f32 / 255.0,
            b: blue as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let color = gdk::RGBA::parse(text.trim()).ok()?;
        Some(Self {
            r: color.red(),
            g: color.green(),
            b: color.blue(),
            a: color.alpha(),
        })
    }

    pub fn hex(self) -> String {
        let byte = |channel: f32| (channel * 255.0).round() as u8;
        format!(
            "#{:02x}{:02x}{:02x}",
            byte(self.r),
            byte(self.g),
            byte(self.b)
        )
    }

    pub fn css(self) -> String {
        let byte = |channel: f32| (channel * 255.0).round();
        format!(
            "rgba({}, {}, {}, {:.3})",
            byte(self.r),
            byte(self.g),
            byte(self.b),
            self.a
        )
    }

    fn luminance(self) -> f32 {
        let linear = |channel: f32| {
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }
}

impl From<Color> for gdk::RGBA {
    fn from(color: Color) -> Self {
        Self::new(color.r, color.g, color.b, color.a)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreeColors {
    pub background: Color,
    pub panels: Color,
    pub accent: Color,
}

impl ThreeColors {
    pub fn chosen(state: &AppState) -> Self {
        let theme = Look::of_theme(state);
        if let Some(colors) = matched_colors(state, theme.dark) {
            return colors;
        }
        let chosen_or = |typed: String, from_theme: Color| {
            Color::parse(&typed).map_or(from_theme, |color| Color { a: 1.0, ..color })
        };
        Self {
            background: chosen_or(state.background_color(), theme.window),
            panels: chosen_or(state.panel_color(), theme.surface),
            accent: chosen_or(state.accent_color(), theme.accent),
        }
    }
}

pub fn replaces_theme_surfaces(state: &AppState) -> bool {
    has_own_background(state) || Color::parse(&state.panel_color()).is_some()
}

fn has_own_background(state: &AppState) -> bool {
    Color::parse(&state.background_color()).is_some()
}

pub fn background_is_replaced(state: &AppState) -> bool {
    has_own_background(state) || matched_colors(state, true).is_some()
}

pub fn uses_high_contrast(state: &AppState) -> bool {
    state.theme() == HIGH_CONTRAST_THEME
}

pub fn readable_on(color: Color, window: Color) -> Color {
    let pole = pole_of(window);
    steps_towards(color, pole)
        .find(|&step| contrast_of(step, window) >= READABLE_CONTRAST)
        .unwrap_or(pole)
}

pub fn visible_edge(look: &Look) -> Color {
    let pole = pole_of(look.window);
    steps_towards(mix(look.surface, pole, 0.2), pole)
        .find(|&step| {
            contrast_of(step, look.window).min(contrast_of(step, look.surface)) >= VISIBLE_CONTRAST
        })
        .unwrap_or(pole)
}

pub fn matched_colors(state: &AppState, is_dark: bool) -> Option<ThreeColors> {
    let shows_a_game = state.selected_client() == Client::Player;
    if uses_high_contrast(state) || !state.adaptive() || !shows_a_game {
        return None;
    }
    let art = state.game_art();
    let shown = art.of(state.picked_game()?.universe_id?)?;
    Some(if is_dark {
        shown.dark_colors
    } else {
        shown.light_colors
    })
}

#[derive(Clone, Copy, Default)]
struct HueShare {
    base: f32,
    vivid: f32,
    base_hues: f32,
    vivid_hues: f32,
    saturations: f32,
}

pub fn from_picture(pixels: &Pixels, is_dark: bool) -> ThreeColors {
    let mut hues = [HueShare::default(); HUE_BINS];
    let mut grey = 0;
    for &[red, green, blue] in &pixels.colors {
        let color = Color::from_rgb8(red, green, blue);
        let most = color.r.max(color.g).max(color.b);
        let spread = most - color.r.min(color.g).min(color.b);
        if spread < GREY_SPREAD {
            grey += 1;
            continue;
        }
        let hue = hsl_of(color).0;
        let share = &mut hues[(hue / DEGREES_PER_BIN) as usize % HUE_BINS];
        let vividness = spread * spread;
        share.base += spread;
        share.vivid += vividness;
        share.base_hues += hue * spread;
        share.vivid_hues += hue * vividness;
        share.saturations += spread * spread / most;
    }
    if hues.iter().all(|hue| hue.base == 0.0) {
        return colors_of_grey(is_dark);
    }

    let around = |bin: usize, share: fn(&HueShare) -> f32| {
        let of_bin = |offset| share(&hues[(bin + offset) % HUE_BINS]);
        of_bin(0) * OWN_HUE_WEIGHT + of_bin(1) + of_bin(HUE_BINS - 1)
    };
    let strongest = |bins: &mut dyn Iterator<Item = usize>, share: &dyn Fn(usize) -> f32| {
        bins.max_by(|&first, &second| share(first).total_cmp(&share(second)))
            .unwrap_or_default()
    };
    let base = strongest(&mut (0..HUE_BINS), &|bin| around(bin, |hue| hue.base));
    let vividness = |bin: usize| hues[bin].vivid;
    let most_vivid = strongest(&mut (0..HUE_BINS), &vividness);
    let is_far = |&bin: &usize| {
        let apart = bin.abs_diff(base);
        apart.min(HUE_BINS - apart) >= ACCENT_BINS_AWAY
    };
    let far_accent = strongest(&mut (0..HUE_BINS).filter(is_far), &vividness);
    let accent = if vividness(far_accent) > vividness(most_vivid) * VIVID_ENOUGH {
        far_accent
    } else {
        most_vivid
    };

    let base_hue = if hues[base].base > 0.0 {
        hues[base].base_hues / hues[base].base
    } else {
        (base as f32 + 0.5) * DEGREES_PER_BIN
    };
    let accent_hue = hues[accent].vivid_hues / hues[accent].vivid;
    let is_mostly_grey = grey as f32 > pixels.colors.len() as f32 * MOSTLY_GREY;
    let own_saturation = around(base, |hue| hue.saturations) / around(base, |hue| hue.base);
    let saturation = if is_mostly_grey {
        GREY_PICTURE_SATURATION
    } else {
        LEAST_SATURATION + SATURATION_REACH * (own_saturation * 1.2).min(1.0)
    };
    let saturation = if MUDDY_HUES.contains(&base_hue) {
        saturation.min(MUDDY_SATURATION)
    } else {
        saturation
    };
    let [background, panels, accent_lightness] = if is_dark {
        [0.075, 0.145, 0.66]
    } else {
        [0.96, 0.89, 0.32]
    };
    ThreeColors {
        background: from_hsl(base_hue, saturation, background),
        panels: from_hsl(base_hue, saturation * PANEL_SATURATION_SHARE, panels),
        accent: from_hsl(accent_hue, 0.85, accent_lightness),
    }
}

fn colors_of_grey(is_dark: bool) -> ThreeColors {
    if is_dark {
        ThreeColors {
            background: Color::from_rgb8(0x10, 0x11, 0x14),
            panels: Color::from_rgb8(0x1c, 0x1e, 0x23),
            accent: Color::from_rgb8(0xc9, 0xcc, 0xd4),
        }
    } else {
        ThreeColors {
            background: Color::from_rgb8(0xf4, 0xf5, 0xf7),
            panels: Color::from_rgb8(0xe1, 0xe3, 0xe8),
            accent: Color::from_rgb8(0x3c, 0x40, 0x4a),
        }
    }
}

pub fn worked_out(colors: ThreeColors, base: Look) -> Look {
    let ThreeColors {
        background, accent, ..
    } = colors;
    let pole = pole_of(background);
    let surface = shown_panels(colors);
    let readable = |color| {
        steps_towards(color, pole)
            .find(|&step| {
                contrast_of(step, background).min(contrast_of(step, surface)) >= READABLE_CONTRAST
            })
            .unwrap_or(pole)
    };
    let raised_by = |amount| mix(surface, pole, amount);

    Look {
        dark: pole == Color::WHITE,
        window: background,
        surface,
        border: raised_by(0.09),
        strong_border: raised_by(0.22),
        text: readable(mix(pole, background, 0.06)),
        dimmed: readable(mix(surface, pole, 0.5)),
        accent,
        on_accent: pole_of(accent),
        accent_text: readable(accent),
        raised: raised_by(0.1),
        hovered: raised_by(0.07),
        pressed: raised_by(0.14),
        field: background,
        edge: base.edge,
        dialog: surface,
        destructive: readable(base.destructive),
        success: readable(base.success),
        warning: readable(base.warning),
        ..base
    }
}

pub fn accent_is_faint(colors: ThreeColors) -> bool {
    [colors.background, shown_panels(colors)]
        .into_iter()
        .any(|behind| contrast_of(colors.accent, behind) < VISIBLE_CONTRAST)
}

fn shown_panels(colors: ThreeColors) -> Color {
    let pole = pole_of(colors.background);
    let needed = contrast_of(pole, colors.background).min(PANEL_CONTRAST);
    steps_towards(colors.panels, colors.background)
        .find(|&step| contrast_of(pole, step) >= needed)
        .unwrap_or(colors.background)
}

pub fn steps_towards(from: Color, to: Color) -> impl Iterator<Item = Color> {
    (0..=MIX_STEPS).map(move |step| mix(from, to, step as f32 * MIX_STEP))
}

pub fn pole_of(color: Color) -> Color {
    if contrast_of(Color::WHITE, color) >= contrast_of(Color::BLACK, color) {
        Color::WHITE
    } else {
        Color::BLACK
    }
}

pub fn contrast_of(first: Color, second: Color) -> f32 {
    let (first, second) = (first.luminance(), second.luminance());
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * amount,
        g: from.g + (to.g - from.g) * amount,
        b: from.b + (to.b - from.b) * amount,
        a: from.a + (to.a - from.a) * amount,
    }
}

pub fn code(colors: ThreeColors) -> String {
    [colors.background, colors.panels, colors.accent]
        .map(Color::hex)
        .join("-")
}

pub fn from_code(text: &str) -> Option<ThreeColors> {
    let words: Vec<&str> = text
        .split(|character: char| !(character.is_ascii_alphanumeric() || character == '#'))
        .collect();
    let has_unmarked_color = words.iter().any(|word| is_surely_a_color(word));
    let mut found = words.into_iter().filter_map(|word| {
        let digits = word.trim_start_matches('#');
        let is_marked = digits.len() < word.len();
        let is_color = match digits.len() {
            3 => is_marked,
            6 => is_marked || is_surely_a_color(word) || (has_unmarked_color && is_number(word)),
            _ => false,
        };
        is_color
            .then(|| Color::parse(&format!("#{digits}")))
            .flatten()
    });
    Some(ThreeColors {
        background: found.next()?,
        panels: found.next()?,
        accent: found.next()?,
    })
}

fn is_surely_a_color(word: &str) -> bool {
    word.len() == 6
        && word.bytes().all(|digit| digit.is_ascii_hexdigit())
        && word.bytes().any(|digit| digit.is_ascii_digit())
        && !is_number(word)
}

fn is_number(word: &str) -> bool {
    word.bytes().all(|digit| digit.is_ascii_digit())
}

pub fn shuffled_at_random() -> ThreeColors {
    shuffled(u64::from(glib::random_int()) << 32 | u64::from(glib::random_int()))
}

pub fn shuffled(random: u64) -> ThreeColors {
    let hue = (random % 360) as f32;
    let turn = SHUFFLED_ACCENT_TURNS[(random >> 16) as usize % SHUFFLED_ACCENT_TURNS.len()];
    let is_dark = !(random >> 32).is_multiple_of(4);
    let accent_hue = hue + turn;
    if is_dark {
        ThreeColors {
            background: from_hsl(hue, 0.3, 0.075),
            panels: from_hsl(hue, 0.27, 0.145),
            accent: from_hsl(accent_hue, 0.82, 0.68),
        }
    } else {
        ThreeColors {
            background: from_hsl(hue, 0.45, 0.96),
            panels: from_hsl(hue, 0.38, 0.89),
            accent: from_hsl(accent_hue, 0.7, 0.32),
        }
    }
}

pub fn hue_of(color: Color) -> f32 {
    let Color { r, g, b, .. } = color;
    let most = r.max(g).max(b);
    let spread = most - r.min(g).min(b);
    let sixth = if spread <= f32::EPSILON {
        0.0
    } else if most == r {
        ((g - b) / spread).rem_euclid(6.0)
    } else if most == g {
        (b - r) / spread + 2.0
    } else {
        (r - g) / spread + 4.0
    };
    sixth * 60.0
}

fn hsl_of(color: Color) -> (f32, f32, f32) {
    let Color { r, g, b, .. } = color;
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let spread = most - least;
    let lightness = f32::midpoint(most, least);
    if spread <= f32::EPSILON {
        return (0.0, 0.0, lightness);
    }
    let saturation = spread / (1.0 - (2.0 * lightness - 1.0).abs());
    (hue_of(color), saturation.min(1.0), lightness)
}

fn from_hsl(hue: f32, saturation: f32, lightness: f32) -> Color {
    let reach = saturation * lightness.min(1.0 - lightness);
    let channel = |offset: f32| {
        let position = (offset + hue / 30.0).rem_euclid(12.0);
        let value = lightness - reach * (position - 3.0).min(9.0 - position).clamp(-1.0, 1.0);
        (value * 255.0).round() as u8
    };
    Color::from_rgb8(channel(0.0), channel(8.0), channel(4.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::themes;

    fn next_random(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (*seed ^ (*seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    fn random_color(seed: &mut u64) -> Color {
        let [red, green, blue, ..] = next_random(seed).to_le_bytes();
        Color::from_rgb8(red, green, blue)
    }

    fn assert_readable(look: &Look, name: &str) {
        for behind in [look.window, look.surface] {
            for (role, color) in [
                ("text", look.text),
                ("small text", look.dimmed),
                ("accent as text", look.accent_text),
            ] {
                let reached = contrast_of(color, behind);
                assert!(reached >= READABLE_CONTRAST, "{name}: {role} is {reached}");
            }
        }
        let reached = contrast_of(look.on_accent, look.accent);
        assert!(
            reached >= READABLE_CONTRAST,
            "{name}: on accent is {reached}"
        );
    }

    #[test]
    fn every_theme_is_readable() {
        for theme in themes::bundled() {
            assert_readable(&theme.look, &theme.name);
        }
    }

    #[test]
    fn any_three_colors_are_readable() {
        let mut seed = 60_30_10;
        let extremes = [
            [Color::BLACK, Color::WHITE, Color::BLACK],
            [Color::WHITE, Color::BLACK, Color::WHITE],
            [Color::BLACK; 3],
            [Color::WHITE; 3],
            [Color::from_rgb8(0x77, 0x77, 0x77); 3],
        ];
        let random: Vec<_> = (0..2_000)
            .map(|_| std::array::from_fn(|_| random_color(&mut seed)))
            .collect();
        for [background, panels, accent] in extremes.into_iter().chain(random) {
            let colors = ThreeColors {
                background,
                panels,
                accent,
            };
            for dark in [true, false] {
                let look = worked_out(colors, Look::fallback(dark));
                assert_readable(&look, &code(colors));
                let edge = visible_edge(&look);
                for behind in [look.window, look.surface] {
                    assert!(contrast_of(edge, behind) >= VISIBLE_CONTRAST);
                }
                for status in [look.destructive, look.success, look.warning] {
                    assert!(contrast_of(status, look.window) >= READABLE_CONTRAST);
                }
            }
        }
    }

    fn picture(pixel: impl Fn(usize) -> [u8; 3]) -> Pixels {
        let (width, height) = (64, 36);
        Pixels {
            width,
            height,
            colors: (0..width * height).map(|at| pixel(at % width)).collect(),
        }
    }

    #[test]
    fn an_orange_picture_with_some_blue_gives_an_orange_base_and_a_blue_accent() {
        let sunset = picture(|x| {
            if x < 48 {
                [230, 130, 30]
            } else {
                [40, 90, 230]
            }
        });
        for is_dark in [true, false] {
            let colors = from_picture(&sunset, is_dark);
            let base = hsl_of(colors.background).0;
            let accent = hsl_of(colors.accent).0;
            assert!((15.0..50.0).contains(&base), "{base}");
            assert!((200.0..250.0).contains(&accent), "{accent}");
            assert_readable(&worked_out(colors, Look::fallback(is_dark)), "sunset");
        }
    }

    #[test]
    fn warm_pictures_do_not_turn_to_mud() {
        let desert = from_picture(&picture(|_| [220, 140, 40]), true);
        assert!(hsl_of(desert.background).1 <= MUDDY_SATURATION + 0.03);
    }

    #[test]
    fn a_grey_picture_gives_grey_colors() {
        let fog = picture(|x| [x as u8 * 3; 3]);
        assert_eq!(code(from_picture(&fog, true)), "#101114-#1c1e23-#c9ccd4");
        assert!(from_picture(&fog, false).background.luminance() > 0.8);
    }

    #[test]
    fn a_code_reads_back_as_the_same_colors() {
        let mut seed = 7;
        for _ in 0..200 {
            let colors = shuffled(next_random(&mut seed));
            assert_eq!(from_code(&code(colors)), Some(colors));
        }
    }

    #[test]
    fn three_colors_are_found_in_pasted_text() {
        let expected = from_code("#0f1117-#1b1e2a-#a78bfa");
        assert!(expected.is_some());
        for text in [
            "https://coolors.co/0f1117-1b1e2a-a78bfa",
            "background: #0f1117; panels: #1b1e2a; accent: #A78BFA;",
        ] {
            assert_eq!(from_code(text), expected, "{text}");
        }
        for text in [
            "",
            "#fff",
            "#0f1117-#1b1e2a-#a78b",
            "a decade of facade effect accede",
            "orders 202406, 123456 and 000000",
        ] {
            assert_eq!(from_code(text), None, "{text}");
        }
    }

    #[test]
    fn a_pasted_palette_may_have_colors_made_of_numbers_only() {
        assert_eq!(
            from_code("https://coolors.co/264653-2a9d8f-e9c46a"),
            from_code("#264653-#2a9d8f-#e9c46a")
        );
        assert!(from_code("#264653-#2a9d8f-#e9c46a").is_some());
    }

    #[test]
    fn a_theme_and_accent_chosen_before_look_the_same() {
        let state = AppState::default();
        state.set_theme("Niko");
        let theme = Look::of_theme(&state);
        assert_eq!(Look::of(&state).window, theme.window);
        assert_eq!(Look::of(&state).surface, theme.surface);
        state.set_accent_color("#4b55d6");
        let look = Look::of(&state);
        assert_eq!(look.surface, theme.surface);
        assert_eq!(look.text, theme.text);
        assert_eq!(look.accent.hex(), "#4b55d6");
    }

    #[test]
    fn a_half_typed_color_keeps_the_theme() {
        let state = AppState::default();
        state.set_background_color("#12");
        assert!(!replaces_theme_surfaces(&state));
        assert_eq!(Look::of(&state).window, Look::of_theme(&state).window);
    }
}
