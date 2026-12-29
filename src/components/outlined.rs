use super::motion::{Glide, Kind, PRESS};
use super::style::Look;
use super::wrapper::{Wrapper, wrapped};
use crate::quadra::Message;
use iced::advanced::layout::Layout;
use iced::advanced::{Shell, mouse, renderer};
use iced::{Border, Color, Element, Event, Rectangle, Renderer, Theme};

const WIDTH: f32 = 2.0;

struct Outlined<'a> {
    content: Element<'a, Message>,
    look: Look,
    outline: (f32, Color),
    is_shown: bool,
}

struct Outline(Glide);

pub fn outlined<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
    is_chosen: bool,
) -> Element<'a, Message> {
    wrapped(Outlined {
        content: content.into(),
        look,
        outline: (WIDTH, look.accent),
        is_shown: is_chosen,
    })
}

pub fn framed<'a>(look: Look, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    wrapped(Outlined {
        content: content.into(),
        look,
        outline: (1.0, look.strong_border),
        is_shown: true,
    })
}

impl<'a> Wrapper<'a> for Outlined<'a> {
    type State = Outline;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> Outline {
        Outline(Glide::at(f32::from(self.is_shown)))
    }

    fn changed(&self, Outline(presence): &mut Outline) {
        presence.go(f32::from(self.is_shown), Kind::Fade, PRESS);
    }

    fn event(
        &mut self,
        Outline(presence): &mut Outline,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        presence.follow(event, shell);
    }

    fn draw_above(
        &self,
        Outline(presence): &Outline,
        renderer: &mut Renderer,
        _theme: &Theme,
        layout: Layout<'_>,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        if presence.value() == 0.0 {
            return;
        }
        let (width, color) = self.outline;
        let color = color.scale_alpha(presence.value());
        let bounds = layout.bounds().expand(width);
        let Some(shown) = bounds.expand(2.0).intersection(viewport) else {
            return;
        };
        renderer.with_layer(shown, |renderer| {
            if self.is_shown && width == WIDTH {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: bounds.expand(1.0),
                        border: Border {
                            color: self.look.surface.scale_alpha(presence.value()),
                            width: 1.0,
                            radius: (self.look.radius + width + 1.0).into(),
                        },
                        ..renderer::Quad::default()
                    },
                    Color::TRANSPARENT,
                );
            }
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color,
                        width,
                        radius: (self.look.radius + width).into(),
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        });
    }
}
