use super::motion::{self, Glide, Kind, PRESS, scaled_around_center};
use super::wrapper::{Wrapper, wrapped};
use crate::quadra::Message;
use iced::advanced::layout::Layout;
use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use iced::advanced::widget::operation::{Focusable, Outcome, Scrollable, focusable};
use iced::advanced::widget::{Id, Operation};
use iced::advanced::{Shell, mouse, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::button as button_style;
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Rectangle, Renderer, Shadow, Task,
    Theme, Transformation, Vector, border, event, window,
};
use std::rc::Rc;

const RING_WIDTH: f32 = 2.0;
const RING_GAP: f32 = 2.0;
const RING_RADIUS: f32 = 8.0;
const PRESSED_SCALE: f32 = 0.97;
const ROOM_AROUND_FOCUS: f32 = 24.0;

#[derive(Debug, Default)]
pub struct Focus {
    is_focused: bool,
    shows_ring: bool,
}

impl Focusable for Focus {
    fn is_focused(&self) -> bool {
        self.is_focused
    }

    fn focus(&mut self) {
        self.is_focused = true;
        self.shows_ring = true;
    }

    fn unfocus(&mut self) {
        self.is_focused = false;
        self.shows_ring = false;
    }
}

impl Focus {
    pub fn follow_mouse(&mut self, event: &Event, is_over: bool, can_focus: bool) {
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) {
            motion::follows_a_key(false);
            self.is_focused = is_over && can_focus;
            self.shows_ring = false;
        }
    }

    pub fn pressed_key(&mut self, event: &Event) -> Option<Named> {
        if !self.is_focused {
            return None;
        }
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                repeat,
                ..
            }) => {
                let is_held = *repeat && matches!(key, Named::Enter | Named::Space);
                (!is_held).then_some(*key)
            }
            _ => None,
        }
    }

    pub fn used_key(&mut self, shell: &mut Shell<'_, Message>) {
        self.shows_ring = true;
        motion::follows_a_key(true);
        shell.capture_event();
        shell.request_redraw();
    }

    pub fn shows_ring(&self) -> bool {
        self.shows_ring
    }
}

fn draw_shadow(renderer: &mut Renderer, bounds: Rectangle, radius: border::Radius, shadow: Shadow) {
    use iced::advanced::Renderer as _;
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                radius,
                ..Border::default()
            },
            shadow,
            ..renderer::Quad::default()
        },
        // iced_wgpu 0.14 leaves out the shadow of a quad with a gradient
        Color::TRANSPARENT,
    );
}

pub fn draw_ring(renderer: &mut Renderer, bounds: Rectangle, color: Color) {
    use iced::advanced::Renderer as _;
    renderer.fill_quad(
        renderer::Quad {
            bounds: bounds.expand(RING_GAP + RING_WIDTH),
            border: Border {
                color,
                width: RING_WIDTH,
                radius: RING_RADIUS.into(),
            },
            ..renderer::Quad::default()
        },
        Color::TRANSPARENT,
    );
}

pub struct Button<'a> {
    inner: iced::widget::Button<'a, Message>,
    press: Option<Message>,
    style: Option<ButtonStyle<'a>>,
    id: Option<Id>,
}

type ButtonStyle<'a> = Rc<dyn Fn(&Theme, button_style::Status) -> button_style::Style + 'a>;

pub fn button<'a>(content: impl Into<Element<'a, Message>>) -> Button<'a> {
    Button {
        inner: iced::widget::button(content),
        press: None,
        style: None,
        id: None,
    }
}

impl<'a> Button<'a> {
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.inner = self.inner.padding(padding);
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.inner = self.inner.height(height);
        self
    }

    pub fn style(
        mut self,
        style: impl Fn(&Theme, button_style::Status) -> button_style::Style + 'a,
    ) -> Self {
        let style: ButtonStyle<'a> = Rc::new(style);
        self.style = Some(style.clone());
        self.inner = self.inner.style(move |theme, status| style(theme, status));
        self
    }

    pub fn on_press(self, message: Message) -> Self {
        self.on_press_maybe(Some(message))
    }

    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.press.clone_from(&message);
        self.inner = self.inner.on_press_maybe(message);
        self
    }
}

impl<'a> From<Button<'a>> for Element<'a, Message> {
    fn from(button: Button<'a>) -> Self {
        wrapped(Control {
            content: button.inner.into(),
            press: button.press,
            next: None,
            previous: None,
            shrinks: true,
            style: button.style,
            id: button.id,
        })
    }
}

pub fn pressable<'a>(
    content: impl Into<Element<'a, Message>>,
    press: Option<Message>,
) -> Element<'a, Message> {
    wrapped(Control {
        content: content.into(),
        press,
        next: None,
        previous: None,
        shrinks: false,
        style: None,
        id: None,
    })
}

