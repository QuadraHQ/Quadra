use crate::components::place_bar::Place;

#[derive(Clone)]
pub struct Places {
    pub all: Vec<Place>,
    pub pages: adw::ViewStack,
    pub tabbed: Vec<(Place, adw::ViewStack)>,
}
