use super::look::{Look, PROPERTIES_THAT_DECIDE_LOOK};
use super::palette::background_is_replaced;
use crate::backend::themes::{self, Pattern};
use crate::state::AppState;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};
use std::cell::Cell;

const CELL_SIZE: usize = 32;
const LINE_WIDTH: f32 = 1.0;

mod imp {
    use super::*;

    pub struct GridBackdrop {
        pub line: Cell<gdk::RGBA>,
    }

    impl Default for GridBackdrop {
        fn default() -> Self {
            Self {
                line: Cell::new(gdk::RGBA::TRANSPARENT),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GridBackdrop {
        const NAME: &'static str = "QuadraGridBackdrop";
        type Type = super::GridBackdrop;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for GridBackdrop {}

    impl WidgetImpl for GridBackdrop {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let (width, height) = (widget.width(), widget.height());
            let (full_width, full_height) = (width as f32, height as f32);

            let line = self.line.get();
            for x in (0..width).step_by(CELL_SIZE) {
                snapshot.append_color(
                    &line,
                    &graphene::Rect::new(x as f32, 0.0, LINE_WIDTH, full_height),
                );
            }
            for y in (0..height).step_by(CELL_SIZE) {
                snapshot.append_color(
                    &line,
                    &graphene::Rect::new(0.0, y as f32, full_width, LINE_WIDTH),
                );
            }
        }
    }
}

glib::wrapper! {
    pub struct GridBackdrop(ObjectSubclass<imp::GridBackdrop>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

pub fn grid_backdrop(state: &AppState) -> GridBackdrop {
    let backdrop: GridBackdrop = glib::Object::builder()
        .property("hexpand", true)
        .property("vexpand", true)
        .property("can-target", false)
        .build();

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LOOK,
        glib::clone!(
            #[weak]
            backdrop,
            move |state| {
                let theme = themes::shown(state);
                let line = if background_is_replaced(state) {
                    Look::of(state).text.with_alpha(theme.pattern_color.a)
                } else {
                    theme.pattern_color
                };
                backdrop.imp().line.set(line.into());
                backdrop.set_visible(theme.pattern == Some(Pattern::Grid));
                backdrop.queue_draw();
            }
        ),
    );

    backdrop
}
