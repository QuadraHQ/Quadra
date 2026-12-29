use super::icon::{Symbol, handle};
use super::palette::mix;
use super::style::Look;
use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::svg::{Renderer as _, Svg};
use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{mouse, renderer};
use iced::{Element, Length, Rectangle, Renderer, Size, Theme};

const WIDEST: f32 = 560.0;
const SHARE_OF_PAGE: f32 = 0.58;
const PAST_THE_EDGE: f32 = 70.0;
const FROM_TOP: f32 = 0.12;
const STRENGTH: f32 = 0.18;

struct LargeLogo {
    look: Look,
}

pub fn large_logo<'a>(look: Look) -> Element<'a, Message> {
    Element::new(LargeLogo { look })
}

impl Widget<Message, Theme, Renderer> for LargeLogo {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fill)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let page = layout.bounds();
        let size = (page.width * SHARE_OF_PAGE).min(WIDEST);
        renderer.draw_svg(
            Svg::new(handle(Symbol::Logo)).color(mix(
                self.look.window,
                self.look.accent_text,
                STRENGTH,
            )),
            Rectangle {
                x: page.x + page.width + PAST_THE_EDGE - size,
                y: page.y + page.height * FROM_TOP,
                width: size,
                height: size,
            },
            page,
        );
    }
}
