use super::cover::{Cover, NAME_HEIGHT, name_height};
use crate::state::{AppState, Game};
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use std::cell::{Cell, RefCell};

const GAP: i32 = 14;
const NARROWEST: i32 = 178;
const NARROWEST_IN_SMALL_WINDOWS: i32 = 150;
const SMALL_WINDOW: i32 = 640;

pub fn covers_across(width: i32) -> usize {
    let narrowest = if width < SMALL_WINDOW {
        NARROWEST_IN_SMALL_WINDOWS
    } else {
        NARROWEST
    };
    (((width + GAP) / (narrowest + GAP)) as usize).max(1)
}

fn cover_width(width: i32, across: usize) -> i32 {
    let across = across as i32;
    (width - GAP * (across - 1)) / across
}

fn picture_height(width: i32) -> i32 {
    (f64::from(width) * 9.0 / 16.0).round() as i32
}

struct Shown {
    game: u64,
    cover: Cover,
}

mod imp {
    use super::*;

    pub struct CoverGrid {
        pub(super) covers: RefCell<Vec<Shown>>,
        pub details: RefCell<Option<gtk::Widget>>,
        pub details_after: Cell<usize>,
        pub name_height: Cell<i32>,
    }

    impl Default for CoverGrid {
        fn default() -> Self {
            Self {
                covers: RefCell::default(),
                details: RefCell::default(),
                details_after: Cell::default(),
                name_height: Cell::new(NAME_HEIGHT),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for CoverGrid {
        const NAME: &'static str = "QuadraCoverGrid";
        type Type = super::CoverGrid;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for CoverGrid {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for CoverGrid {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            if orientation == gtk::Orientation::Horizontal {
                let narrowest = NARROWEST_IN_SMALL_WINDOWS;
                return (narrowest, narrowest, -1, -1);
            }
            let width = for_size.max(NARROWEST_IN_SMALL_WINDOWS);
            let height = self.place(width, |_, _, _, _, _| {});
            (height, height, -1, -1)
        }

        fn size_allocate(&self, width: i32, _height: i32, _baseline: i32) {
            self.place(width, |widget, x, y, width, height| {
                widget.size_allocate(&gtk::Allocation::new(x, y, width, height), -1);
            });
        }
    }

    impl CoverGrid {
        fn place(&self, width: i32, put: impl Fn(&gtk::Widget, i32, i32, i32, i32)) -> i32 {
            let covers = self.covers.borrow();
            let details = self.details.borrow();
            let across = covers_across(width);
            let each = cover_width(width, across);
            let height = picture_height(each) + self.name_height.get();
            let mut y = 0;
            for (row, covers) in covers.chunks(across).enumerate() {
                for (column, shown) in covers.iter().enumerate() {
                    let widget = shown.cover.widget.upcast_ref();
                    let x = column as i32 * (each + GAP);
                    put_after_measuring(widget, x, y, each, height, &put);
                }
                y += height + GAP;
                if let Some(details) = details.as_ref()
                    && row == self.details_after.get() / across
                {
                    let (_, height, _, _) = details.measure(gtk::Orientation::Vertical, width);
                    put(details, 0, y, width, height);
                    y += height + GAP;
                }
            }
            (y - GAP).max(0)
        }
    }

    fn put_after_measuring(
        widget: &gtk::Widget,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        put: &impl Fn(&gtk::Widget, i32, i32, i32, i32),
    ) {
        widget.measure(gtk::Orientation::Horizontal, -1);
        widget.measure(gtk::Orientation::Vertical, width);
        put(widget, x, y, width, height);
    }
}

glib::wrapper! {
    pub struct CoverGrid(ObjectSubclass<imp::CoverGrid>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl CoverGrid {
    pub fn new() -> Self {
        glib::Object::new()
    }

    pub fn show(
        &self,
        state: &AppState,
        games: &[Game],
        chosen: Option<u64>,
        choose: impl Fn(&gtk::Overlay, u64) + Clone + 'static,
    ) {
        let mut previous = self.imp().covers.take();
        let mut covers = Vec::with_capacity(games.len());
        let mut before: Option<gtk::Widget> = None;
        for game in games {
            let id = game.id();
            let cover = match previous.iter().position(|shown| shown.game == id) {
                Some(position) => previous.swap_remove(position).cover,
                None => Cover::new(state, choose.clone()),
            };
            cover.show(state, game, chosen == Some(id));
            cover.widget.insert_after(self, before.as_ref());
            before = Some(cover.widget.clone().upcast());
            covers.push(Shown { game: id, cover });
        }
        for gone in previous {
            gone.cover.widget.unparent();
        }
        let position = games.iter().position(|game| Some(game.id()) == chosen);
        self.imp().details_after.set(position.unwrap_or_default());
        self.imp().name_height.set(name_height(state));
        self.imp().covers.replace(covers);
        self.queue_resize();
    }

    pub fn show_details(&self, details: Option<&gtk::Widget>) {
        if self.imp().details.borrow().as_ref() == details {
            return;
        }
        if let Some(previous) = self.imp().details.replace(details.cloned()) {
            previous.unparent();
        }
        if let Some(details) = details {
            details.set_parent(self);
        }
        self.queue_resize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_fill_the_row_without_getting_too_narrow() {
        assert_eq!(covers_across(1060), 5);
        assert_eq!(covers_across(660), 3);
        assert_eq!(covers_across(328), 2);
        assert_eq!(covers_across(100), 1);
        for width in [660, 1060, 1800] {
            assert!(cover_width(width, covers_across(width)) >= NARROWEST);
        }
    }
}
