use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

struct Level<'a> {
    boxes: Vec<Element<'a, Message>>,
    arrangement: Arrangement,
}

enum Arrangement {
    Level { on_the_left: usize, gap: f32 },
    BesideOrBelow { narrowest: f32, gaps: Size },
}

pub fn level<'a>(
    left: Vec<Element<'a, Message>>,
    right: Vec<Element<'a, Message>>,
    gap: f32,
) -> Element<'a, Message> {
    let on_the_left = left.len();
    Element::new(Level {
        boxes: left.into_iter().chain(right).collect(),
        arrangement: Arrangement::Level { on_the_left, gap },
    })
}

pub fn beside_or_below<'a>(
    text: Element<'a, Message>,
    controls: Element<'a, Message>,
    narrowest: f32,
    gaps: Size,
) -> Element<'a, Message> {
    Element::new(Level {
        boxes: vec![text, controls],
        arrangement: Arrangement::BesideOrBelow { narrowest, gaps },
    })
}

impl Level<'_> {
    fn beside_or_below(
        &mut self,
        trees: &mut [Tree],
        renderer: &Renderer,
        width: f32,
        narrowest: f32,
        gaps: Size,
    ) -> layout::Node {
        let mut lay_out = |at: usize, width: f32| {
            let limits = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
            let widget = self.boxes[at].as_widget_mut();
            widget.layout(&mut trees[at], renderer, &limits)
        };
        let controls = lay_out(1, width);
        let left_for_text = width - controls.size().width - gaps.width;
        if left_for_text >= narrowest {
            let text = lay_out(0, left_for_text);
            let height = text.size().height.max(controls.size().height);
            let middle = |node: &layout::Node| (height - node.size().height) / 2.0;
            let (text_y, controls_y) = (middle(&text), middle(&controls));
            let controls_x = width - controls.size().width;
            layout::Node::with_children(
                Size::new(width, height),
                vec![
                    text.move_to((0.0, text_y)),
                    controls.move_to((controls_x, controls_y)),
                ],
            )
        } else {
            let text = lay_out(0, width);
            let controls_y = text.size().height + gaps.height;
            let height = controls_y + controls.size().height;
            layout::Node::with_children(
                Size::new(width, height),
                vec![text, controls.move_to((0.0, controls_y))],
            )
        }
    }
}

impl Widget<Message, Theme, Renderer> for Level<'_> {
    fn children(&self) -> Vec<Tree> {
        self.boxes.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.boxes);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let (on_the_left, gap) = match self.arrangement {
            Arrangement::BesideOrBelow { narrowest, gaps } => {
                let trees = &mut tree.children;
                return self.beside_or_below(trees, renderer, width, narrowest, gaps);
            }
            Arrangement::Level { on_the_left, gap } => (on_the_left, gap),
        };
        let left_width = ((width - gap) / 2.0).round();
        let widths = [left_width, width - gap - left_width];

        let (left, right) = self.boxes.split_at_mut(on_the_left);
        let (left_trees, right_trees) = tree.children.split_at_mut(on_the_left);
        let sides = [(left, left_trees), (right, right_trees)];
        let lay_out = |element: &mut Element<'_, Message>, tree: &mut Tree, width, least| {
            let limits = layout::Limits::with_compression(
                Size::new(width, least),
                Size::new(width, f32::INFINITY),
                Size::new(false, true),
            );
            element.as_widget_mut().layout(tree, renderer, &limits)
        };
        let mut nodes = [Vec::new(), Vec::new()];
        let mut heights = [0.0_f32; 2];
        let mut sides = sides.into_iter().zip(widths).collect::<Vec<_>>();
        for (side, ((boxes, trees), width)) in sides.iter_mut().enumerate() {
            for (element, tree) in boxes.iter_mut().zip(trees.iter_mut()) {
                nodes[side].push(lay_out(element, tree, *width, 0.0));
            }
            let gaps = gap * nodes[side].len().saturating_sub(1) as f32;
            let boxes = nodes[side].iter().map(|node| node.size().height);
            heights[side] = boxes.sum::<f32>() + gaps;
        }
        let height = heights[0].max(heights[1]);
        for (side, ((boxes, trees), width)) in sides.iter_mut().enumerate() {
            let missing = height - heights[side];
            if missing > 0.0
                && let (Some(element), Some(tree), Some(node)) =
                    (boxes.last_mut(), trees.last_mut(), nodes[side].last_mut())
            {
                *node = lay_out(element, tree, *width, node.size().height + missing);
            }
        }

        let starts = [0.0, left_width + gap];
        let placed = nodes.into_iter().zip(starts).flat_map(|(nodes, x)| {
            let mut y = 0.0;
            nodes.into_iter().map(move |node| {
                let at = y;
                y += node.size().height + gap;
                node.move_to((x, at))
            })
        });
        layout::Node::with_children(Size::new(width, height), placed.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let parts = self.boxes.iter_mut().zip(&mut tree.children);
            for ((element, tree), layout) in parts.zip(layout.children()) {
                let widget = element.as_widget_mut();
                widget.operate(tree, layout, renderer, operation);
            }
        });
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
        let parts = self.boxes.iter_mut().zip(&mut tree.children);
        for ((element, tree), layout) in parts.zip(layout.children()) {
            element.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let parts = self.boxes.iter().zip(&tree.children);
        parts
            .zip(layout.children())
            .map(|((element, tree), layout)| {
                let widget = element.as_widget();
                widget.mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let parts = self.boxes.iter().zip(&tree.children);
        for ((element, tree), layout) in parts.zip(layout.children()) {
            if layout.bounds().intersects(viewport) {
                let widget = element.as_widget();
                widget.draw(tree, renderer, theme, style, layout, cursor, viewport);
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(
            &mut self.boxes,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
