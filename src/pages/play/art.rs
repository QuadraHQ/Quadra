use super::art_layers::{ArtLayers, Layer};
use super::readable::{CornerSpot, corner_share};
use crate::components::gpu_or::gpu_or;
use crate::components::motion::{Curve, FRAME, Glide, Kind, SHIFT};
use crate::components::palette::mix;
use crate::quadra::Message;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::Widget;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{mouse, renderer};
use iced::time::Instant;
use iced::widget::image::{self, FilterMethod, Handle};
use iced::widget::shader;
use iced::{
    Color, ContentFit, Element, Event, Length, Rectangle, Renderer, Rotation, Size, Theme, border,
    window,
};
use std::cell::RefCell;

const CORNER_PICTURE: (u32, u32) = (96, 64);
const SHOWN_FROM_TOP: f32 = 0.3;
const MOST_LAYERS: usize = 3;

pub struct Art {
    pub game: u64,
    pub picture: Handle,
    pub corner: CornerSpot,
}

pub fn art_backdrop<'a>(art: Art) -> Element<'a, Message> {
    let still = StillArt {
        picture: art.picture.clone(),
        corner: art.corner.clone(),
    };
    gpu_or(
        shader::Shader::new(art)
            .width(Length::Fill)
            .height(Length::Fill),
        Element::new(still),
    )
}

pub fn part_shaped_like(shape: Size, picture: Size) -> Rectangle {
    let scale = (picture.width / shape.width.max(1.0)).min(picture.height / shape.height.max(1.0));
    let width = shape.width.max(1.0) * scale / picture.width;
    let height = shape.height.max(1.0) * scale / picture.height;
    Rectangle {
        x: (1.0 - width) / 2.0,
        y: (1.0 - height) * SHOWN_FROM_TOP,
        width,
        height,
    }
}

fn size_of(picture: &Handle) -> Option<Size> {
    match picture {
        Handle::Rgba { width, height, .. } => Some(Size::new(*width as f32, *height as f32)),
        Handle::Path(..) | Handle::Bytes(..) => None,
    }
}

struct Shown {
    picture: Handle,
    corner: Option<Color>,
    presence: Glide,
}

#[derive(Default)]
pub struct Arts {
    game: Option<u64>,
    shown: Vec<Shown>,
}

impl Arts {
    fn show(&mut self, art: &Art, now: Instant) {
        let previous = self.game.replace(art.game);
        if previous != Some(art.game) {
            let is_first = self.shown.is_empty();
            let mut presence = Glide::at(if is_first { 1.0 } else { 0.0 });
            presence.go_along(Curve::Gliding, 1.0, Kind::FadeAfterKeysToo, SHIFT);
            self.shown.push(Shown {
                picture: art.picture.clone(),
                corner: None,
                presence,
            });
        }
        if let Some(newest) = self.shown.last_mut() {
            newest.picture = art.picture.clone();
            newest.corner = art.corner.get();
        }
        for shown in &mut self.shown {
            shown.presence.advance(now);
        }
        let covering = self
            .shown
            .iter()
            .rposition(|shown| !shown.presence.is_moving());
        let too_many = self.shown.len().saturating_sub(MOST_LAYERS);
        self.shown.drain(..covering.unwrap_or(0).max(too_many));
    }

    fn corner(&self) -> Option<Color> {
        self.shown.iter().fold(None, |below, shown| {
            let above = shown.corner?;
            Some(below.map_or(above, |below| mix(below, above, shown.presence.value())))
        })
    }

    fn is_changing(&self) -> bool {
        self.shown.iter().any(|shown| shown.presence.is_moving())
    }
}

impl shader::Program<Message> for Art {
    type State = Arts;
    type Primitive = ArtLayers;

    fn update(
        &self,
        arts: &mut Arts,
        event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<shader::Action<Message>> {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return None;
        };
        arts.show(self, *now);
        arts.is_changing()
            .then(|| shader::Action::request_redraw_at(*now + FRAME))
    }