pub fn chooser<'a, T: PartialEq>(
    list: impl Into<Element<'a, Message>>,
    options: &[T],
    selected: Option<&T>,
    choose: impl Fn(&T) -> Message,
) -> Element<'a, Message> {
    let position = selected.and_then(|selected| options.iter().position(|it| it == selected));
    let neighbour = |offset: isize| {
        let position = position.map_or(0, |position| position as isize + offset);
        let position = usize::try_from(position).ok()?;
        options.get(position).map(&choose)
    };
    wrapped(Control {
        content: list.into(),
        press: None,
        next: neighbour(1),
        previous: neighbour(-1),
        shrinks: false,
        style: None,
        id: None,
    })
}

struct Control<'a> {
    content: Element<'a, Message>,
    press: Option<Message>,
    next: Option<Message>,
    previous: Option<Message>,
    shrinks: bool,
    style: Option<ButtonStyle<'a>>,
    id: Option<Id>,
}

struct ControlState {
    focus: Focus,
    pressed: Glide,
}

impl Control<'_> {
    fn can_focus(&self) -> bool {
        self.press.is_some() || self.next.is_some() || self.previous.is_some()
    }

    fn message_for(&self, key: Named) -> Option<&Message> {
        match key {
            Named::Enter | Named::Space => self.press.as_ref(),
            Named::ArrowDown | Named::ArrowRight => self.next.as_ref(),
            Named::ArrowUp | Named::ArrowLeft => self.previous.as_ref(),
            _ => None,
        }
    }
}

impl<'a> Wrapper<'a> for Control<'a> {
    type State = ControlState;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> ControlState {
        ControlState {
            focus: Focus::default(),
            pressed: Glide::at(0.0),
        }
    }

    fn operates_on_content(
        &mut self,
        state: &mut ControlState,
        layout: Layout<'_>,
        operation: &mut dyn Operation,
    ) -> bool {
        if self.can_focus() || state.focus.is_focused {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
        }
        false
    }

    fn event(
        &mut self,
        state: &mut ControlState,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let is_over = cursor.is_over(layout.bounds());
        state.focus.follow_mouse(event, is_over, self.can_focus());
        if self.shrinks {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    if is_over && self.press.is_some() =>
                {
                    state.pressed.go(1.0, Kind::Movement, PRESS);
                }
                Event::Mouse(mouse::Event::ButtonReleased(_) | mouse::Event::CursorLeft) => {
                    state.pressed.go(0.0, Kind::Movement, PRESS);
                }
                _ => {}
            }
            state.pressed.follow(event, shell);
        }
        let pressed_key = state.focus.pressed_key(event);
        if let Some(message) = pressed_key.and_then(|key| self.message_for(key)) {
            shell.publish(message.clone());
            state.focus.used_key(shell);
        }
    }

    fn placement(&self, state: &ControlState, bounds: Rectangle) -> Option<Transformation> {
        let pressed = state.pressed.value();
        (pressed != 0.0)
            .then(|| scaled_around_center(bounds, 1.0 - (1.0 - PRESSED_SCALE) * pressed))
    }

    fn draw_below(
        &self,
        state: &ControlState,
        renderer: &mut Renderer,
        theme: &Theme,
        layout: Layout<'_>,
    ) {
        let Some(style) = &self.style else {
            return;
        };
        let status = if self.press.is_none() {
            button_style::Status::Disabled
        } else if state.pressed.value() > 0.0 {
            button_style::Status::Pressed
        } else {
            button_style::Status::Active
        };
        let style = style(theme, status);
        if matches!(style.background, Some(Background::Gradient(_))) {
            draw_shadow(renderer, layout.bounds(), style.border.radius, style.shadow);
        }
    }

    fn draw_above(
        &self,
        state: &ControlState,
        renderer: &mut Renderer,
        theme: &Theme,
        layout: Layout<'_>,
        _viewport: &Rectangle,
    ) {
        if state.focus.shows_ring() {
            draw_ring(renderer, layout.bounds(), theme.palette().primary);
        }
    }
}

struct Inertness;

struct Inert<'a> {
    content: Element<'a, Message>,
    is_inert: bool,
}

pub fn inert_when<'a>(
    is_inert: bool,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    wrapped(Inert {
        content: content.into(),
        is_inert,
    })
}

impl<'a> Wrapper<'a> for Inert<'a> {
    type State = Inertness;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> Inertness {
        Inertness
    }

    fn passes_on_events(&self, event: &Event) -> bool {
        !self.is_inert
            || match event {
                Event::Keyboard(event) => {
                    matches!(event, keyboard::Event::ModifiersChanged(_))
                }
                Event::Mouse(event) => matches!(event, mouse::Event::ButtonReleased(_)),
                Event::InputMethod(_) => false,
                _ => true,
            }
    }

    fn shows_overlay(&self) -> bool {
        !self.is_inert
    }

    fn operates_on_content(
        &mut self,
        _state: &mut Inertness,
        _layout: Layout<'_>,
        _operation: &mut dyn Operation,
    ) -> bool {
        !self.is_inert
    }
}

pub fn moving_keys(event: Event, _: event::Status, _: window::Id) -> Option<Message> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Tab),
            modifiers,
            ..
        }) if !modifiers.control() && !modifiers.alt() => {
            Some(Message::MoveFocus(modifiers.shift()))
        }
        _ => None,
    }
}

