use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use std::cell::{Cell, RefCell};

type WhenResized = Box<dyn Fn(i32, i32)>;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Measured {
        pub size: Cell<(i32, i32)>,
        pub when_resized: RefCell<Option<WhenResized>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Measured {
        const NAME: &'static str = "QuadraMeasured";
        type Type = super::Measured;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Measured {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Measured {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = self.obj().first_child() else {
                return (0, 0, -1, -1);
            };
            let (smallest, natural, _, _) = child.measure(orientation, for_size);
            match orientation {
                gtk::Orientation::Vertical => (0, natural, -1, -1),
                _ => (smallest, natural, -1, -1),
            }
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            if let Some(child) = self.obj().first_child() {
                let (smallest, _, _, _) = child.measure(gtk::Orientation::Vertical, width);
                child.allocate(width, height.max(smallest), -1, None);
            }
            if self.size.replace((width, height)) == (width, height) {
                return;
            }
            let measured = self.obj().downgrade();
            glib::idle_add_local_once(move || {
                if let Some(measured) = measured.upgrade() {
                    measured.report_size();
                }
            });
        }
    }
}

glib::wrapper! {
    pub struct Measured(ObjectSubclass<imp::Measured>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Measured {
    pub fn new(child: &impl IsA<gtk::Widget>, when_resized: impl Fn(i32, i32) + 'static) -> Self {
        let measured: Self = glib::Object::builder()
            .property("overflow", gtk::Overflow::Hidden)
            .build();
        child.set_parent(&measured);
        measured
            .imp()
            .when_resized
            .replace(Some(Box::new(when_resized)));
        measured
    }

    fn report_size(&self) {
        let (width, height) = self.imp().size.get();
        if let Some(when_resized) = self.imp().when_resized.borrow().as_ref() {
            when_resized(width, height);
        }
    }
}
