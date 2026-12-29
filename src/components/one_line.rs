use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::text::paragraph::Plain;
use iced::advanced::text::{self, Paragraph as _, Renderer as _};
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::widget::{Operation, Widget};
use iced::advanced::{mouse, renderer};
use iced::widget::text::{LineHeight, Shaping, Wrapping};
use iced::{Color, Element, Font, Length, Pixels, Rectangle, Renderer, Size, Theme};

type Paragraph = <Renderer as text::Renderer>::Paragraph;

pub struct OneLine {
    content: String,
    font: Font,
    size: Pixels,
    line_height: LineHeight,
    color: Option<Color>,
    fills: bool,
}

pub fn one_line(content: impl Into<String>, font: Font, size: f32, line: LineHeight) -> OneLine {
    OneLine {
        content: content.into(),
        font,
        size: Pixels(size),
        line_height: line,
        color: None,
        fills: false,
    }
}

impl OneLine {
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn fills(mut self) -> Self {
        self.fills = true;
        self
    }

    fn text_of<'a>(&self, content: &'a str) -> text::Text<&'a str, Font> {
        text::Text {
            content,
            bounds: Size::INFINITE,
            size: self.size,
            line_height: self.line_height,
            font: self.font,
            align_x: text::Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        }
    }
}

#[derive(Default)]
struct Shown {
    whole: Plain<Paragraph>,
    shorter: Option<Paragraph>,
    width: f32,
}

impl Shown {
    fn paragraph(&self) -> &Paragraph {
        self.shorter.as_ref().unwrap_or(self.whole.raw())
    }
}

fn shortened(content: &str, letters: usize) -> String {
    let kept: String = content.chars().take(letters).collect();
    format!("{}…", kept.trim_end())
}

fn most_letters(count: usize, fits: impl Fn(usize) -> bool) -> usize {
    let (mut fitting, mut too_many) = (0, count);
    while too_many - fitting > 1 {
        let middle = fitting.midpoint(too_many);
        if fits(middle) {
            fitting = middle;
        } else {
            too_many = middle;
        }
    }
    fitting
}

impl Widget<Message, Theme, Renderer> for OneLine {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Shown>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Shown::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            if self.fills {
                Length::Fill
            } else {
                Length::Shrink
            },
            Length::Shrink,
        )
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let shown = tree.state.downcast_mut::<Shown>();
        let width = limits.max().width;
        let has_changed = shown.whole.update(self.text_of(&self.content));
        if has_changed || shown.width != width {
            shown.width = width;
            shown.shorter = (shown.whole.min_width() > width).then(|| {
                let shorter = |letters| {
                    Paragraph::with_text(self.text_of(&shortened(&self.content, letters)))
                };
                let letters = most_letters(self.content.chars().count(), |letters| {
                    shorter(letters).min_width() <= width
                });
                shorter(letters)
            });
        }
        let size = self.size();
        layout::Node::new(limits.resolve(size.width, size.height, shown.paragraph().min_bounds()))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.content);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let shown = tree.state.downcast_ref::<Shown>();
        renderer.fill_paragraph(
            shown.paragraph(),
            layout.position(),
            self.color.unwrap_or(style.text_color),
            *viewport,
        );
    }
}

impl<'a> From<OneLine> for Element<'a, Message> {
    fn from(line: OneLine) -> Self {
        Element::new(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_as_many_letters_as_fit() {
        for room in 1..20 {
            assert_eq!(most_letters(20, |letters| letters <= room), room);
        }
        assert_eq!(most_letters(20, |_| false), 0);
        assert_eq!(shortened("Toyokawa Inari Shrine", 9), "Toyokawa…");
    }
}
