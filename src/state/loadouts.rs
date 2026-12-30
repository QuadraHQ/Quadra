use gtk::glib;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use toml::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Loadout {
    pub name: String,
    #[serde(default)]
    pub values: BTreeMap<String, Value>,
}

#[derive(Debug, Default, Clone, PartialEq, glib::Boxed, Serialize, Deserialize)]
#[boxed_type(name = "QuadraLoadouts")]
#[serde(transparent)]
pub struct Loadouts(pub Vec<Loadout>);

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed, Serialize, Deserialize)]
#[boxed_type(name = "QuadraGameLoadouts")]
#[serde(transparent)]
pub struct GameLoadouts(BTreeMap<String, String>);

impl GameLoadouts {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn of(&self, universe_id: u64) -> Option<&str> {
        self.0.get(&universe_id.to_string()).map(String::as_str)
    }

    pub fn with(mut self, universe_id: u64, loadout: Option<&str>) -> Self {
        let game = universe_id.to_string();
        match loadout {
            Some(loadout) => self.0.insert(game, loadout.to_owned()),
            None => self.0.remove(&game),
        };
        self
    }

    pub fn renamed(mut self, old: &str, new: &str) -> Self {
        for loadout in self.0.values_mut().filter(|loadout| *loadout == old) {
            new.clone_into(loadout);
        }
        self
    }

    pub fn without(mut self, removed: &str) -> Self {
        self.0.retain(|_, loadout| loadout != removed);
        self
    }
}
