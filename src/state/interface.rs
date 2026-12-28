use super::Choice;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
            Self::Graphical => "Graphical",
            Self::Terminal => "Terminal",
        }
    }
}
