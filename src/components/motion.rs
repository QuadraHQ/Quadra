use super::palette::mix;
use super::wrapper::{Wrapper, wrapped};
use crate::quadra::Message;
use crate::state::Animations;
use iced::advanced::layout::Layout;
use iced::advanced::{Shell, mouse};
use iced::time::{Duration, Instant};
use iced::{Color, Element, Event, Rectangle, Transformation, Vector, window};
use std::cell::Cell;

pub const UNFOLDS_FROM: Vector = Vector::new(0.0, -6.0);
pub const HELD_SCALE: f32 = 1.15;
pub const HOLD: Duration = Duration::from_millis(90);
pub const PRESS: Duration = Duration::from_millis(110);
pub const HOVER: Duration = Duration::from_millis(160);
pub const SHORT: Duration = Duration::from_millis(180);
pub const SHIFT: Duration = Duration::from_millis(640);
pub const LONG: Duration = Duration::from_millis(260);
const LONGEST_REDUCED_FADE: Duration = Duration::from_millis(120);
pub const FRAME: Duration = Duration::from_millis(8);

thread_local! {
    static ALLOWED: Cell<Animations> = const { Cell::new(Animations::Off) };
    static FOLLOWS_A_KEY: Cell<bool> = const { Cell::new(false) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Movement,
    Fade,
    MovementAfterKeysToo,
    FadeAfterKeysToo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    Settling,
    Overshooting,
    Gliding,
}

impl Curve {
    fn at(self, progress: f32) -> f32 {
        match self {
            Self::Settling => eased(progress),
            Self::Gliding => gliding(progress),
            Self::Overshooting => {
                let left = progress.clamp(0.0, 1.0) - 1.0;
                1.0 + 2.4 * left.powi(3) + 1.4 * left.powi(2)
            }
        }
    }
}

pub fn allow(animations: Animations) {
    ALLOWED.set(animations);
}

pub fn follows_a_key(follows: bool) {
    FOLLOWS_A_KEY.set(follows);
}

pub fn is_after_a_key() -> bool {
    FOLLOWS_A_KEY.get()
}

pub fn allowed_time(kind: Kind, time: Duration) -> Option<Duration> {
    match (ALLOWED.get(), kind) {
        (_, Kind::Movement | Kind::Fade) if FOLLOWS_A_KEY.get() => None,
        (Animations::Full, _) => Some(time),
        (Animations::Reduced, Kind::Fade | Kind::FadeAfterKeysToo) => {
            Some(time.min(LONGEST_REDUCED_FADE))
        }
        (Animations::Reduced, Kind::Movement | Kind::MovementAfterKeysToo)
        | (Animations::Off, _) => None,
    }
}

pub fn can_run_on() -> bool {
    ALLOWED.get() == Animations::Full
}

pub fn eased(progress: f32) -> f32 {
    1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(5)
}

pub fn gliding(progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    if progress < 0.5 {
        4.0 * progress.powi(3)
    } else {
        1.0 - (2.0 - 2.0 * progress).powi(3) / 2.0
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Glide {
    from: f32,
    to: f32,
    value: f32,
    started: Option<(Instant, Duration)>,
    curve: Curve,
}

impl Glide {
    pub fn at(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            value,
            started: None,
            curve: Curve::Settling,
        }
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn is_moving(&self) -> bool {
        self.started.is_some()
    }

    pub fn go(&mut self, to: f32, kind: Kind, time: Duration) {
        self.go_along(Curve::Settling, to, kind, time);
    }

    pub fn go_along(&mut self, curve: Curve, to: f32, kind: Kind, time: Duration) {
        if to == self.to {
            return;
        }
        self.to = to;
        self.curve = curve;
        self.from = self.value;
        self.started = allowed_time(kind, time).map(|time| (Instant::now(), time));
        if self.started.is_none() {
            self.value = to;
        }
    }

    pub fn restart(&mut self, from: f32, to: f32, kind: Kind, time: Duration) {
        *self = Self::at(from);
        self.go(to, kind, time);
    }

    pub fn advance(&mut self, now: Instant) {
        let Some((started, time)) = self.started else {
            return;
        };
        let progress = now.saturating_duration_since(started).as_secs_f32() / time.as_secs_f32();
        self.value = self.from + (self.to - self.from) * self.curve.at(progress);
        if progress >= 1.0 {
            self.value = self.to;
            self.started = None;
        }
    }

    pub fn follow(&mut self, event: &Event, shell: &mut Shell<'_, Message>) {
        if !self.is_moving() {
            return;
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            self.advance(*now);
            if self.is_moving() {
                shell.request_redraw();
            }
        } else {
            shell.request_redraw();
        }
    }
}

pub fn scaled_around_center(bounds: Rectangle, scale: f32) -> Transformation {
    let center = bounds.center();
    Transformation::translate(center.x, center.y)
        * Transformation::scale(scale)
        * Transformation::translate(-center.x, -center.y)
}

struct Arrives<'a> {
    content: Element<'a, Message>,
    key: u64,
    distance: f32,
    keeps_focus: bool,
}

struct Arrival {
    key: u64,
    remaining: Glide,
}

pub fn arrives<'a>(
    content: impl Into<Element<'a, Message>>,
    key: u64,
    distance: f32,
) -> Element<'a, Message> {
    wrapped(Arrives {
        content: content.into(),
        key,
        distance,
        keeps_focus: false,
    })
}

