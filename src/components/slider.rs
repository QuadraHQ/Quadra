use super::focus::{Focus, draw_ring};
use super::icon::{Symbol, handle};
use super::motion::{Glide, HELD_SCALE, HOLD, Kind, LONG, PRESS};
use super::style::Look;
use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::svg::{Renderer as _, Svg};
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::widget::{Operation, Widget};
use iced::advanced::{Clipboard, Shell, mouse, renderer};
use iced::keyboard::key::Named;
use iced::{Border, Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, touch};
use std::ops::RangeInclusive;

const SIZE: Size = Size::new(160.0, 28.0);
const LINE_HEIGHT: f32 = 6.0;
const STEPS_PER_PAGE: u32 = 10;
const HANDLE_SIZE: f32 = 22.0;
const DISABLED_OPACITY: f32 = 0.45;

pub struct SliderActions<'a> {
    pub on_drag: Box<dyn Fn(u32) -> Message + 'a>,
    pub on_release: Box<dyn Fn(u32) -> Message + 'a>,
}

struct Slider<'a> {
    look: Look,
    value: u32,
    range: RangeInclusive<u32>,
    step: u32,
    actions: Option<SliderActions<'a>>,
}

struct Drag {
    reached: Option<u32>,
    focus: Focus,
    place: Glide,
    growth: Glide,
}

pub fn slider<'a>(
    look: Look,
    value: u32,
    range: RangeInclusive<u32>,
    step: u32,
    actions: Option<SliderActions<'a>>,
) -> Element<'a, Message> {
    Element::new(Slider {
        look,
        value,
        range,
        step,
        actions,
    })
}

fn value_at(share: f32, range: &RangeInclusive<u32>, step: u32) -> u32 {
    let (lowest, highest) = (*range.start(), *range.end());
    let steps = share.clamp(0.0, 1.0) * (highest - lowest) as f32 / step as f32;
    (lowest + steps.round() as u32 * step).min(highest)
}

impl Slider<'_> {
    fn share(&self) -> f32 {
        let (lowest, highest) = (*self.range.start(), *self.range.end());
        let value = self.value.clamp(lowest, highest);
        (value - lowest) as f32 / (highest - lowest).max(1) as f32
    }

    fn value_after(&self, key: Named) -> Option<u32> {
        let (lowest, highest) = (*self.range.start(), *self.range.end());
        let page = self.step * STEPS_PER_PAGE;
        let value = match key {
            Named::ArrowLeft | Named::ArrowDown => self.value.saturating_sub(self.step),
            Named::ArrowRight | Named::ArrowUp => self.value.saturating_add(self.step),
            Named::PageDown => self.value.saturating_sub(page),
            Named::PageUp => self.value.saturating_add(page),
            Named::Home => lowest,
            Named::End => highest,
            _ => return None,
        };
        Some(value.clamp(lowest, highest))
    }

    fn value_under(&self, cursor: mouse::Cursor, bounds: Rectangle) -> Option<u32> {
        let travel = bounds.width - HANDLE_SIZE;
        cursor.land().position().map(|position| {
            let share = (position.x - bounds.x - HANDLE_SIZE / 2.0) / travel;
            value_at(share, &self.range, self.step)
        })
    }
}

impl Widget<Message, Theme, Renderer> for Slider<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Drag>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Drag {
            reached: None,
            focus: Focus::default(),
            place: Glide::at(self.share()),
            growth: Glide::at(0.0),
        })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(SIZE.width), Length::Fixed(SIZE.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, SIZE.width, SIZE.height)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.actions.is_some() {
            let drag = tree.state.downcast_mut::<Drag>();
            operation.focusable(None, layout.bounds(), &mut drag.focus);
        }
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
        let drag = tree.state.downcast_mut::<Drag>();
        let share = self.share();
        let (time, kind) = if drag.reached.is_some() {
            (PRESS, Kind::Movement)
        } else {
            (LONG, Kind::MovementAfterKeysToo)
        };
        drag.place.go(share, kind, time);
        drag.place.follow(event, shell);
        drag.growth.follow(event, shell);
        let Some(actions) = &self.actions else {
            drag.reached = None;
            return;
        };
        let bounds = layout.bounds();
        drag.focus.follow_mouse(event, cursor.is_over(bounds), true);
        let pressed_key = drag.focus.pressed_key(event);
        if let Some(value) = pressed_key.and_then(|key| self.value_after(key)) {
            shell.publish((actions.on_release)(value));
            drag.focus.used_key(shell);
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if cursor.is_over(bounds) =>
            {
                if let Some(value) = self.value_under(cursor, bounds) {
                    drag.reached = Some(value);
                    drag.growth.go(1.0, Kind::Movement, HOLD);
                    shell.publish((actions.on_drag)(value));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. })
                if drag.reached.is_some() =>
            {
                let value = self.value_under(cursor, bounds);
                if value.is_some() && value != drag.reached {
                    drag.reached = value;
                    drag.place = Glide::at(drag.place.value());
                    shell.publish((actions.on_drag)(value.unwrap_or(self.value)));
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                if let Some(value) = drag.reached.take() {
                    drag.growth.go(0.0, Kind::Movement, PRESS);
                    shell.publish((actions.on_release)(value));
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<Drag>().reached.is_some() {
            mouse::Interaction::Grabbing
        } else if self.actions.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let look = self.look;
        let bounds = layout.bounds();
        let opacity = if self.actions.is_some() {
            1.0
        } else {
            DISABLED_OPACITY
        };
        let drag = tree.state.downcast_ref::<Drag>();
        let share = drag.place.value();
        let handle_size = HANDLE_SIZE * (1.0 + (HELD_SCALE - 1.0) * drag.growth.value());
        let handle_center = HANDLE_SIZE / 2.0 + (bounds.width - HANDLE_SIZE) * share;
        let mut line = |start: f32, end: f32, color: Color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x: bounds.x + start,
                        y: bounds.center_y() - LINE_HEIGHT / 2.0,
                        width: end - start,
                        height: LINE_HEIGHT,
                    },
                    border: Border {
                        radius: (look.radius.min(LINE_HEIGHT) / 2.0).into(),
                        ..Border::default()
                    },
                    ..renderer::Quad::default()
                },
                color.scale_alpha(opacity),
            );
        };
        let inset = HANDLE_SIZE / 2.0;
        line(inset, bounds.width - inset, look.edge);
        line(inset, handle_center, look.accent);
        renderer.draw_svg(
            Svg::new(handle(Symbol::Mark))
                .color(look.text)
                .opacity(if self.actions.is_some() { 1.0_f32 } else { 0.6 }),
            Rectangle {
                x: bounds.x + handle_center - handle_size / 2.0,
                y: bounds.center_y() - handle_size / 2.0,
                width: handle_size,
                height: handle_size,
            },
            *viewport,
        );
        if drag.focus.shows_ring() {
            draw_ring(renderer, bounds, theme.palette().primary);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::value_at;

    #[test]
    fn a_slider_moves_in_steps_and_reaches_both_ends() {
        assert_eq!(value_at(-1.0, &(0..=100), 10), 0);
        assert_eq!(value_at(0.44, &(0..=100), 10), 40);
        assert_eq!(value_at(2.0, &(0..=100), 10), 100);
        assert_eq!(value_at(0.5, &(30..=100), 5), 65);
        assert_eq!(value_at(1.0, &(0..=7), 5), 5);
    }
}
