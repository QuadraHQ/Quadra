use super::focus::{Focus, draw_ring};
use super::motion::{Glide, Kind};
use super::style::Look;
use super::wrapper::{Wrapper, wrapped};
use crate::quadra::Message;
use iced::advanced::layout::Layout;
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation};
use iced::advanced::{Shell, mouse, renderer};
use iced::keyboard::key::Named;
use iced::time::Duration;
use iced::{Border, Element, Event, Rectangle, Renderer, Theme, Vector};

pub struct Item {
    pub path: Vec<usize>,
    pub press: Option<Message>,
}

impl Item {
    pub fn nth(position: usize, press: Message) -> Self {
        Self {
            path: vec![position],
            press: Some(press),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrows {
    Choose,
    Move,
}

pub struct Choices<'a> {
    content: Element<'a, Message>,
    look: Look,
    items: Vec<Item>,
    chosen: Option<usize>,
    arrows: Arrows,
    slides: Option<Duration>,
    across: usize,
    name: Option<&'static str>,
}

pub fn item_id(name: &str, item: usize) -> Id {
    Id::from(format!("{name}-{item}"))
}

pub fn choices<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
    items: Vec<Item>,
    chosen: Option<usize>,
    arrows: Arrows,
) -> Choices<'a> {
    Choices {
        content: content.into(),
        look,
        items,
        chosen,
        arrows,
        slides: None,
        across: 1,
        name: None,
    }
}

impl<'a> Choices<'a> {
    pub fn highlight_slides(mut self, time: Duration) -> Self {
        self.slides = Some(time);
        self
    }

    pub fn named(mut self, name: &'static str) -> Self {
        self.name = Some(name);
        self
    }

    pub fn across(mut self, across: usize) -> Self {
        self.across = across;
        self
    }

    fn bounds_of(&self, item: usize, layout: Layout<'_>) -> Option<Rectangle> {
        let mut place = layout;
        for &position in &self.items.get(item)?.path {
            place = place.children().nth(position)?;
        }
        Some(place.bounds())
    }

    fn reached_by(&self, key: Named, at: usize) -> Option<usize> {
        let last = self.items.len().checked_sub(1)?;
        let reached = match key {
            Named::ArrowLeft => at.checked_sub(1)?,
            Named::ArrowUp => at.checked_sub(self.across)?,
            Named::ArrowRight => at + 1,
            Named::ArrowDown => at + self.across,
            Named::Home => 0,
            Named::End => last,
            _ => return None,
        };
        (reached <= last && reached != at).then_some(reached)
    }
}

impl<'a> From<Choices<'a>> for Element<'a, Message> {
    fn from(choices: Choices<'a>) -> Self {
        wrapped(choices)
    }
}

pub struct ChoicesState {
    focus: Focus,
    at: usize,
    highlighted: Option<usize>,
    from: Rectangle,
    to: Rectangle,
    slide: Glide,
}

impl ChoicesState {
    fn highlight(&self) -> Rectangle {
        let share = self.slide.value();
        let between = |from: f32, to: f32| from + (to - from) * share;
        Rectangle {
            x: between(self.from.x, self.to.x),
            y: between(self.from.y, self.to.y),
            width: between(self.from.width, self.to.width),
            height: between(self.from.height, self.to.height),
        }
    }

    fn place(&mut self, chosen: Option<usize>, bounds: Rectangle, time: Duration) {
        if chosen != self.highlighted {
            self.from = self.highlight();
            self.to = bounds;
            if self.highlighted.is_some() {
                self.slide.restart(0.0, 1.0, Kind::Movement, time);
            } else {
                self.slide = Glide::at(1.0);
            }
            self.highlighted = chosen;
        } else if bounds != self.to {
            self.to = bounds;
        }
    }
}