pub fn move_focus(backwards: bool) -> Task<Message> {
    motion::follows_a_key(true);
    let moved = if backwards {
        iced::advanced::widget::operate(focusable::focus_previous())
    } else {
        iced::advanced::widget::operate(focusable::focus_next())
    };
    moved.chain(reveal_focus())
}

pub fn reveal_focus() -> Task<Message> {
    iced::advanced::widget::operate(FindFocus::default())
}

#[derive(Default)]
struct FindFocus {
    seen: usize,
    around: Option<(usize, Rectangle, Rectangle, Vector)>,
    needed: Option<(usize, AbsoluteOffset<Option<f32>>)>,
}

fn offset_showing(
    focused: (f32, f32),
    shown: (f32, f32),
    content_start: f32,
    offset: f32,
) -> Option<f32> {
    let (start, end) = (focused.0 - offset, focused.0 + focused.1 - offset);
    if start < shown.0 {
        Some((focused.0 - content_start - ROOM_AROUND_FOCUS).max(0.0))
    } else if end > shown.0 + shown.1 {
        Some(focused.0 + focused.1 - shown.1 - content_start + ROOM_AROUND_FOCUS)
    } else {
        None
    }
}

impl Operation<Message> for FindFocus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Message>)) {
        let around = self.around;
        operate(self);
        self.around = around;
    }

    fn scrollable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.around = Some((self.seen, bounds, content_bounds, translation));
        self.seen += 1;
    }

    fn focusable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        bounds: Rectangle,
        state: &mut dyn Focusable,
    ) {
        if !state.is_focused() {
            return;
        }
        let Some((position, shown, content, translation)) = self.around else {
            return;
        };
        if content.intersection(&bounds).is_none() {
            return;
        }
        let offset = AbsoluteOffset {
            x: offset_showing(
                (bounds.x, bounds.width),
                (shown.x, shown.width),
                content.x,
                translation.x,
            ),
            y: offset_showing(
                (bounds.y, bounds.height),
                (shown.y, shown.height),
                content.y,
                translation.y,
            ),
        };
        if offset.x.is_some() || offset.y.is_some() {
            self.needed = Some((position, offset));
        }
    }

    fn finish(&self) -> Outcome<Message> {
        match self.needed {
            Some((position, offset)) => Outcome::Chain(Box::new(ScrollNth {
                remaining: position,
                offset: Some(offset),
            })),
            None => Outcome::None,
        }
    }
}

struct ScrollNth {
    remaining: usize,
    offset: Option<AbsoluteOffset<Option<f32>>>,
}

impl Operation<Message> for ScrollNth {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Message>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if self.remaining == 0 {
            if let Some(offset) = self.offset.take() {
                state.scroll_to(offset);
            }
        } else {
            self.remaining -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_out_of_sight_scrolls() {
        let shown = (100.0, 400.0);
        assert_eq!(offset_showing((200.0, 30.0), shown, 100.0, 0.0), None);
        assert_eq!(
            offset_showing((600.0, 30.0), shown, 100.0, 0.0),
            Some(600.0 + 30.0 - 400.0 - 100.0 + ROOM_AROUND_FOCUS)
        );
        assert_eq!(
            offset_showing((110.0, 30.0), shown, 100.0, 300.0),
            Some(0.0)
        );
    }

    #[test]
    fn a_click_moves_the_focus_without_a_ring() {
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let mut focus = Focus::default();
        focus.focus();
        assert!(focus.shows_ring());
        focus.follow_mouse(&press, true, true);
        assert!(focus.is_focused() && !focus.shows_ring());
        focus.follow_mouse(&press, false, true);
        assert!(!focus.is_focused());
    }

    #[test]
    fn a_page_behind_a_dialog_still_learns_what_was_let_go() {
        let page = Inert {
            content: iced::widget::space().into(),
            is_inert: true,
        };
        let let_go = keyboard::Event::ModifiersChanged(keyboard::Modifiers::empty());
        assert!(page.passes_on_events(&Event::Keyboard(let_go)));
        let released = mouse::Event::ButtonReleased(mouse::Button::Left);
        assert!(page.passes_on_events(&Event::Mouse(released)));
        let pressed = mouse::Event::ButtonPressed(mouse::Button::Left);
        assert!(!page.passes_on_events(&Event::Mouse(pressed)));
    }

    #[test]
    fn holding_a_key_presses_once_but_keeps_moving() {
        let key = |key, repeat| {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modified_key: Key::Named(key),
                physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
                repeat,
            })
        };
        let mut focus = Focus::default();
        focus.focus();
        assert_eq!(
            focus.pressed_key(&key(Named::Enter, false)),
            Some(Named::Enter)
        );
        assert_eq!(focus.pressed_key(&key(Named::Enter, true)), None);
        assert_eq!(
            focus.pressed_key(&key(Named::ArrowDown, true)),
            Some(Named::ArrowDown)
        );
    }
}