pub fn arrives_keeping_focus<'a>(
    content: impl Into<Element<'a, Message>>,
    key: u64,
    distance: f32,
) -> Element<'a, Message> {
    wrapped(Arrives {
        content: content.into(),
        key,
        distance,
        keeps_focus: true,
    })
}

impl<'a> Wrapper<'a> for Arrives<'a> {
    type State = Arrival;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> Arrival {
        Arrival {
            key: self.key,
            remaining: Glide::at(0.0),
        }
    }

    fn is_something_else(&self, arrival: &Arrival) -> bool {
        arrival.key != self.key && !self.keeps_focus
    }

    fn changed(&self, arrival: &mut Arrival) {
        if arrival.key != self.key {
            arrival.key = self.key;
            arrival.remaining.restart(1.0, 0.0, Kind::Movement, SHORT);
        }
    }

    fn event(
        &mut self,
        arrival: &mut Arrival,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        arrival.remaining.follow(event, shell);
    }

    fn placement(&self, arrival: &Arrival, _bounds: Rectangle) -> Option<Transformation> {
        let remaining = arrival.remaining.value();
        (remaining != 0.0).then(|| Transformation::translate(0.0, self.distance * remaining))
    }
}

struct Appears<'a> {
    content: Element<'a, Message>,
    from: Vector,
}

struct Appearance(Glide);

pub fn appears<'a>(content: impl Into<Element<'a, Message>>, from: Vector) -> Element<'a, Message> {
    wrapped(Appears {
        content: content.into(),
        from,
    })
}

impl<'a> Wrapper<'a> for Appears<'a> {
    type State = Appearance;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> Appearance {
        let mut remaining = Glide::at(1.0);
        remaining.go(0.0, Kind::Movement, SHORT);
        Appearance(remaining)
    }

    fn event(
        &mut self,
        Appearance(remaining): &mut Appearance,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        remaining.follow(event, shell);
    }

    fn placement(
        &self,
        Appearance(remaining): &Appearance,
        _bounds: Rectangle,
    ) -> Option<Transformation> {
        let remaining = remaining.value();
        (remaining != 0.0)
            .then(|| Transformation::translate(self.from.x * remaining, self.from.y * remaining))
    }
}

struct FadingInk<'a> {
    content: Element<'a, Message>,
    faint: Color,
    full: Color,
    is_full: bool,
}

struct InkState(Glide);

pub fn fading_ink<'a>(
    content: impl Into<Element<'a, Message>>,
    (faint, full): (Color, Color),
    is_full: bool,
) -> Element<'a, Message> {
    wrapped(FadingInk {
        content: content.into(),
        faint,
        full,
        is_full,
    })
}

