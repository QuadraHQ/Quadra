use crate::quadra::{Message, act};
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Clipboard, Shell, mouse, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme};

struct SoftwareProbe {
    draws_in_software: bool,
}

pub fn software_probe<'a>(draws_in_software: bool) -> Element<'a, Message> {
    Element::new(SoftwareProbe { draws_in_software })
}

impl Widget<Message, Theme, Renderer> for SoftwareProbe {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::ZERO)
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        _event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let draws_in_software = matches!(renderer, Renderer::Secondary(_));
        if draws_in_software != self.draws_in_software {
            self.draws_in_software = draws_in_software;
            shell.publish(act(move |state| {
                state.set_draws_in_software(draws_in_software);
            }));
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }
}
