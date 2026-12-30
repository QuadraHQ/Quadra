use crate::components::place_bar::Place;

#[derive(Clone)]
pub struct Places {
    pub all: Vec<Place>,
    pub pages: adw::ViewStack,
    pub play: &'static str,
    pub tabbed: Vec<(Place, adw::ViewStack)>,
}

impl Places {
    pub fn is_on_play(&self) -> bool {
        self.pages.visible_child_name().as_deref() == Some(self.play)
    }
}
