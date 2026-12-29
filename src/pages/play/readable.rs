use super::art::part_shaped_like;
use crate::components::palette::{contrast_of, mix};
use crate::components::style::{Look, luminance};
use crate::components::wrapper::{Wrapper, wrapped};
use crate::quadra::Message;
use iced::advanced::layout::Layout;
use iced::advanced::{Shell, mouse};
use iced::{Color, Element, Event, Rectangle, Size, color, window};
use image::RgbaImage;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

pub type CornerSpot = Rc<Cell<Option<Color>>>;

const LIGHT_INK: Color = color!(0xf6f6f6);
const DARK_SHADE: Color = color!(0x0c0c0e);
const NAME_CONTRAST: f32 = 3.3;
const LINE_CONTRAST: f32 = 5.6;
const LETTERS_SHARE: f32 = 0.42;
pub const CORNER_REACH: (f32, f32) = (1.06, 1.12);
const LEAST_CORNER_SHARE: f32 = 0.12;
const WEAKEST_CORNER: f32 = 0.35;
const STRONGEST_CORNER: f32 = 0.94;
const DISPLAY_GAMMA: f32 = 2.2;
const DARK_BELOW: f32 = 0.18;
const STRENGTH_STEP: f32 = 0.02;
const ROOM_AROUND_TEXT: f32 = 6.0;
const IGNORED_SHARE: f32 = 0.004;
const PATH_TO_TEXTS: [usize; 3] = [0, 1, 0];

#[derive(Clone)]
pub struct Behind {
    pub sample: Arc<RgbaImage>,
    pub page: Size,
    pub corner: CornerSpot,
}

struct Readable<'a> {
    content: Element<'a, Message>,
    look: Look,
    behind: Option<Behind>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Inks {
    ink: Color,
    shade: Color,
}

#[derive(Clone, PartialEq)]
struct Situation {
    sample: usize,
    page: Size,
    name: Rectangle,
    line: Rectangle,
    own: Inks,
}

#[derive(Default)]
struct Reading {
    situation: Option<Situation>,
    ink: Option<Color>,
    corner: Option<Color>,
}

pub fn readable<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
    behind: Option<Behind>,
) -> Element<'a, Message> {
    wrapped(Readable {
        content: content.into(),
        look,
        behind,
    })
}

fn colors_behind(sample: &RgbaImage, page: Size, area: Rectangle) -> Vec<Color> {
    let (width, height) = sample.dimensions();
    let part = part_shaped_like(page, Size::new(width as f32, height as f32));
    let area = area.expand(ROOM_AROUND_TEXT);
    let column = |x: f32| {
        let share = part.x + x / page.width.max(1.0) * part.width;
        (share * width as f32).clamp(0.0, width as f32 - 1.0) as u32
    };
    let line = |y: f32| {
        let share = part.y + y / page.height.max(1.0) * part.height;
        (share * height as f32).clamp(0.0, height as f32 - 1.0) as u32
    };
    let columns = column(area.x)..=column(area.x + area.width);
    let lines = line(area.y)..=line(area.y + area.height);
    lines
        .flat_map(|y| columns.clone().map(move |x| sample.get_pixel(x, y).0))
        .map(|[red, green, blue, _]| Color::from_rgb8(red, green, blue))
        .collect()
}

