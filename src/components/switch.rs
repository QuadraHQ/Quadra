use super::focus::pressable;
use super::icon::{Symbol, handle};
use super::motion::{Curve, Glide, HELD_SCALE, HOLD, Kind, PRESS, SHORT};
use super::palette::mix;
use super::style::Look;
use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::svg::{Renderer as _, Svg};
use iced::advanced::widget::Widget;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{Clipboard, Shell, mouse, renderer};
use iced::time::Duration;
use iced::{
    Background, Border, Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, touch,
};

const SIZE: Size = Size::new(46.0, 26.0);
const KNOB_SIZE: f32 = 18.0;
const KNOB_INSET: f32 = 5.0;
const TILTED_IS_SMALLER: f32 = 1.1;
const HOVER_LIGHTENS: f32 = 0.08;
const QUARTER_TURN: f32 = std::f32::consts::FRAC_PI_2;
const SWITCH_ON: Duration = Duration::from_millis(240);
const DISABLED_OPACITY: f32 = 0.45;

pub fn switch<'a>(
    look: Look,
    is_on: bool,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
) -> Element<'a, Message> {
    let press = on_toggle.as_ref().map(|on_toggle| on_toggle(!is_on));
    let switch = Element::new(Switch {
        look,
        is_on,
        on_toggle,
    });
    pressable(switch, press)
}

struct Switch<'a> {
    look: Look,
    is_on: bool,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
}

struct SwitchState {
    slide: Glide,
    color: Glide,
    hover: Glide,
    growth: Glide,
    is_held: bool,
    was_clicked: bool,
}

fn position_of(is_on: bool) -> f32 {
    if is_on { 1.0 } else { 0.0 }
}

impl Widget<Message, Theme, Renderer> for Switch<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SwitchState>()
    }

    fn state(&self) -> tree::State {
        let position = Glide::at(position_of(self.is_on));
        tree::State::new(SwitchState {
            slide: position,
            color: position,
            hover: Glide::at(0.0),
            growth: Glide::at(0.0),
            is_held: false,
            was_clicked: false,
        })
    }

    fn size(&self) -> Size<Length> {
        let size = SIZE;
        Size::new(Length::Fixed(size.width), Length::Fixed(size.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = SIZE;
        layout::Node::new(limits.resolve(
            Length::Fixed(size.width),
            Length::Fixed(size.height),
            size,
        ))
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
        let state = tree.state.downcast_mut::<SwitchState>();
        let is_over = cursor.is_over(layout.bounds());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if is_over && self.on_toggle.is_some() =>
            {
                state.is_held = true;
                state.growth.go(1.0, Kind::Movement, HOLD);
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
                if state.is_held =>
            {
                state.is_held = false;
                if let Some(on_toggle) = self.on_toggle.as_ref().filter(|_| is_over) {
                    state.was_clicked = true;
                    state.growth.go(0.0, Kind::Movement, SHORT);
                    shell.publish(on_toggle(!self.is_on));
                    shell.capture_event();
                } else {
                    state.growth.go(0.0, Kind::Movement, PRESS);
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) if state.is_held => {
                state.is_held = false;
                state.growth.go(0.0, Kind::Movement, PRESS);
            }
            _ => {}
        }
        let is_hovered = is_over && self.on_toggle.is_some();
        state.hover.go(position_of(is_hovered), Kind::Fade, PRESS);
        let position = position_of(self.is_on);
        if state.color.target() != position {
            let (curve, time) = if self.is_on && state.was_clicked {
                (Curve::Overshooting, SWITCH_ON)
            } else {
                (Curve::Settling, SHORT)
            };
            state.was_clicked = false;
            let slide = &mut state.slide;
            slide.go_along(curve, position, Kind::MovementAfterKeysToo, time);
            state.color.go(position, Kind::FadeAfterKeysToo, PRESS);
        }
        for glide in [
            &mut state.slide,
            &mut state.color,
            &mut state.hover,
            &mut state.growth,
        ] {
            glide.follow(event, shell);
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
        if self.on_toggle.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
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
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let look = self.look;
        let state = tree.state.downcast_ref::<SwitchState>();
        let can_turn = !matches!(renderer, Renderer::Secondary(_));
        let color = state.color.value();
        let slide = if can_turn {
            state.slide.value()
        } else {
            position_of(self.is_on)
        };
        let bounds = layout.bounds();
        let opacity = if self.on_toggle.is_some() {
            1.0
        } else {
            DISABLED_OPACITY
        };
        let hover = state.hover.value();
        let off = mix(look.pressed, look.hovered, hover);
        let on = mix(look.accent, Color::WHITE, HOVER_LIGHTENS * hover);
        let track = mix(off, on, color).scale_alpha(opacity);
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: mix(look.edge, on, color).scale_alpha(opacity),
                    width: 1.0,
                    radius: (look.radius * 0.7).min(SIZE.height / 2.0).into(),
                },
                ..renderer::Quad::default()
            },
            if color == 0.0 && self.on_toggle.is_some() {
                look.sunk(track)
            } else {
                Background::Color(track)
            },
        );
        let rests_tilted = slide == 1.0;
        let grown = KNOB_SIZE * (1.0 + (HELD_SCALE - 1.0) * state.growth.value());
        let size = if rests_tilted {
            grown * TILTED_IS_SMALLER
        } else {
            grown
        };
        let travel = bounds.width - KNOB_SIZE - KNOB_INSET * 2.0;
        let place = Rectangle {
            x: bounds.x + KNOB_INSET + travel * slide - (size - KNOB_SIZE) / 2.0,
            y: bounds.center_y() - size / 2.0,
            width: size,
            height: size,
        };
        let knob = |ink: Color, share: f32| {
            let knob = if rests_tilted {
                Svg::new(handle(Symbol::Mark))
            } else {
                Svg::new(handle(Symbol::Square)).rotation(QUARTER_TURN / 2.0 * slide)
            };
            knob.color(ink).opacity(opacity * share)
        };
        if color < 1.0 {
            renderer.draw_svg(knob(look.dimmed, 1.0), place, *viewport);
        }
        if color > 0.0 {
            renderer.draw_svg(knob(look.on_accent, color), place, *viewport);
        }
    }
}
