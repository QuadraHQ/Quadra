use super::palette::{Color, hue_of};
use gtk::prelude::*;
use gtk::{cairo, glib};
use std::cell::Cell;
use std::f64::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

const HEIGHT: i32 = 170;
const HUES_WIDTH: f64 = 24.0;
const GAP: f64 = 12.0;
const HANDLE: f64 = 16.0;
const RADIUS: f64 = 10.0;
const HUE_STOPS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hsv {
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Hsv {
    fn of(color: Color) -> Self {
        let Color { r, g, b, .. } = color;
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let spread = most - least;
        Self {
            hue: hue_of(color),
            saturation: if most > 0.0 { spread / most } else { 0.0 },
            value: most,
        }
    }

    fn color(self) -> Color {
        let channel = |offset: f32| {
            let position = (offset + self.hue / 60.0).rem_euclid(6.0);
            let share = position.min(4.0 - position).clamp(0.0, 1.0);
            ((self.value - self.value * self.saturation * share) * 255.0).round() as u8
        };
        Color::from_rgb8(channel(5.0), channel(3.0), channel(1.0))
    }

    fn pure(self) -> Self {
        Self {
            saturation: 1.0,
            value: 1.0,
            ..self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Shades,
    Hues,
}

fn shades_width(width: f64) -> f64 {
    width - HUES_WIDTH - GAP
}

fn part_at(x: f64, width: f64) -> Option<Part> {
    if x <= shades_width(width) {
        Some(Part::Shades)
    } else if x >= width - HUES_WIDTH {
        Some(Part::Hues)
    } else {
        None
    }
}

fn picked_at(picked: Hsv, part: Part, (x, y): (f64, f64), (width, height): (f64, f64)) -> Hsv {
    let down = (y / height).clamp(0.0, 1.0) as f32;
    match part {
        Part::Shades => Hsv {
            saturation: (x / shades_width(width)).clamp(0.0, 1.0) as f32,
            value: 1.0 - down,
            ..picked
        },
        Part::Hues => Hsv {
            hue: down * 359.9,
            ..picked
        },
    }
}

#[derive(Clone)]
pub struct ColorPicker {
    pub widget: gtk::DrawingArea,
    picked: Rc<Cell<Hsv>>,
}

type Dragging = Rc<Cell<Option<Part>>>;
type WhenPicked = Rc<dyn Fn(Color, bool)>;

impl ColorPicker {
    pub fn new(when_picked: impl Fn(Color, bool) + 'static) -> Self {
        let picked = Rc::new(Cell::new(Hsv::of(Color::BLACK)));
        let widget = gtk::DrawingArea::builder()
            .content_height(HEIGHT)
            .hexpand(true)
            .build();
        widget.set_cursor_from_name(Some("crosshair"));
        widget.set_draw_func(glib::clone!(
            #[strong]
            picked,
            move |_, canvas, width, height| {
                draw(canvas, picked.get(), (f64::from(width), f64::from(height)))
                    .unwrap_or_else(|error| eprintln!("Couldn't draw the colour picker: {error}"));
            }
        ));
        let picker = Self { widget, picked };
        picker.follow_pointer(Rc::new(when_picked));
        picker
    }

    pub fn show(&self, color: Color) {
        if self.picked.get().color() != color {
            self.picked.set(Hsv::of(color));
            self.widget.queue_draw();
        }
    }

    fn follow_pointer(&self, when_picked: WhenPicked) {
        let dragging = Dragging::default();
        let pick = {
            let picker = self.clone();
            let (dragging, when_picked) = (dragging.clone(), when_picked.clone());
            move |x: f64, y: f64| {
                let Some(part) = dragging.get() else {
                    return;
                };
                let size = (
                    f64::from(picker.widget.width()),
                    f64::from(picker.widget.height()),
                );
                let picked = picked_at(picker.picked.get(), part, (x, y), size);
                if picker.picked.replace(picked) != picked {
                    picker.widget.queue_draw();
                    when_picked(picked.color(), false);
                }
            }
        };
        let drag = gtk::GestureDrag::new();
        drag.connect_drag_begin({
            let (picker, dragging, pick) = (self.clone(), dragging.clone(), pick.clone());
            move |_, x, y| {
                dragging.set(part_at(x, f64::from(picker.widget.width())));
                pick(x, y);
            }
        });
        drag.connect_drag_update(move |drag, across, down| {
            if let Some((x, y)) = drag.start_point() {
                pick(x + across, y + down);
            }
        });
        let picked = self.picked.clone();
        drag.connect_drag_end(move |_, _, _| {
            if dragging.take().is_some() {
                when_picked(picked.get().color(), true);
            }
        });
        self.widget.add_controller(drag);
    }
}

fn draw(
    canvas: &cairo::Context,
    picked: Hsv,
    (width, height): (f64, f64),
) -> Result<(), cairo::Error> {
    let shades = shades_width(width);
    let across = cairo::LinearGradient::new(0.0, 0.0, shades, 0.0);
    add_stop(&across, 0.0, Color::WHITE);
    add_stop(&across, 1.0, picked.pure().color());
    let down = cairo::LinearGradient::new(0.0, 0.0, 0.0, height);
    add_stop(&down, 0.0, Color::BLACK.with_alpha(0.0));
    add_stop(&down, 1.0, Color::BLACK);
    for gradient in [&across, &down] {
        rounded(canvas, 0.0, 0.0, shades, height, RADIUS);
        canvas.set_source(gradient)?;
        canvas.fill()?;
    }

    let hues = cairo::LinearGradient::new(0.0, 0.0, 0.0, height);
    for stop in 0..=HUE_STOPS {
        let share = stop as f32 / HUE_STOPS as f32;
        let hue = Hsv {
            hue: share * 360.0,
            ..picked.pure()
        };
        add_stop(&hues, f64::from(share), hue.color());
    }
    rounded(canvas, width - HUES_WIDTH, 0.0, HUES_WIDTH, height, RADIUS);
    canvas.set_source(&hues)?;
    canvas.fill()?;

    handle(
        canvas,
        shades * f64::from(picked.saturation),
        height * f64::from(1.0 - picked.value),
        picked.color(),
    )?;
    handle(
        canvas,
        width - HUES_WIDTH / 2.0,
        height * f64::from(picked.hue) / 360.0,
        picked.pure().color(),
    )
}

fn add_stop(gradient: &cairo::LinearGradient, at: f64, color: Color) {
    gradient.add_color_stop_rgba(
        at,
        f64::from(color.r),
        f64::from(color.g),
        f64::from(color.b),
        f64::from(color.a),
    );
}

pub fn use_color(canvas: &cairo::Context, color: Color) {
    canvas.set_source_rgba(
        f64::from(color.r),
        f64::from(color.g),
        f64::from(color.b),
        f64::from(color.a),
    );
}

fn handle(canvas: &cairo::Context, x: f64, y: f64, color: Color) -> Result<(), cairo::Error> {
    for (size, fill) in [
        (HANDLE, Color::BLACK),
        (HANDLE - 2.0, Color::WHITE),
        (HANDLE - 6.0, color),
    ] {
        rounded(canvas, x - size / 2.0, y - size / 2.0, size, size, 4.0);
        use_color(canvas, fill);
        canvas.fill()?;
    }
    Ok(())
}

fn rounded(canvas: &cairo::Context, x: f64, y: f64, width: f64, height: f64, radius: f64) {
    let (right, bottom) = (x + width - radius, y + height - radius);
    canvas.new_sub_path();
    canvas.arc(right, y + radius, radius, -FRAC_PI_2, 0.0);
    canvas.arc(right, bottom, radius, 0.0, FRAC_PI_2);
    canvas.arc(x + radius, bottom, radius, FRAC_PI_2, PI);
    canvas.arc(x + radius, y + radius, radius, PI, PI + FRAC_PI_2);
    canvas.close_path();
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f64, f64) = (236.0, 100.0);

    #[test]
    fn colors_survive_the_way_there_and_back() {
        for [red, green, blue] in [
            [0, 0, 0],
            [255, 255, 255],
            [18, 52, 86],
            [255, 0, 1],
            [75, 85, 214],
            [120, 121, 119],
        ] {
            let color = Color::from_rgb8(red, green, blue);
            assert_eq!(Hsv::of(color).color(), color);
        }
    }

    #[test]
    fn corners_reach_the_extremes_and_grey_keeps_its_hue() {
        let blue = Hsv::of(Color::from_rgb8(0, 0, 255));
        let at = |x, y| picked_at(blue, Part::Shades, (x, y), SIZE);
        assert_eq!(at(-5.0, -5.0).color(), Color::WHITE);
        assert_eq!(at(500.0, 0.0).color(), Color::from_rgb8(0, 0, 255));
        assert_eq!(at(100.0, 500.0).color(), Color::BLACK);
        assert_eq!(at(0.0, 50.0).hue, blue.hue);
    }
}