fn hardest(behind: &[Color], ink: Color) -> Option<Color> {
    let mut contrasts: Vec<(f32, Color)> = behind
        .iter()
        .map(|&color| (contrast_of(ink, color), color))
        .collect();
    let at = (contrasts.len() as f32 * IGNORED_SHARE) as usize;
    if at >= contrasts.len() {
        return None;
    }
    let (_, (_, hardest), _) =
        contrasts.select_nth_unstable_by(at, |first, second| first.0.total_cmp(&second.0));
    Some(*hardest)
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

pub fn corner_share(across: f32, up: f32) -> f32 {
    let distance = (across / CORNER_REACH.0)
        .hypot(up / CORNER_REACH.1)
        .min(1.0);
    1.0 - distance.powi(3) * (distance * (6.0 * distance - 15.0) + 10.0)
}

fn corner_needed(needed: f32, text: Rectangle, page: Size) -> f32 {
    let share_there = corner_share(
        (text.x + text.width) / page.width.max(1.0),
        1.0 - text.y / page.height.max(1.0),
    );
    let left_for_the_corner = 1.0 - (1.0 - needed) / (1.0 - LETTERS_SHARE);
    left_for_the_corner.max(0.0) / share_there.max(LEAST_CORNER_SHARE)
}

fn inks_and_corner(sample: &RgbaImage, situation: &Situation) -> (Inks, f32) {
    let page = situation.page;
    let texts = [
        (situation.name, NAME_CONTRAST),
        (situation.line, LINE_CONTRAST),
    ]
    .map(|(area, contrast)| (area, contrast, colors_behind(sample, page, area)));
    let strength = |inks: Inks| {
        texts
            .iter()
            .fold(0.0_f32, |strongest, (area, contrast, behind)| {
                let needed = needed(hardest(behind, inks.ink), inks, *contrast);
                strongest.max(corner_needed(needed, *area, page))
            })
    };
    let own = situation.own;
    let with_own = strength(own);
    let is_light_theme = luminance(own.ink) < luminance(own.shade);
    if is_light_theme {
        let light = Inks {
            ink: LIGHT_INK,
            shade: DARK_SHADE,
        };
        let with_light = strength(light);
        if with_light < with_own {
            return (light, with_light);
        }
    }
    (own, with_own)
}

pub fn gamma_of_shade(shade: Color) -> f32 {
    if luminance(shade) < DARK_BELOW {
        DISPLAY_GAMMA
    } else {
        1.0
    }
}

pub fn blended_in_light(opacity: f32, shade: Color) -> f32 {
    1.0 - (1.0 - opacity).powf(gamma_of_shade(shade))
}

pub fn shade_under(look: Look, ink: Color) -> Color {
    if !look.dark && ink == LIGHT_INK {
        DARK_SHADE
    } else {
        look.window
    }
}

pub(super) fn texts_in(layout: Layout<'_>) -> Option<(Rectangle, Rectangle)> {
    let mut texts = layout;
    for position in PATH_TO_TEXTS {
        texts = texts.children().nth(position)?;
    }
    let mut parts = texts.children();
    let name = parts.next()?.children().next()?.bounds();
    let line = parts.next()?.bounds();
    Some((name, line))
}

impl Reading {
    fn read(&mut self, sample: &RgbaImage, situation: Situation) {
        if self.situation.as_ref() == Some(&situation) {
            return;
        }
        let (Inks { ink, shade }, strength) = inks_and_corner(sample, &situation);
        let strength = strength.clamp(WEAKEST_CORNER, STRONGEST_CORNER);
        self.ink = Some(ink);
        self.corner = Some(shade.scale_alpha(strength));
        self.situation = Some(situation);
    }
}

impl<'a> Wrapper<'a> for Readable<'a> {
    type State = Reading;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> Reading {
        Reading::default()
    }

    fn event(
        &mut self,
        reading: &mut Reading,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _shell: &mut Shell<'_, Message>,
    ) {
        if !matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            return;
        }
        let (Some(behind), Some((name, line))) = (&self.behind, texts_in(layout)) else {
            *reading = Reading::default();
            return;
        };
        let left = layout.bounds().x;
        let in_page = |area: Rectangle| Rectangle {
            x: area.x - left,
            ..area
        };
        reading.read(
            &behind.sample,
            Situation {
                sample: Arc::as_ptr(&behind.sample) as usize,
                page: behind.page,
                name: in_page(name),
                line: in_page(line),
                own: Inks {
                    ink: self.look.text,
                    shade: self.look.window,
                },
            },
        );
        behind.corner.set(reading.corner);
    }

    fn ink(&self, reading: &Reading) -> Option<Color> {
        reading.ink
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Point;

    const DARK_TEXT: Inks = Inks {
        ink: color!(0x202020),
        shade: color!(0xf6f2ea),
    };
    const LIGHT_TEXT: Inks = Inks {
        ink: color!(0xf0f0f0),
        shade: color!(0x101014),
    };

    fn ink_over(sample: &RgbaImage, own: Inks) -> Color {
        let situation = Situation {
            sample: 0,
            page: Size::new(1116.0, 708.0),
            name: Rectangle::new(Point::new(28.0, 300.0), Size::new(400.0, 60.0)),
            line: Rectangle::new(Point::new(28.0, 385.0), Size::new(160.0, 20.0)),
            own,
        };
        inks_and_corner(sample, &situation).0.ink
    }

    fn picture(left: u8, right: u8) -> RgbaImage {
        RgbaImage::from_fn(128, 72, |x, _| {
            let shade = if x < 80 { left } else { right };
            image::Rgba([shade, shade, shade, 255])
        })
    }

    #[test]
    fn a_light_theme_writes_white_on_dark_art() {
        assert_eq!(ink_over(&picture(10, 10), DARK_TEXT), LIGHT_INK);
        assert_eq!(ink_over(&picture(250, 250), DARK_TEXT), DARK_TEXT.ink);
    }

    #[test]
    fn only_what_is_behind_the_text_counts() {
        assert_eq!(ink_over(&picture(250, 0), DARK_TEXT), DARK_TEXT.ink);
        assert_eq!(ink_over(&picture(10, 255), DARK_TEXT), LIGHT_INK);
    }

    #[test]
    fn dark_themes_keep_their_text() {
        assert_eq!(ink_over(&picture(255, 255), LIGHT_TEXT), LIGHT_TEXT.ink);
    }

    #[test]
    fn the_corner_is_full_in_the_corner_and_never_has_an_edge() {
        assert_eq!(corner_share(0.0, 0.0), 1.0);
        assert_eq!(corner_share(1.06, 1.12), 0.0);
        let mut last = 1.0;
        for step in 1..=200 {
            let share = corner_share(step as f32 / 200.0, 0.0);
            assert!(share <= last && last - share < 0.012);
            last = share;
        }
    }

    #[test]
    fn brighter_art_gets_a_stronger_corner() {
        let text = Rectangle::new(Point::new(28.0, 385.0), Size::new(160.0, 20.0));
        let page = Size::new(1116.0, 708.0);
        let over = |shade| {
            let behind = Color::from_rgb8(shade, shade, shade);
            corner_needed(needed(Some(behind), LIGHT_TEXT, LINE_CONTRAST), text, page)
        };
        assert_eq!(over(0), 0.0);
        assert!(over(120) < over(180) && over(180) < over(250));
    }
}
