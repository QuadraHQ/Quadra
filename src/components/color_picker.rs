use super::palette::hue_of;
use super::style::Look;
use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::Widget;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{Clipboard, Shell, mouse, renderer};
use iced::gradient::Linear;
use iced::{
    Background, Border, Color, Degrees, Element, Event, Length, Point, Rectangle, Renderer, Size,
    Theme, touch,
};

const HEIGHT: f32 = 170.0;
const HUES_WIDTH: f32 = 24.0;
const GAP: f32 = 12.0;
const HANDLE: f32 = 16.0;
const HUE_STOPS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hsv {
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Hsv {
    fn of(color: Color) -> Self {
        let Color { r, g, b, .. } = color;
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let spread = most - least;
        Self {
            hue: hue_of(color),
            saturation: if most > 0.0 { spread / most } else { 0.0 },
            value: most,
        }
    }

    fn color(self) -> Color {
        let channel = |offset: f32| {
            let position = (offset + self.hue / 60.0).rem_euclid(6.0);
            let share = position.min(4.0 - position).clamp(0.0, 1.0);
            ((self.value - self.value * self.saturation * share) * 255.0).round() as u8
        };
        Color::from_rgb8(channel(5.0), channel(3.0), channel(1.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Shades,
    Hues,
}

struct Picking {
    picked: Hsv,
    dragging: Option<Part>,
}

struct ColorPicker<'a> {
    look: Look,
    color: Color,
    on_drag: Box<dyn Fn(Color) -> Message + 'a>,
    on_release: Box<dyn Fn(Color) -> Message + 'a>,
}

pub fn color_picker<'a>(
    look: Look,
    color: Color,
    on_drag: impl Fn(Color) -> Message + 'a,
    on_release: impl Fn(Color) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(ColorPicker {
        look,
        color,
        on_drag: Box::new(on_drag),
        on_release: Box::new(on_release),
    })
}

fn shades_of(bounds: Rectangle) -> Rectangle {
    Rectangle {
        width: bounds.width - HUES_WIDTH - GAP,
        ..bounds
    }
}

fn hues_of(bounds: Rectangle) -> Rectangle {
    Rectangle {
        x: bounds.x + bounds.width - HUES_WIDTH,
        width: HUES_WIDTH,
        ..bounds
    }
}

fn picked_at(picked: Hsv, part: Part, position: Point, bounds: Rectangle) -> Hsv {
    let down = |area: Rectangle| ((position.y - area.y) / area.height).clamp(0.0, 1.0);
    match part {
        Part::Shades => {
            let area = shades_of(bounds);
            Hsv {
                saturation: ((position.x - area.x) / area.width).clamp(0.0, 1.0),
                value: 1.0 - down(area),
                ..picked
            }
        }
        Part::Hues => Hsv {
            hue: down(hues_of(bounds)) * 359.9,
            ..picked
        },
    }
}

impl Widget<Message, Theme, Renderer> for ColorPicker<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Picking>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Picking {
            picked: Hsv::of(self.color),
            dragging: None,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let picking = tree.state.downcast_mut::<Picking>();
        if picking.dragging.is_none()
            && picking.picked.color().into_rgba8() != self.color.into_rgba8()
        {
            picking.picked = Hsv::of(self.color);
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(HEIGHT))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, HEIGHT)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let picking = tree.state.downcast_mut::<Picking>();
        let bounds = layout.bounds();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let part = if cursor.is_over(shades_of(bounds)) {
                    Part::Shades
                } else if cursor.is_over(hues_of(bounds)) {
                    Part::Hues
                } else {
                    return;
                };
                picking.dragging = Some(part);
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. })
                if picking.dragging.is_some() => {}
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                if picking.dragging.take().is_some() {
                    shell.publish((self.on_release)(picking.picked.color()));
                    shell.capture_event();
                }
                return;
            }
            _ => return,
        }
        if let (Some(part), Some(position)) = (picking.dragging, cursor.land().position()) {
            let picked = picked_at(picking.picked, part, position, bounds);
            if picked != picking.picked {
                picking.picked = picked;
                shell.publish((self.on_drag)(picked.color()));
            }
            shell.capture_event();
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let picked = tree.state.downcast_ref::<Picking>().picked;
        let (shades, hues) = (shades_of(layout.bounds()), hues_of(layout.bounds()));
        let radius = self.look.radius.min(10.0);
        let mut fill = |bounds: Rectangle, background: Background, border: Border| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border,
                    ..renderer::Quad::default()
                },
                background,
            );
        };
        let rounded = Border {
            radius: radius.into(),
            ..Border::default()
        };
        let pure = Hsv {
            saturation: 1.0,
            value: 1.0,
            ..picked
        };
        let saturations = Linear::new(Degrees(90.0))
            .add_stop(0.0, Color::WHITE)
            .add_stop(1.0, pure.color());
        let values = Linear::new(Degrees(180.0))
            .add_stop(0.0, Color::TRANSPARENT)
            .add_stop(1.0, Color::BLACK);
        let all_hues = (0..=HUE_STOPS).fold(Linear::new(Degrees(180.0)), |gradient, stop| {
            let share = stop as f32 / HUE_STOPS as f32;
            let hue = Hsv {
                hue: share * 360.0,
                ..pure
            };
            gradient.add_stop(share, hue.color())
        });
        fill(shades, saturations.into(), rounded);
        fill(shades, values.into(), rounded);
        fill(hues, all_hues.into(), rounded);

        let mut handle = |x: f32, y: f32, color: Color| {
            for (size, edge) in [(HANDLE, Color::BLACK), (HANDLE - 2.0, Color::WHITE)] {
                fill(
                    Rectangle {
                        x: x - size / 2.0,
                        y: y - size / 2.0,
                        width: size,
                        height: size,
                    },
                    color.into(),
                    Border {
                        color: edge,
                        width: if edge == Color::WHITE { 2.0 } else { 1.0 },
                        radius: 4.0.into(),
                    },
                );
            }
        };
        handle(
            shades.x + shades.width * picked.saturation,
            shades.y + shades.height * (1.0 - picked.value),
            picked.color(),
        );
        handle(
            hues.center_x(),
            hues.y + hues.height * picked.hue / 360.0,
            pure.color(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Rectangle = Rectangle {
        x: 0.0,
        y: 0.0,
        width: 236.0,
        height: 100.0,
    };

    #[test]
    fn colors_survive_the_way_there_and_back() {
        for [red, green, blue] in [
            [0, 0, 0],
            [255, 255, 255],
            [18, 52, 86],
            [255, 0, 1],
            [75, 85, 214],
            [120, 121, 119],
        ] {
            let color = Color::from_rgb8(red, green, blue);
            assert_eq!(Hsv::of(color).color(), color);
        }
    }

    #[test]
    fn corners_reach_the_extremes_and_grey_keeps_its_hue() {
        let blue = Hsv::of(Color::from_rgb8(0, 0, 255));
        let at = |x, y| picked_at(blue, Part::Shades, Point::new(x, y), BOUNDS);
        assert_eq!(at(-5.0, -5.0).color(), Color::WHITE);
        assert_eq!(at(500.0, 0.0).color(), Color::from_rgb8(0, 0, 255));
        assert_eq!(at(100.0, 500.0).color(), Color::BLACK);
        assert_eq!(at(0.0, 50.0).hue, blue.hue);
    }
}
