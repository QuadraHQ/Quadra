use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use std::cell::OnceCell;

const ROBLOX: &str = include_str!("../../data/logos/roblox.svg");
const ROBLOX_STUDIO: &str = include_str!("../../data/logos/roblox-studio.svg");
const DRAWN_SIZE: f32 = 24.0;

pub fn roblox_logo() -> gtk::Image {
    gtk::Image::from_paintable(Some(&Logo::new(ROBLOX)))
}

pub fn roblox_studio_logo() -> gtk::Image {
    gtk::Image::from_paintable(Some(&Logo::new(ROBLOX_STUDIO)))
}

fn outline_in(svg: &str) -> Option<gsk::Path> {
    let (_, outline_onwards) = svg.split_once(" d=\"")?;
    let (outline, _) = outline_onwards.split_once('"')?;
    gsk::Path::parse(outline).ok()
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Logo {
        pub outline: OnceCell<gsk::Path>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Logo {
        const NAME: &'static str = "QuadraLogo";
        type Type = super::Logo;
        type Interfaces = (gdk::Paintable, gtk::SymbolicPaintable);
    }

    impl ObjectImpl for Logo {}

    impl PaintableImpl for Logo {
        fn intrinsic_aspect_ratio(&self) -> f64 {
            1.0
        }

        fn snapshot(&self, snapshot: &gdk::Snapshot, width: f64, height: f64) {
            self.snapshot_symbolic(snapshot, width, height, &[gdk::RGBA::BLACK]);
        }
    }

    impl SymbolicPaintableImpl for Logo {
        fn snapshot_symbolic(
            &self,
            snapshot: &gdk::Snapshot,
            width: f64,
            height: f64,
            colors: &[gdk::RGBA],
        ) {
            let (Some(outline), Some(color), Some(snapshot)) = (
                self.outline.get(),
                colors.first(),
                snapshot.downcast_ref::<gtk::Snapshot>(),
            ) else {
                return;
            };
            snapshot.save();
            snapshot.scale(width as f32 / DRAWN_SIZE, height as f32 / DRAWN_SIZE);
            snapshot.push_fill(outline, gsk::FillRule::EvenOdd);
            snapshot.append_color(
                color,
                &graphene::Rect::new(0.0, 0.0, DRAWN_SIZE, DRAWN_SIZE),
            );
            snapshot.pop();
            snapshot.restore();
        }
    }
}

glib::wrapper! {
    pub struct Logo(ObjectSubclass<imp::Logo>)
        @implements gdk::Paintable, gtk::SymbolicPaintable;
}

impl Logo {
    fn new(svg: &str) -> Self {
        let logo: Self = glib::Object::new();
        if let Some(outline) = outline_in(svg) {
            let _ = logo.imp().outline.set(outline);
        }
        logo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logos_have_an_outline_that_fills_their_square() {
        for svg in [ROBLOX, ROBLOX_STUDIO] {
            let bounds = outline_in(svg).unwrap().bounds().unwrap();
            assert!(bounds.width() > 23.0 && bounds.width() <= DRAWN_SIZE);
            assert!(bounds.height() > 23.0 && bounds.height() <= DRAWN_SIZE);
        }
    }
}
