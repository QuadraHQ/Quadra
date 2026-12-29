use super::Choice;
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraInterface")]
#[serde(rename_all = "snake_case")]
pub enum Interface {
    #[default]
    Graphical,
    Terminal,
}

impl Choice for Interface {
    const ALL: &'static [Self] = &[Self::Graphical, Self::Terminal];

    fn label(self) -> &'static str {
        match self {
            Self::Graphical => tr!("Graphical"),
            Self::Terminal => tr!("Terminal"),
        }
    }
}
