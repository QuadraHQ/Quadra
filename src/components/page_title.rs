use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, pango};

const CAPITAL: &str = "H";

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct PageTitle {
        pub label: gtk::Label,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PageTitle {
        const NAME: &'static str = "QuadraPageTitle";
        type Type = super::PageTitle;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for PageTitle {
        fn constructed(&self) {
            self.parent_constructed();
            self.label.add_css_class("page-title");
            self.label.set_parent(&*self.obj());
        }

        fn dispose(&self) {
            self.label.unparent();
        }
    }

    impl WidgetImpl for PageTitle {
        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let (smallest, natural, _, _) = self.label.measure(orientation, for_size);
            (smallest, natural, -1, -1)
        }

        fn size_allocate(&self, _width: i32, height: i32, _baseline: i32) {
            let (_, natural_width, _, _) = self.label.measure(gtk::Orientation::Horizontal, -1);
            let (_, natural_height, _, _) = self.label.measure(gtk::Orientation::Vertical, -1);
            let top = f64::from(height) / 2.0 - middle_of_capitals(&self.label);
            self.label.size_allocate(
                &gtk::Allocation::new(0, top.round() as i32, natural_width, natural_height),
                -1,
            );
        }
    }
}

glib::wrapper! {
    pub struct PageTitle(ObjectSubclass<imp::PageTitle>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PageTitle {
    pub fn new(title: &str) -> Self {
        let page_title: Self = glib::Object::builder()
            .property("halign", gtk::Align::Start)
            .build();
        page_title.set_title(title);
        page_title
    }

    pub fn set_title(&self, title: &str) {
        self.imp().label.set_label(title);
    }
}

fn middle_of_capitals(label: &gtk::Label) -> f64 {
    let (ink, _) = label.create_pango_layout(Some(CAPITAL)).extents();
    (f64::from(ink.y()) + f64::from(ink.height()) / 2.0) / f64::from(pango::SCALE)
}
