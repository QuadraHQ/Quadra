use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use std::cell::Cell;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Square {
        pub narrowest: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Square {
        const NAME: &'static str = "QuadraSquare";
        type Type = super::Square;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Square {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Square {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, _orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let side = for_size.max(self.narrowest.get());
            (side, side, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            if let Some(child) = self.obj().first_child()
                && child.should_layout()
            {
                child.measure(gtk::Orientation::Horizontal, -1);
                child.allocate(width, height, -1, None);
            }
        }
    }
}

glib::wrapper! {
    pub struct Square(ObjectSubclass<imp::Square>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Square {
    pub fn new(narrowest: i32, child: &impl IsA<gtk::Widget>) -> Self {
        let square: Self = glib::Object::builder()
            .property("overflow", gtk::Overflow::Hidden)
            .build();
        square.imp().narrowest.set(narrowest);
        child.set_parent(&square);
        square
    }
}
