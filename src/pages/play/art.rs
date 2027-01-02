use crate::components::palette::Color;
use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use std::cell::{Cell, RefCell};

pub const CORNER_REACH: (f32, f32) = (1.06, 1.12);
const SHOWN_FROM_TOP: f32 = 0.3;
const SHADE_STOPS: usize = 24;
const FADE_MILLISECONDS: u32 = 320;
const BLURRED_SIZE: (f32, f32) = (640.0, 360.0);
const BLUR_RADIUS: f32 = 12.0;

pub fn part_shaped_like(shape: (f32, f32), picture: (f32, f32)) -> graphene::Rect {
    let (width, height) = (shape.0.max(1.0), shape.1.max(1.0));
    let scale = (picture.0 / width).min(picture.1 / height);
    let (width, height) = (width * scale / picture.0, height * scale / picture.1);
    graphene::Rect::new(
        (1.0 - width) / 2.0,
        (1.0 - height) * SHOWN_FROM_TOP,
        width,
        height,
    )
}

pub fn shade_left_at(distance: f32) -> f32 {
    let distance = distance.min(1.0);
    1.0 - distance.powi(3) * (distance * (6.0 * distance - 15.0) + 10.0)
}

type ShadeOnceLaidOut = Box<dyn Fn(&GameArtBackdrop) -> Option<Color>>;

pub struct Blurred {
    original: gdk::Texture,
    picture: gdk::Texture,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct GameArtBackdrop {
        pub game: Cell<Option<u64>>,
        pub picture: RefCell<Option<gdk::Texture>>,
        pub previous: RefCell<Option<gdk::Texture>>,
        pub blurred: RefCell<Option<Blurred>>,
        pub corner: RefCell<Option<ShadeOnceLaidOut>>,
        pub presence: Cell<f64>,
        pub fading: RefCell<Option<adw::TimedAnimation>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GameArtBackdrop {
        const NAME: &'static str = "QuadraGameArtBackdrop";
        type Type = super::GameArtBackdrop;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for GameArtBackdrop {}

    impl WidgetImpl for GameArtBackdrop {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let (width, height) = (self.obj().width() as f32, self.obj().height() as f32);
            let area = graphene::Rect::new(0.0, 0.0, width, height);
            snapshot.push_clip(&area);
            if let Some(previous) = self.previous.borrow().as_ref() {
                draw_filling(snapshot, previous, width, height);
            }
            if let Some(picture) = self.picture.borrow().as_ref() {
                snapshot.push_opacity(self.presence.get());
                draw_filling(snapshot, picture, width, height);
                snapshot.pop();
            }
            let corner = self.corner.borrow();
            if let Some(corner) = corner.as_ref().and_then(|shade| shade(&self.obj())) {
                let stops: Vec<gsk::ColorStop> = (0..=SHADE_STOPS)
                    .map(|stop| stop as f32 / SHADE_STOPS as f32)
                    .map(|at| {
                        let color = corner.with_alpha(corner.a * shade_left_at(at));
                        gsk::ColorStop::new(at, color.into())
                    })
                    .collect();
                snapshot.append_radial_gradient(
                    &area,
                    &graphene::Point::new(0.0, height),
                    width * CORNER_REACH.0,
                    height * CORNER_REACH.1,
                    0.0,
                    1.0,
                    &stops,
                );
            }
            snapshot.pop();
        }
    }

    fn draw_filling(snapshot: &gtk::Snapshot, picture: &gdk::Texture, width: f32, height: f32) {
        let part = part_shaped_like(
            (width, height),
            (picture.width() as f32, picture.height() as f32),
        );
        let (whole_width, whole_height) = (width / part.width(), height / part.height());
        snapshot.append_scaled_texture(
            picture,
            gsk::ScalingFilter::Trilinear,
            &graphene::Rect::new(
                -part.x() * whole_width,
                -part.y() * whole_height,
                whole_width,
                whole_height,
            ),
        );
    }
}

glib::wrapper! {
    pub struct GameArtBackdrop(ObjectSubclass<imp::GameArtBackdrop>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl GameArtBackdrop {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .property("can-target", false)
            .build()
    }

    pub fn show(&self, game: u64, picture: &gdk::Texture, is_blurred: bool) {
        let imp = self.imp();
        let picture = is_blurred
            .then(|| self.blurred(picture))
            .flatten()
            .unwrap_or_else(|| picture.clone());
        let is_another_game = imp.game.replace(Some(game)) != Some(game);
        let before = imp.picture.replace(Some(picture));
        if is_another_game {
            imp.presence.set(if before.is_some() { 0.0 } else { 1.0 });
            imp.previous.replace(before);
            self.fade_in();
        }
        self.queue_draw();
    }

    fn blurred(&self, original: &gdk::Texture) -> Option<gdk::Texture> {
        let mut latest = self.imp().blurred.borrow_mut();
        if let Some(latest) = latest.as_ref().filter(|it| it.original == *original) {
            return Some(latest.picture.clone());
        }
        let picture = blurred_with(&self.native()?.renderer()?, original)?;
        *latest = Some(Blurred {
            original: original.clone(),
            picture: picture.clone(),
        });
        Some(picture)
    }

    pub fn shade_corner(&self, shade: impl Fn(&Self) -> Option<Color> + 'static) {
        self.imp().corner.replace(Some(Box::new(shade)));
        self.queue_draw();
    }

    fn fade_in(&self) {
        let target = adw::CallbackAnimationTarget::new(glib::clone!(
            #[weak(rename_to = backdrop)]
            self,
            move |presence| {
                backdrop.imp().presence.set(presence);
                if presence >= 1.0 {
                    backdrop.imp().previous.take();
                }
                backdrop.queue_draw();
            }
        ));
        let fading = adw::TimedAnimation::new(
            self,
            self.imp().presence.get(),
            1.0,
            FADE_MILLISECONDS,
            target,
        );
        fading.play();
        self.imp().fading.replace(Some(fading));
    }
}

fn blurred_with(renderer: &gsk::Renderer, picture: &gdk::Texture) -> Option<gdk::Texture> {
    let (width, height) = BLURRED_SIZE;
    let shown = graphene::Rect::new(0.0, 0.0, width, height);
    let beyond_edges = shown.inset_r(-2.0 * BLUR_RADIUS, -2.0 * BLUR_RADIUS);
    let snapshot = gtk::Snapshot::new();
    snapshot.push_blur(f64::from(BLUR_RADIUS));
    snapshot.append_scaled_texture(picture, gsk::ScalingFilter::Trilinear, &beyond_edges);
    snapshot.pop();
    Some(renderer.render_texture(snapshot.to_node()?, Some(&shown)))
}