impl<'a> Wrapper<'a> for Choices<'a> {
    type State = ChoicesState;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> ChoicesState {
        ChoicesState {
            focus: Focus::default(),
            at: self.chosen.unwrap_or_default(),
            highlighted: None,
            from: Rectangle::default(),
            to: Rectangle::default(),
            slide: Glide::at(1.0),
        }
    }

    fn changed(&self, state: &mut ChoicesState) {
        if !state.focus.is_focused() || self.arrows == Arrows::Choose {
            state.at = self.chosen.unwrap_or_default();
        }
        state.at = state.at.min(self.items.len().saturating_sub(1));
    }

    fn operates_on_content(
        &mut self,
        state: &mut ChoicesState,
        layout: Layout<'_>,
        operation: &mut dyn Operation,
    ) -> bool {
        if self.items.iter().any(|item| item.press.is_some()) || state.focus.is_focused() {
            let bounds = self.bounds_of(state.at, layout);
            let bounds = bounds.unwrap_or_else(|| layout.bounds());
            operation.focusable(None, bounds, &mut state.focus);
        }
        if let Some(name) = self.name {
            for item in 0..self.items.len() {
                if let Some(bounds) = self.bounds_of(item, layout) {
                    operation.container(Some(&item_id(name, item)), bounds);
                }
            }
        }
        true
    }

    fn event(
        &mut self,
        state: &mut ChoicesState,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            let under = (0..self.items.len()).find(|&item| {
                self.bounds_of(item, layout)
                    .is_some_and(|bounds| cursor.is_over(bounds))
            });
            state.focus.follow_mouse(event, under.is_some(), true);
            state.at = under.unwrap_or(state.at);
        }
        if let Some(time) = self.slides {
            let bounds = self
                .chosen
                .and_then(|chosen| self.bounds_of(chosen, layout))
                .unwrap_or_default();
            let relative = bounds - Vector::new(layout.position().x, layout.position().y);
            state.place(self.chosen, relative, time);
            state.slide.follow(event, shell);
        }
        let Some(key) = state.focus.pressed_key(event) else {
            return;
        };
        if let Some(reached) = self.reached_by(key, state.at) {
            state.at = reached;
            if self.arrows == Arrows::Choose
                && let Some(press) = &self.items[reached].press
            {
                shell.publish(press.clone());
            }
            shell.publish(Message::RevealFocus);
            state.focus.used_key(shell);
        } else if matches!(key, Named::Enter | Named::Space)
            && let Some(press) = self
                .items
                .get(state.at)
                .and_then(|item| item.press.as_ref())
        {
            shell.publish(press.clone());
            state.focus.used_key(shell);
        }
    }

    fn draw_below(
        &self,
        state: &ChoicesState,
        renderer: &mut Renderer,
        _theme: &Theme,
        layout: Layout<'_>,
    ) {
        use iced::advanced::Renderer as _;
        if self.slides.is_none() || state.highlighted.is_none() {
            return;
        }
        let position = layout.position();
        renderer.fill_quad(
            renderer::Quad {
                bounds: state.highlight() + Vector::new(position.x, position.y),
                border: Border {
                    radius: self.look.radius.into(),
                    ..Border::default()
                },
                ..renderer::Quad::default()
            },
            self.look.pressed,
        );
    }

    fn draw_above(
        &self,
        state: &ChoicesState,
        renderer: &mut Renderer,
        theme: &Theme,
        layout: Layout<'_>,
        _viewport: &Rectangle,
    ) {
        if state.focus.shows_ring()
            && let Some(bounds) = self.bounds_of(state.at, layout)
        {
            draw_ring(renderer, bounds, theme.palette().primary);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::motion::{LONG, allow};
    use crate::state::Animations;
    use iced::widget::space;

    fn grid(items: usize, across: usize) -> Choices<'static> {
        let items = (0..items)
            .map(|position| Item::nth(position, Message::Ignored))
            .collect();
        choices(Look::fallback(true), space(), items, None, Arrows::Move).across(across)
    }

    #[test]
    fn arrows_stay_inside_their_group() {
        let grid = grid(5, 3);
        assert_eq!(grid.reached_by(Named::ArrowDown, 1), Some(4));
        assert_eq!(grid.reached_by(Named::ArrowDown, 3), None);
        assert_eq!(grid.reached_by(Named::ArrowUp, 1), None);
        assert_eq!(grid.reached_by(Named::ArrowLeft, 0), None);
        assert_eq!(grid.reached_by(Named::ArrowRight, 4), None);
        assert_eq!(grid.reached_by(Named::End, 0), Some(4));
        assert_eq!(grid.reached_by(Named::Tab, 0), None);
    }

    #[test]
    fn the_highlight_slides_only_from_an_earlier_choice() {
        allow(Animations::Full);
        let mut state = grid(2, 1).state();
        let at = |x| Rectangle::new((x, 0.0).into(), (50.0, 20.0).into());
        state.place(Some(0), at(0.0), LONG);
        assert!(!state.slide.is_moving());
        assert_eq!(state.highlight(), at(0.0));
        state.place(Some(1), at(80.0), LONG);
        assert!(state.slide.is_moving());
        assert_eq!(state.highlight(), at(0.0));
    }
}
