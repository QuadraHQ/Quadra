use super::readable::{blended_in_light, shade_under};
use crate::components::style::Look;
use crate::components::wrapper::{Wrapper, wrapped};
use crate::quadra::Message;
use iced::{Color, Element, Vector};
use std::f32::consts::TAU;

struct Ring {
    radius: f32,
    copies: u16,
    strength: f32,
}

const fn ring(radius: f32, copies: u16, strength: f32) -> Ring {
    Ring {
        radius,
        copies,
        strength,
    }
}

const LOWER_SHARE: f32 = 0.12;
const AROUND_THE_NAME: [Ring; 5] = [
    ring(21.0, 18, 0.012),
    ring(14.0, 16, 0.02),
    ring(8.0, 12, 0.032),
    ring(4.0, 10, 0.05),
    ring(1.5, 8, 0.07),
];
const AROUND_THE_LINE: [Ring; 5] = [
    ring(14.0, 16, 0.015),
    ring(9.0, 14, 0.035),
    ring(5.0, 12, 0.07),
    ring(2.5, 10, 0.13),
    ring(1.0, 8, 0.2),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Letters {
    Name,
    Line,
}

struct LetterShadow<'a> {
    content: Element<'a, Message>,
    look: Look,
    letters: Option<Letters>,
}

struct Shadowed;

pub fn letter_shadow<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
    letters: Option<Letters>,
) -> Element<'a, Message> {
    wrapped(LetterShadow {
        content: content.into(),
        look,
        letters,
    })
}

fn copies(rings: &[Ring]) -> impl Iterator<Item = (Vector, f32)> {
    rings.iter().flat_map(|ring| {
        (0..ring.copies).map(|copy| {
            let angle = f32::from(copy) / f32::from(ring.copies) * TAU;
            let place = Vector::new(
                angle.cos() * ring.radius,
                angle.sin() * ring.radius + ring.radius * LOWER_SHARE,
            );
            (place, ring.strength)
        })
    })
}

impl<'a> Wrapper<'a> for LetterShadow<'a> {
    type State = Shadowed;

    fn content(&self) -> &Element<'a, Message> {
        &self.content
    }

    fn content_mut(&mut self) -> &mut Element<'a, Message> {
        &mut self.content
    }

    fn state(&self) -> Shadowed {
        Shadowed
    }

    fn copies_below(&self, ink: Color, in_software: bool, draw: &mut dyn FnMut(Vector, Color)) {
        let rings: &[Ring] = match self.letters {
            Some(Letters::Name) if in_software => &[ring(1.5, 8, 0.16)],
            Some(Letters::Line) if in_software => &[ring(1.0, 8, 0.3)],
            Some(Letters::Name) => &AROUND_THE_NAME,
            Some(Letters::Line) => &AROUND_THE_LINE,
            None => return,
        };
        let shade = shade_under(self.look, ink);
        for (place, strength) in copies(rings) {
            let opacity = if in_software {
                strength
            } else {
                blended_in_light(strength, shade)
            };
            draw(place, shade.scale_alpha(opacity));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shadow_lies_all_around_the_letters_and_a_little_lower() {
        for rings in [&AROUND_THE_NAME, &AROUND_THE_LINE] {
            let copies: Vec<_> = copies(rings).collect();
            let sum =
                |of: fn(&Vector) -> f32| copies.iter().map(|(place, _)| of(place)).sum::<f32>();
            assert!(sum(|place| place.x).abs() < 0.01);
            assert!(sum(|place| place.y) > 0.0);
        }
    }
}
