use crate::components::motion::{FRAME, can_run_on};
use crate::components::style::Look;
use crate::components::wrapper::{Wrapper, wrapped};
use crate::quadra::Message;
use iced::advanced::layout::Layout;
use iced::advanced::{Shell, mouse, renderer};
use iced::time::Instant;
use iced::{Element, Event, Rectangle, Renderer, Theme, window};

const TURN: f32 = 1.1;
const LINE_HEIGHT: f32 = 2.0;
const LINE_SHARE: f32 = 0.35;

struct RunningLine<'a> {
    content: Element<'a, Message>,
    look: Look,
    runs: bool,
}

struct Run {
    started: Instant,
    turn: f32,
}

pub fn under_running_line<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
    runs: bool,
) -> Element<'a, Message> {
    wrapped(RunningLine {
        content: content.into(),
        look,
        runs,
    })
}

fn line_at(turn: f32, width: f32) -> (f32, f32) {
    let eased = turn * turn * (3.0 - 2.0 * turn);
    let length = width * LINE_SHARE;
    let start = (width + length) * eased - length;
    (start.max(0.0), (start + length).min(width))
}

impl<'a> Wrapper<'a> for RunningLine<'a> {
    type State = Run;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> Run {
        Run {
            started: Instant::now(),
            turn: 0.5,
        }
    }

    fn event(
        &mut self,
        run: &mut Run,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && (self.runs && can_run_on())
        {
            let elapsed = now.saturating_duration_since(run.started).as_secs_f32();
            run.turn = elapsed / TURN % 1.0;
            shell.request_redraw_at(*now + FRAME);
        }
    }

    fn draw_above(
        &self,
        run: &Run,
        renderer: &mut Renderer,
        _theme: &Theme,
        layout: Layout<'_>,
        _viewport: &Rectangle,
    ) {
        if !self.runs {
            return;
        }
        use iced::advanced::Renderer as _;
        let bounds = layout.bounds();
        let (start, end) = line_at(run.turn, bounds.width);
        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x + start,
                    y: bounds.y + bounds.height - LINE_HEIGHT,
                    width: end - start,
                    height: LINE_HEIGHT,
                },
                ..renderer::Quad::default()
            },
            self.look.accent,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_stays_inside_the_button() {
        for step in 0..=10 {
            let (start, end) = line_at(step as f32 / 10.0, 200.0);
            assert!(start >= 0.0 && end <= 200.0 && start <= end);
        }
    }
}
