use super::rows::Choices;

pub const FRAME_RATES: Choices = &[
    (-1, "Default"),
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
    (0, "Automatic"),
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

pub const OPTIMIZATION_MODES: Choices = &[(0, "Performance"), (1, "Balanced"), (2, "Quality")];

pub const CAMERA_MOVEMENT_MODES: Choices = &[
    (0, "Default"),
    (1, "Classic"),
    (2, "Follow"),
    (3, "Orbital"),
    (4, "Camera toggle"),
];

pub const CUSTOM_CAMERA_MODES: Choices = &[(0, "Default"), (1, "Classic"), (2, "Follow")];

pub const MOVEMENT_MODES: Choices = &[
    (0, "Default"),
    (1, "Keyboard and mouse"),
    (2, "Click to move"),
];

pub const CONTROL_MODES: Choices = &[(0, "Classic"), (1, "Mouse lock switch")];

pub const PEOPLE_PAGE_LAYOUTS: Choices = &[(0, "Card"), (1, "List")];

pub const TEXT_SIZES: Choices = &[(1, "Medium"), (2, "Large"), (3, "Larger"), (4, "Largest")];

pub const VR_COMFORT_PRESETS: Choices =
    &[(0, "Comfort"), (1, "Normal"), (2, "Expert"), (3, "Custom")];
