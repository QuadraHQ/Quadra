use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::widget::{Operation, Widget};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::{
    Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, Transformation, Vector,
};
use std::marker::PhantomData;

pub trait Wrapper<'a> {
    type State: 'static;

    fn content(&self) -> &Element<'a, Message>;

    fn content_mut(&mut self) -> &mut Element<'a, Message>;

    fn state(&self) -> Self::State;

    fn is_something_else(&self, _state: &Self::State) -> bool {
        false
    }

    fn changed(&self, _state: &mut Self::State) {}

    fn passes_on_events(&self, _event: &Event) -> bool {
        true
    }

    fn shows_overlay(&self) -> bool {
        true
    }

    fn operates_on_content(
        &mut self,
        _state: &mut Self::State,
        _layout: Layout<'_>,
        _operation: &mut dyn Operation,
    ) -> bool {
        true
    }

    fn event(
        &mut self,
        _state: &mut Self::State,
        _event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _shell: &mut Shell<'_, Message>,
    ) {
    }

    fn placement(&self, _state: &Self::State, _bounds: Rectangle) -> Option<Transformation> {
        None
    }

    fn draw_below(
        &self,
        _state: &Self::State,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _layout: Layout<'_>,
    ) {
    }

    fn draw_above(
        &self,
        _state: &Self::State,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _layout: Layout<'_>,
        _viewport: &Rectangle,
    ) {
    }

    fn copies_below(&self, _ink: Color, _in_software: bool, _draw: &mut dyn FnMut(Vector, Color)) {}

    fn ink(&self, _state: &Self::State) -> Option<Color> {
        None
    }
}

struct Wrapped<'a, W> {
    wrapper: W,
    content_lifetime: PhantomData<&'a ()>,
}

pub fn wrapped<'a, W: Wrapper<'a> + 'a>(wrapper: W) -> Element<'a, Message> {
    Element::new(Wrapped {
        wrapper,
        content_lifetime: PhantomData,
    })
}

impl<'a, W: Wrapper<'a>> Widget<Message, Theme, Renderer> for Wrapped<'a, W> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<W::State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.wrapper.state())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.wrapper.content())]
    }

    fn diff(&self, tree: &mut Tree) {
        if self.wrapper.is_something_else(tree.state.downcast_ref()) {
            tree.children = self.children();
        } else {
            tree.diff_children(std::slice::from_ref(self.wrapper.content()));
        }
        self.wrapper.changed(tree.state.downcast_mut());
    }

    fn size(&self) -> Size<Length> {
        self.wrapper.content().as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.wrapper.content().as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.wrapper.content_mut().as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self
            .wrapper
            .operates_on_content(tree.state.downcast_mut(), layout, operation)
        {
            let content = self.wrapper.content_mut().as_widget_mut();
            content.operate(&mut tree.children[0], layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.wrapper.passes_on_events(event) {
            self.wrapper.content_mut().as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        self.wrapper
            .event(tree.state.downcast_mut(), event, layout, cursor, shell);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.wrapper.content().as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let state = tree.state.downcast_ref();
        self.wrapper.draw_below(state, renderer, theme, layout);
        let own_style = self
            .wrapper
            .ink(state)
            .map(|text_color| renderer::Style { text_color });
        let style = own_style.as_ref().unwrap_or(style);
        let in_software = matches!(renderer, Renderer::Secondary(_));
        self.wrapper
            .copies_below(style.text_color, in_software, &mut |place, text_color| {
                renderer.with_translation(place, |renderer| {
                    self.wrapper.content().as_widget().draw(
                        &tree.children[0],
                        renderer,
                        theme,
                        &renderer::Style { text_color },
                        layout,
                        cursor,
                        viewport,
                    );
                });
            });
        let draw = |renderer: &mut Renderer| {
            self.wrapper.content().as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        };
        match self.wrapper.placement(state, layout.bounds()) {
            Some(placement) => renderer.with_transformation(placement, draw),
            None => draw(renderer),
        }
        self.wrapper
            .draw_above(state, renderer, theme, layout, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        if !self.wrapper.shows_overlay() {
            return None;
        }
        let content = self.wrapper.content_mut().as_widget_mut();
        content.overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
