use super::Choice;
use serde::{Deserialize, Serialize};

macro_rules! choices {
    ($name:ident { $first:ident => $first_label:literal, $($other:ident => $label:literal,)* }) => {
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name {
            #[default]
            $first,
            $($other,)*
        }

        impl Choice for $name {
            const ALL: &'static [Self] = &[Self::$first, $(Self::$other,)*];

            fn label(self) -> &'static str {
                match self {
                    Self::$first => $first_label,
                    $(Self::$other => $label,)*
                }
            }
        }
    };
}

choices!(Corners {
    Theme => "Theme's own",
    Square => "Square",
    Soft => "Soft",
    Round => "Round",
});

choices!(Spacing {
    Roomy => "Roomy",
    Compact => "Compact",
});

choices!(Depth {
    Soft => "Soft",
    Flat => "Flat",
});

choices!(BarPlace {
    Left => "Left",
    Bottom => "Bottom",
});

choices!(PlayBackdrop {
    GameArt => "Game art",
    Scene => "Animation",
    Plain => "Plain",
});

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum EditedNumber {
    #[default]
    None,
    Dragged(String, u32),
    Typed(String, String),
}
