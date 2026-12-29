use super::motion::{Glide, HOVER, Kind};
use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::Widget;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{Clipboard, Shell, mouse, renderer};
use iced::widget::image::{self, FilterMethod, Handle};
use iced::{
    ContentFit, Element, Event, Length, Rectangle, Renderer, Rotation, Size, Theme, border,
};

const CLOSER: f32 = 1.045;

struct CoverPicture {
    handle: Handle,
    height: f32,
    radius: f32,
}

pub fn cover_picture<'a>(handle: Handle, height: f32, radius: f32) -> Element<'a, Message> {
    Element::new(CoverPicture {
        handle,
        height,
        radius,
    })
}

fn middle_of(picture: Size<u32>, scale: f32) -> Rectangle<u32> {
    let part = |length: u32| (length as f32 / scale).round() as u32;
    let (width, height) = (part(picture.width), part(picture.height));
    Rectangle {
        x: (picture.width - width) / 2,
        y: (picture.height - height) / 2,
        width,
        height,
    }
}

fn rounded_top(renderer: &Renderer, radius: f32) -> border::Radius {
    if matches!(renderer, Renderer::Secondary(_)) {
        border::top(radius)
    } else {
        // iced_wgpu 0.14 gives each corner of a picture the radius of the opposite one
        border::bottom(radius)
    }
}

impl Widget<Message, Theme, Renderer> for CoverPicture {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Glide>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Glide::at(0.0))
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, self.height)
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
        let closeness = tree.state.downcast_mut::<Glide>();
        let is_under_pointer = cursor.is_over(layout.bounds());
        closeness.go(f32::from(is_under_pointer), Kind::Movement, HOVER);
        closeness.follow(event, shell);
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
        let closeness = tree.state.downcast_ref::<Glide>().value();
        let part = match &self.handle {
            Handle::Rgba { width, height, .. } if closeness > 0.0 => {
                let scale = 1.0 + (CLOSER - 1.0) * closeness;
                Some(middle_of(Size::new(*width, *height), scale))
            }
            _ => None,
        };
        let radius = rounded_top(renderer, self.radius);
        image::draw(
            renderer,
            layout,
            &self.handle,
            part,
            radius,
            ContentFit::Fill,
            FilterMethod::default(),
            Rotation::default(),
            1.0,
            1.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coming_closer_keeps_the_middle() {
        let part = middle_of(Size::new(384, 216), CLOSER);
        assert_eq!((part.width, part.height), (367, 207));
        assert_eq!((part.x, part.y), (8, 4));
    }
}
