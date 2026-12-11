//! A theme's background animation, drawn with plain snapshot nodes.
//!
//! Off by default. While it is off, or the theme has no scene, the widget is
//! hidden and nothing ticks. While it plays it redraws at about 30 frames a
//! second, and only while the widget is on screen.

use crate::backend::themes;
use crate::state::{AppState, DEFAULT_THEME_NAME, Theme};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use std::cell::{Cell, RefCell};

const FRAME_INTERVAL_MICROS: i64 = 33_000;
const WAVE_STEP: f32 = 16.0;
const FALLBACK_PALETTE: gdk::RGBA = gdk::RGBA::new(1.0, 1.0, 1.0, 1.0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Aurora,
    Embers,
    Leaves,
    Scanlines,
    Facets,
    Waves,
}

impl Scene {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "aurora" => Self::Aurora,
            "embers" => Self::Embers,
            "leaves" => Self::Leaves,
            "scanlines" => Self::Scanlines,
            "facets" => Self::Facets,
            "waves" => Self::Waves,
            _ => return None,
        })
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct SceneBackdrop {
        pub scene: Cell<Option<Scene>>,
        pub palette: RefCell<Vec<gdk::RGBA>>,
        pub seconds: Cell<f64>,
        pub last_frame: Cell<i64>,
        pub tick: RefCell<Option<gtk::TickCallbackId>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SceneBackdrop {
        const NAME: &'static str = "QuadraSceneBackdrop";
        type Type = super::SceneBackdrop;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for SceneBackdrop {}

    impl WidgetImpl for SceneBackdrop {
        fn map(&self) {
            self.parent_map();
            self.obj().start();
        }

        fn unmap(&self) {
            self.obj().stop();
            self.parent_unmap();
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let Some(scene) = self.scene.get() else {
                return;
            };
            let palette = self.palette.borrow();
            let (width, height) = (widget.width() as f32, widget.height() as f32);
            draw(
                snapshot,
                scene,
                &palette,
                width,
                height,
                self.seconds.get() as f32,
            );
        }
    }
}

glib::wrapper! {
    pub struct SceneBackdrop(ObjectSubclass<imp::SceneBackdrop>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SceneBackdrop {
    fn start(&self) {
        let imp = self.imp();
        if imp.tick.borrow().is_some() || imp.scene.get().is_none() {
            return;
        }
        imp.last_frame.set(0);
        let id = self.add_tick_callback(|widget, clock| {
            let imp = widget.imp();
            let now = clock.frame_time();
            if now - imp.last_frame.get() >= FRAME_INTERVAL_MICROS {
                imp.last_frame.set(now);
                imp.seconds.set(now as f64 / 1_000_000.0);
                widget.queue_draw();
            }
            glib::ControlFlow::Continue
        });
        imp.tick.replace(Some(id));
    }

    fn stop(&self) {
        if let Some(id) = self.imp().tick.take() {
            id.remove();
        }
    }

    fn show(&self, scene: Option<(Scene, Vec<gdk::RGBA>)>) {
        let imp = self.imp();
        self.stop();
        imp.scene.set(scene.as_ref().map(|(scene, _)| *scene));
        imp.palette
            .replace(scene.map(|(_, palette)| palette).unwrap_or_default());
        self.set_visible(imp.scene.get().is_some());
        if self.is_mapped() {
            self.start();
        }
    }
}

pub fn scene_backdrop(state: &AppState) -> SceneBackdrop {
    let backdrop: SceneBackdrop = glib::Object::builder()
        .property("hexpand", true)
        .property("vexpand", true)
        .property("can-target", false)
        .property("visible", false)
        .build();

    state.follow_properties(
        &["animated-backgrounds", "theme", "imported-theme", "running"],
        glib::clone!(
            #[weak]
            backdrop,
            move |state| backdrop.show(wanted_scene(state))
        ),
    );
    backdrop
}

fn wanted_scene(state: &AppState) -> Option<(Scene, Vec<gdk::RGBA>)> {
    let animations_on = gtk::Settings::default().is_none_or(|s| s.is_gtk_enable_animations());
    // Nothing animates behind a running game: it needs every cycle.
    if !state.animated_backgrounds()
        || !animations_on
        || state.running()
        || state.theme() != Theme::Imported
    {
        return None;
    }
    let theme =
        themes::find(&state.imported_theme()).or_else(|| themes::find(DEFAULT_THEME_NAME))?;
    let scene = Scene::named(theme.scene.as_deref()?)?;
    Some((scene, theme.palette))
}

/// A cheap repeatable number in 0..1 for the `index`th thing in a scene.
fn random(index: u32, salt: u32) -> f32 {
    let mut value = index.wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA6B);
    value ^= value >> 15;
    value = value.wrapping_mul(0x2C1B_3C6D);
    value ^= value >> 12;
    (value & 0xFFFF) as f32 / 65535.0
}

fn tint(palette: &[gdk::RGBA], index: usize, alpha: f32) -> gdk::RGBA {
    let base = palette
        .get(index % palette.len().max(1))
        .copied()
        .unwrap_or(FALLBACK_PALETTE);
    gdk::RGBA::new(base.red(), base.green(), base.blue(), base.alpha() * alpha)
}

fn glow(snapshot: &gtk::Snapshot, x: f32, y: f32, radius: f32, color: gdk::RGBA) {
    let transparent = gdk::RGBA::new(color.red(), color.green(), color.blue(), 0.0);
    snapshot.append_radial_gradient(
        &graphene::Rect::new(x - radius, y - radius, radius * 2.0, radius * 2.0),
        &graphene::Point::new(x, y),
        radius,
        radius,
        0.0,
        1.0,
        &[
            gsk::ColorStop::new(0.0, color),
            gsk::ColorStop::new(1.0, transparent),
        ],
    );
}

fn draw(
    snapshot: &gtk::Snapshot,
    scene: Scene,
    palette: &[gdk::RGBA],
    width: f32,
    height: f32,
    t: f32,
) {
    match scene {
        Scene::Aurora => {
            for index in 0..3u32 {
                let phase =
                    t * (0.05 + 0.02 * index as f32) + random(index, 1) * std::f32::consts::TAU;
                let x = width * (0.5 + 0.4 * phase.sin());
                let y = height * (0.25 + 0.2 * (phase * 1.3 + index as f32).cos());
                let color = tint(palette, index as usize, 0.18);
                glow(snapshot, x, y, width.max(height) * 0.55, color);
            }
        }
        Scene::Embers | Scene::Leaves => {
            let leaves = scene == Scene::Leaves;
            for index in 0..28u32 {
                let speed = 0.03 + 0.05 * random(index, 2);
                let rise = (t * speed + random(index, 3)).fract();
                let sway = (t * 0.4 + random(index, 4) * std::f32::consts::TAU).sin() * 24.0;
                let x = width * random(index, 5) + sway;
                let y = if leaves {
                    rise * height
                } else {
                    height * (1.0 - rise)
                };
                let size = 3.0 + 6.0 * random(index, 6);
                let fade = (rise * (1.0 - rise) * 4.0).min(1.0);
                let color = tint(palette, index as usize, 0.7 * fade);
                if leaves {
                    snapshot.save();
                    snapshot.translate(&graphene::Point::new(x, y));
                    snapshot.rotate(t * 30.0 * random(index, 7) + random(index, 8) * 360.0);
                    snapshot.append_color(
                        &color,
                        &graphene::Rect::new(-size, -size * 0.5, size * 2.0, size),
                    );
                    snapshot.restore();
                } else {
                    glow(snapshot, x, y, size * 2.5, color);
                }
            }
        }
        Scene::Scanlines => {
            let line = tint(palette, 0, 0.05);
            let clear = gdk::RGBA::new(0.0, 0.0, 0.0, 0.0);
            snapshot.append_repeating_linear_gradient(
                &graphene::Rect::new(0.0, 0.0, width, height),
                &graphene::Point::new(0.0, 0.0),
                &graphene::Point::new(0.0, 4.0),
                &[
                    gsk::ColorStop::new(0.0, line),
                    gsk::ColorStop::new(0.5, line),
                    gsk::ColorStop::new(0.5, clear),
                    gsk::ColorStop::new(1.0, clear),
                ],
            );
            let band_y = ((t * 0.12).fract() * (height + 160.0)) - 80.0;
            snapshot.append_linear_gradient(
                &graphene::Rect::new(0.0, band_y - 80.0, width, 160.0),
                &graphene::Point::new(0.0, band_y - 80.0),
                &graphene::Point::new(0.0, band_y + 80.0),
                &[
                    gsk::ColorStop::new(0.0, tint(palette, 0, 0.0)),
                    gsk::ColorStop::new(0.5, tint(palette, 0, 0.06)),
                    gsk::ColorStop::new(1.0, tint(palette, 0, 0.0)),
                ],
            );
        }
        Scene::Waves => {
            for layer in 0..3u32 {
                let level = height * (0.1 + 0.07 * layer as f32);
                let amplitude = 8.0 + 5.0 * layer as f32;
                let speed = 0.5 + 0.2 * layer as f32;
                let phase = t * speed * if layer % 2 == 0 { 1.0 } else { -1.0 };
                let path = gsk::PathBuilder::new();
                path.move_to(0.0, height);
                let mut x = 0.0;
                while x <= width + WAVE_STEP {
                    let y = level + amplitude * (x * 0.012 + phase + layer as f32 * 2.0).sin();
                    path.line_to(x, y);
                    x += WAVE_STEP;
                }
                path.line_to(width + WAVE_STEP, height);
                path.close();
                snapshot.append_fill(
                    &path.to_path(),
                    gsk::FillRule::Winding,
                    &tint(palette, layer as usize, 0.07),
                );
            }
            for index in 0..10u32 {
                let rise = (t * (0.02 + 0.03 * random(index, 13)) + random(index, 14)).fract();
                let x = width * random(index, 15) + (t * 0.6 + index as f32).sin() * 10.0;
                let fade = (rise * (1.0 - rise) * 4.0).min(1.0);
                let size = 5.0 + 12.0 * random(index, 16);
                glow(
                    snapshot,
                    x,
                    height * (1.0 - rise),
                    size,
                    tint(palette, 0, 0.22 * fade),
                );
            }
        }
        Scene::Facets => {
            for index in 0..7u32 {
                let size = 80.0 + 160.0 * random(index, 9);
                let x = width * random(index, 10) + (t * 0.1 + index as f32).sin() * 30.0;
                let y = height * random(index, 11) + (t * 0.08 + index as f32).cos() * 30.0;
                snapshot.save();
                snapshot.translate(&graphene::Point::new(x, y));
                snapshot.rotate(45.0 + t * 4.0 * (random(index, 12) - 0.5));
                snapshot.append_color(
                    &tint(palette, index as usize, 0.07),
                    &graphene::Rect::new(-size / 2.0, -size / 2.0, size, size),
                );
                snapshot.restore();
            }
        }
    }
}
