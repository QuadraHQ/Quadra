use super::rows::Choices;
use crate::i18n::tr_noop;

pub const FRAME_RATES: Choices = &[
    (-1, tr_noop!("Default")),
    (30, "30"),
    (60, "60"),
    (75, "75"),
    (90, "90"),
    (120, "120"),
    (144, "144"),
    (165, "165"),
    (240, "240"),
    (360, "360"),
];

pub const SAVED_QUALITY_LEVELS: Choices = &[
    (0, tr_noop!("Automatic")),
    (1, "1"),
    (2, "2"),
    (3, "3"),
    (4, "4"),
    (5, "5"),
    (6, "6"),
    (7, "7"),
    (8, "8"),
    (9, "9"),
    (10, "10"),
];

pub const OPTIMIZATION_MODES: Choices = &[
    (0, tr_noop!("Performance")),
    (1, tr_noop!("Balanced")),
    (2, tr_noop!("Quality")),
];

pub const CAMERA_MOVEMENT_MODES: Choices = &[
    (0, tr_noop!("Default")),
    (1, tr_noop!("Classic")),
    (2, tr_noop!("Follow")),
    (3, tr_noop!("Orbital")),
    (4, tr_noop!("Camera toggle")),
];

pub const CUSTOM_CAMERA_MODES: Choices = &[
    (0, tr_noop!("Default")),
    (1, tr_noop!("Classic")),
    (2, tr_noop!("Follow")),
];

pub const MOVEMENT_MODES: Choices = &[
    (0, tr_noop!("Default")),
    (1, tr_noop!("Keyboard and mouse")),
    (2, tr_noop!("Click to move")),
];

pub const CONTROL_MODES: Choices = &[(0, tr_noop!("Classic")), (1, tr_noop!("Mouse lock switch"))];

pub const PEOPLE_PAGE_LAYOUTS: Choices = &[(0, tr_noop!("Card")), (1, tr_noop!("List"))];

pub const TEXT_SIZES: Choices = &[
    (1, tr_noop!("Medium")),
    (2, tr_noop!("Large")),
    (3, tr_noop!("Larger")),
    (4, tr_noop!("Largest")),
];

pub const VR_COMFORT_PRESETS: Choices = &[
    (0, tr_noop!("Comfort")),
    (1, tr_noop!("Normal")),
    (2, tr_noop!("Expert")),
    (3, tr_noop!("Custom")),
];
