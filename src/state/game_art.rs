use crate::components::palette::ThreeColors;
use gtk::{gdk, glib};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Pixels {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<[u8; 3]>,
}

#[derive(Debug, Clone)]
pub struct Art {
    pub cover: gdk::Texture,
    pub dark_colors: ThreeColors,
    pub light_colors: ThreeColors,
    pub sample: Arc<Pixels>,
}

#[derive(Debug, Clone, Default, glib::Boxed)]
#[boxed_type(name = "QuadraGameArt")]
pub struct GameArt(Rc<HashMap<u64, Art>>);

impl GameArt {
    pub fn of(&self, universe_id: u64) -> Option<&Art> {
        self.0.get(&universe_id)
    }

    pub fn has(&self, universe_id: u64) -> bool {
        self.0.contains_key(&universe_id)
    }

    pub fn universe_ids(&self) -> impl Iterator<Item = u64> {
        self.0.keys().copied()
    }

    pub fn with(&self, art: impl IntoIterator<Item = (u64, Art)>) -> Self {
        let mut all = (*self.0).clone();
        all.extend(art);
        Self(Rc::new(all))
    }

    pub fn only(&self, is_kept: impl Fn(u64) -> bool) -> Self {
        let mut all = (*self.0).clone();
        all.retain(|&universe_id, _| is_kept(universe_id));
        Self(Rc::new(all))
    }
}

#[derive(Debug, Clone, glib::Boxed)]
#[boxed_type(name = "QuadraShownArt", nullable)]
pub struct ShownArt {
    pub universe_id: u64,
    pub picture: gdk::Texture,
}
