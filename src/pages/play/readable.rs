use super::art::{CORNER_REACH, part_shaped_like, shade_left_at};
use crate::components::look::Look;
use crate::components::palette::{Color, contrast_of, mix};
use crate::state::Pixels;
use gtk::graphene::Rect;

const LIGHT_INK: Color = Color::from_rgb8(0xf6, 0xf6, 0xf6);
const DARK_SHADE: Color = Color::from_rgb8(0x0c, 0x0c, 0x0e);
const NAME_CONTRAST: f32 = 3.3;
const LINE_CONTRAST: f32 = 5.6;
const LETTERS_SHARE: f32 = 0.42;
const LEAST_CORNER_SHARE: f32 = 0.12;
const WEAKEST_CORNER: f32 = 0.35;
const STRONGEST_CORNER: f32 = 0.94;
const STRENGTH_STEP: f32 = 0.02;
const ROOM_AROUND_TEXT: f32 = 6.0;
const IGNORED_SHARE: f32 = 0.004;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inks {
    pub ink: Color,
    pub shade: Color,
}

pub struct Behind<'a> {
    pub sample: &'a Pixels,
    pub page: (f32, f32),
    pub name: Rect,
    pub line: Rect,
}

pub fn readable_inks(behind: &Behind, look: &Look) -> Inks {
    let own = Inks {
        ink: look.text,
        shade: look.window,
    };
    let with_own = corner_strength(behind, own);
    let light = Inks {
        ink: LIGHT_INK,
        shade: DARK_SHADE,
    };
    let (inks, strength) = match (!look.dark).then(|| corner_strength(behind, light)) {
        Some(with_light) if with_light < with_own => (light, with_light),
        _ => (own, with_own),
    };
    let strength = strength.clamp(WEAKEST_CORNER, STRONGEST_CORNER);
    Inks {
        ink: inks.ink,
        shade: inks.shade.with_alpha(strength),
    }
}

fn corner_strength(behind: &Behind, inks: Inks) -> f32 {
    [(&behind.name, NAME_CONTRAST), (&behind.line, LINE_CONTRAST)]
        .into_iter()
        .map(|(text, contrast)| {
            let hardest = hardest(&colors_behind(behind, text), inks.ink);
            corner_needed(needed(hardest, inks, contrast), text, behind.page)
        })
        .fold(0.0, f32::max)
}

fn colors_behind(behind: &Behind, text: &Rect) -> Vec<Color> {
    let sample = behind.sample;
    let (width, height) = (sample.width as f32, sample.height as f32);
    let part = part_shaped_like(behind.page, (width, height));
    let area = text.inset_r(-ROOM_AROUND_TEXT, -ROOM_AROUND_TEXT);
    let column = |x: f32| {
        let share = part.x() + x / behind.page.0.max(1.0) * part.width();
        (share * width).clamp(0.0, width - 1.0) as usize
    };
    let line = |y: f32| {
        let share = part.y() + y / behind.page.1.max(1.0) * part.height();
        (share * height).clamp(0.0, height - 1.0) as usize
    };
    let columns = column(area.x())..=column(area.x() + area.width());
    (line(area.y())..=line(area.y() + area.height()))
        .flat_map(|y| columns.clone().map(move |x| y * sample.width + x))
        .map(|at| sample.colors[at])
        .map(|[red, green, blue]| Color::from_rgb8(red, green, blue))
        .collect()
}

fn hardest(behind: &[Color], ink: Color) -> Option<Color> {
    let mut contrasts: Vec<(f32, Color)> = behind
        .iter()
        .map(|&color| (contrast_of(ink, color), color))
        .collect();
    contrasts.sort_by(|first, second| first.0.total_cmp(&second.0));
    let ignored = (contrasts.len() as f32 * IGNORED_SHARE) as usize;
    contrasts.get(ignored).map(|(_, color)| *color)
}

fn needed(behind: Option<Color>, Inks { ink, shade }: Inks, contrast: f32) -> f32 {
    let Some(behind) = behind else {
        return 0.0;
    };
    let steps = (1.0 / STRENGTH_STEP) as usize;
    (0..=steps)
        .map(|step| step as f32 * STRENGTH_STEP)
        .find(|&strength| contrast_of(ink, mix(behind, shade, strength)) >= contrast)
        .unwrap_or(1.0)
}

fn corner_needed(needed: f32, text: &Rect, (width, height): (f32, f32)) -> f32 {
    let across = (text.x() + text.width()) / width.max(1.0);
    let up = 1.0 - text.y() / height.max(1.0);
    let share_there = shade_left_at((across / CORNER_REACH.0).hypot(up / CORNER_REACH.1));
    let left_for_the_corner = 1.0 - (1.0 - needed) / (1.0 - LETTERS_SHARE);
    left_for_the_corner.max(0.0) / share_there.max(LEAST_CORNER_SHARE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inks_on(color: [u8; 3], is_dark: bool) -> Inks {
        let sample = Pixels {
            width: 128,
            height: 72,
            colors: vec![color; 128 * 72],
        };
        let behind = Behind {
            sample: &sample,
            page: (1200.0, 700.0),
            name: Rect::new(28.0, 420.0, 300.0, 60.0),
            line: Rect::new(28.0, 500.0, 200.0, 20.0),
        };
        readable_inks(&behind, &Look::fallback(is_dark))
    }

    #[test]
    fn bright_art_gets_a_stronger_shade_than_dark_art() {
        let on_snow = inks_on([250, 250, 250], true);
        let on_night = inks_on([10, 10, 14], true);
        assert!(on_snow.shade.a > on_night.shade.a);
        assert_eq!(on_night.shade.a, WEAKEST_CORNER);
    }

    #[test]
    fn a_light_theme_writes_in_white_on_dark_art() {
        assert_eq!(inks_on([10, 10, 14], false).ink, LIGHT_INK);
        assert_ne!(inks_on([250, 250, 250], false).ink, LIGHT_INK);
    }
}