    fn draw(&self, arts: &Arts, _cursor: mouse::Cursor, bounds: Rectangle) -> ArtLayers {
        let pictures = arts.shown.iter().filter_map(|shown| {
            Some(Layer {
                picture: shown.picture.clone(),
                part: part_shaped_like(bounds.size(), size_of(&shown.picture)?),
                opacity: shown.presence.value(),
            })
        });
        ArtLayers {
            pictures: pictures.collect(),
            corner: arts.corner(),
        }
    }
}

struct StillArt {
    picture: Handle,
    corner: CornerSpot,
}

struct StillCorner {
    color: Color,
    picture: Handle,
}

impl StillCorner {
    fn of(color: Color) -> Self {
        let (width, height) = CORNER_PICTURE;
        let [red, green, blue, _] = color.into_rgba8();
        let pixels: Vec<u8> = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let across = (x as f32 + 0.5) / width as f32;
                let up = 1.0 - (y as f32 + 0.5) / height as f32;
                let share = corner_share(across, up) * color.a;
                [red, green, blue, (share * 255.0).round() as u8]
            })
            .collect();
        Self {
            color,
            picture: Handle::from_rgba(width, height, pixels),
        }
    }
}

fn draw_picture(
    renderer: &mut Renderer,
    layout: Layout<'_>,
    picture: &Handle,
    part: Option<Rectangle<u32>>,
) {
    image::draw(
        renderer,
        layout,
        picture,
        part,
        border::Radius::default(),
        ContentFit::Fill,
        FilterMethod::default(),
        Rotation::default(),
        1.0,
        1.0,
    );
}

impl Widget<Message, Theme, Renderer> for StillArt {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RefCell<StillCorner>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RefCell::new(StillCorner::of(Color::TRANSPARENT)))
    }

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
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if let Some(size) = size_of(&self.picture) {
            let part = part_shaped_like(bounds.size(), size);
            let part = Rectangle {
                x: (part.x * size.width) as u32,
                y: (part.y * size.height) as u32,
                width: (part.width * size.width) as u32,
                height: (part.height * size.height) as u32,
            };
            draw_picture(renderer, layout, &self.picture, Some(part));
        }
        if let Some(color) = self.corner.get() {
            let mut corner = tree
                .state
                .downcast_ref::<RefCell<StillCorner>>()
                .borrow_mut();
            if corner.color != color {
                *corner = StillCorner::of(color);
            }
            draw_picture(renderer, layout, &corner.picture, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::motion;
    use crate::state::Animations;

    #[test]
    fn the_picture_is_cut_to_the_shape_of_the_page() {
        let picture = Size::new(768.0, 432.0);
        let wide = part_shaped_like(Size::new(1600.0, 400.0), picture);
        assert!((wide.width - 1.0).abs() < 0.001 && (wide.height - 192.0 / 432.0).abs() < 0.001);
        let tall = part_shaped_like(Size::new(360.0, 720.0), picture);
        assert!((tall.width - 216.0 / 768.0).abs() < 0.001 && (tall.height - 1.0).abs() < 0.001);
        assert!(part_shaped_like(Size::ZERO, picture).width.is_finite());
    }

    #[test]
    fn games_chosen_quickly_melt_into_each_other_and_only_the_last_stays() {
        motion::allow(Animations::Full);
        let art = |game| Art {
            game,
            picture: Handle::from_rgba(1, 1, vec![0; 4]),
            corner: CornerSpot::default(),
        };
        let mut arts = Arts::default();
        let start = Instant::now();
        arts.show(&art(1), start);
        assert!(!arts.is_changing());
        for game in 2..=6 {
            arts.show(&art(game), start);
            assert!(arts.is_changing());
            assert!(arts.shown.len() <= MOST_LAYERS);
        }
        arts.show(&art(6), Instant::now() + SHIFT);
        assert!(!arts.is_changing());
        assert_eq!(arts.shown.len(), 1);
    }
}
