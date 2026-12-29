use crate::components::palette::ThreeColors;
use iced::widget::image::Handle;
use image::RgbaImage;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Art {
    pub cover: Handle,
    pub dark_colors: ThreeColors,
    pub light_colors: ThreeColors,
    pub sample: Arc<RgbaImage>,
}

#[derive(Debug, Clone, Default)]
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
        let kept = self
            .0
            .iter()
            .filter(|(universe_id, _)| is_kept(**universe_id));
        Self(Rc::new(
            kept.map(|(universe_id, art)| (*universe_id, art.clone()))
                .collect(),
        ))
    }
}

#[derive(Debug, Clone, Default)]
pub struct ShownArt(Option<(u64, Handle)>);

impl ShownArt {
    pub fn new(universe_id: u64, picture: Handle) -> Self {
        Self(Some((universe_id, picture)))
    }

    pub fn of(&self, universe_id: u64) -> Option<Handle> {
        self.0
            .as_ref()
            .filter(|(shown, _)| *shown == universe_id)
            .map(|(_, picture)| picture.clone())
    }
}