impl<'a> Wrapper<'a> for FadingInk<'a> {
    type State = InkState;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> InkState {
        InkState(Glide::at(f32::from(self.is_full)))
    }

    fn changed(&self, InkState(share): &mut InkState) {
        share.go(f32::from(self.is_full), Kind::Fade, PRESS);
    }

    fn event(
        &mut self,
        InkState(share): &mut InkState,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        share.follow(event, shell);
    }

    fn ink(&self, InkState(share): &InkState) -> Option<Color> {
        Some(mix(self.faint, self.full, share.value()))
    }
}

pub fn key_of(shown: impl std::hash::Hash) -> u64 {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    shown.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started(glide: &Glide) -> Instant {
        glide.started.unwrap().0
    }

    #[test]
    fn nothing_moves_when_animations_are_off_or_a_key_did_it() {
        let mut glide = Glide::at(0.0);
        allow(Animations::Off);
        glide.go(1.0, Kind::Fade, LONG);
        assert!(!glide.is_moving());
        assert_eq!(glide.value(), 1.0);

        allow(Animations::Full);
        follows_a_key(true);
        glide.go(0.0, Kind::Movement, LONG);
        assert_eq!(glide.value(), 0.0);
        follows_a_key(false);
    }

    #[test]
    fn reduced_motion_only_fades_and_briefly() {
        allow(Animations::Reduced);
        assert_eq!(allowed_time(Kind::Movement, LONG), None);
        assert_eq!(allowed_time(Kind::Fade, LONG), Some(LONGEST_REDUCED_FADE));
        assert_eq!(allowed_time(Kind::Fade, PRESS), Some(PRESS));
    }

    #[test]
    fn every_frame_rate_follows_the_same_path_and_stops_on_the_value() {
        allow(Animations::Full);
        for (curve, furthest) in [
            (Curve::Settling, 1.0),
            (Curve::Overshooting, 1.08),
            (Curve::Gliding, 1.0),
        ] {
            for frame in [2.0, 8.3, 16.7] {
                let mut glide = Glide::at(0.0);
                glide.go_along(curve, 1.0, Kind::Movement, LONG);
                let start = started(&glide);
                let mut turns = 0;
                let mut last = 0.0;
                let mut is_rising = true;
                for step in 1.. {
                    let passed = Duration::from_secs_f32(frame * step as f32 / 1000.0);
                    glide.advance(start + passed);
                    if !glide.is_moving() {
                        break;
                    }
                    let expected = curve.at(passed.as_secs_f32() / LONG.as_secs_f32());
                    assert!((glide.value() - expected).abs() < 0.001);
                    assert!((0.0..=furthest).contains(&glide.value()));
                    if (glide.value() >= last) != is_rising {
                        is_rising = !is_rising;
                        turns += 1;
                    }
                    last = glide.value();
                }
                assert_eq!(glide.value(), 1.0);
                assert_eq!(turns, usize::from(curve == Curve::Overshooting));
            }
        }
    }

    #[test]
    fn a_switch_also_moves_after_a_key() {
        allow(Animations::Full);
        follows_a_key(true);
        assert_eq!(allowed_time(Kind::MovementAfterKeysToo, SHORT), Some(SHORT));
        assert_eq!(allowed_time(Kind::Movement, SHORT), None);
        allow(Animations::Reduced);
        assert_eq!(allowed_time(Kind::MovementAfterKeysToo, SHORT), None);
        assert_eq!(allowed_time(Kind::FadeAfterKeysToo, PRESS), Some(PRESS));
        follows_a_key(false);
    }

    #[test]
    fn a_change_midway_goes_on_from_where_it_is_and_then_rests() {
        allow(Animations::Full);
        let mut glide = Glide::at(0.0);
        glide.go(1.0, Kind::Movement, LONG);
        glide.advance(started(&glide) + LONG / 4);
        let midway = glide.value();
        assert!(midway > 0.0 && midway < 1.0);

        glide.go(0.0, Kind::Movement, LONG);
        assert_eq!(glide.value(), midway);
        glide.advance(started(&glide) + LONG / 8);
        assert!(glide.value() < midway && glide.value() > 0.0);
        glide.advance(started(&glide) + LONG);
        assert_eq!(glide.value(), 0.0);
        assert!(!glide.is_moving());
    }
}
