use super::style::Look;
use iced::widget::text::LineHeight;
use iced::{Padding, Pixels};

pub const LINE: f32 = 20.0;
pub const CONTROL: f32 = 36.0;
pub const TAB: f32 = 32.0;
pub const MAIN_BUTTON: f32 = 53.0;
pub const MAIN_BUTTON_LINE: f32 = 25.0;
pub const SEGMENTS_PADDING: f32 = 3.0;

pub const BUTTON_SIDE: f32 = 15.0;
pub const TAB_SIDE: f32 = 14.0;
pub const SEGMENT_SIDE: f32 = 13.0;
pub const FIELD_SIDE: f32 = 13.0;
pub const LIST_LEFT: f32 = 14.0;
pub const LIST_RIGHT: f32 = 12.0;
pub const MAIN_BUTTON_SIDE: f32 = 40.0;

pub const FIELD_WIDTH: f32 = 140.0;
pub const LONG_FIELD_WIDTH: f32 = 280.0;

pub const PAGE_TITLE: f32 = 22.0;
pub const LARGE: f32 = 17.0;
pub const BOX_TITLE: f32 = 16.0;
pub const BODY: f32 = 14.0;
pub const SMALL: f32 = 12.5;
pub const TINY: f32 = 12.0;
pub const READING_LINE: f32 = 1.45;

pub const ICON: f32 = 18.0;
pub const ICON_GAP: f32 = 8.0;
pub const EDGE: f32 = 28.0;
pub const NARROW_EDGE: f32 = 16.0;
pub const ROW_GAP: f32 = 14.0;
pub const CONTROL_GAP: f32 = 10.0;
pub const BOX_GAP: f32 = 14.0;

impl Look {
    pub fn fits(&self, width: f32, needed: f32) -> bool {
        width / self.text_scale >= needed
    }

    pub fn line(&self) -> LineHeight {
        LineHeight::Absolute(Pixels(self.sized(LINE)))
    }

    pub fn inside(&self, height: f32, side: f32) -> Padding {
        let vertical = (self.sized(height) - self.sized(LINE)) / 2.0;
        Padding::from([vertical, side])
    }

    pub fn around_icon(&self) -> f32 {
        (self.sized(CONTROL) - ICON) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_have_one_height_at_every_text_size() {
        for text_scale in [0.8, 1.0, 1.15, 1.5] {
            let look = Look {
                text_scale,
                ..Look::fallback(true)
            };
            let height = |padding: Padding| padding.y() + look.sized(LINE);
            assert_eq!(height(look.inside(CONTROL, 0.0)), look.sized(CONTROL));
            assert_eq!(look.around_icon() * 2.0 + ICON, look.sized(CONTROL));
        }
    }
}
