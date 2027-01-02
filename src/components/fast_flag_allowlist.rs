use crate::i18n::tr_noop;
#[derive(Clone, Copy)]
pub enum FlagKind {
    Toggle,
    Number,
}

pub struct AllowlistedFlag {
    pub name: &'static str,
    pub title: &'static str,
    pub kind: FlagKind,
}

pub struct FlagCategory {
    pub title: &'static str,
    pub flags: &'static [AllowlistedFlag],
}

const fn toggle(name: &'static str, title: &'static str) -> AllowlistedFlag {
    AllowlistedFlag {
        name,
        title,
        kind: FlagKind::Toggle,
    }
}

const fn number(name: &'static str, title: &'static str) -> AllowlistedFlag {
    AllowlistedFlag {
        name,
        title,
        kind: FlagKind::Number,
    }
}

pub const ALLOWLIST_SOURCE: &str =
    "https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569";

pub const ALLOWLIST: &[FlagCategory] = &[
    FlagCategory {
        title: tr_noop!("Geometry"),
        flags: &[
            number(
                "DFIntCSGLevelOfDetailSwitchingDistance",
                tr_noop!("Level of detail switching distance"),
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL12",
                tr_noop!("Level 1 to 2 switching distance"),
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL23",
                tr_noop!("Level 2 to 3 switching distance"),
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL34",
                tr_noop!("Level 3 to 4 switching distance"),
            ),
        ],
    },
    FlagCategory {
        title: tr_noop!("Rendering"),
        flags: &[
            toggle(
                "FFlagHandleAltEnterFullscreenManually",
                tr_noop!("Handle Alt+Enter fullscreen manually"),
            ),
            toggle(
                "DFFlagTextureQualityOverrideEnabled",
                tr_noop!("Override texture quality"),
            ),
            number("DFIntTextureQualityOverride", tr_noop!("Texture quality")),
            number(
                "FIntDebugForceMSAASamples",
                tr_noop!("Antialiasing samples"),
            ),
            toggle("DFFlagDisableDPIScale", tr_noop!("Disable DPI scaling")),
            toggle("FFlagDebugSkyGray", tr_noop!("Gray sky")),
            toggle("DFFlagDebugPauseVoxelizer", tr_noop!("Pause the voxelizer")),
            number(
                "DFIntDebugFRMQualityLevelOverride",
                tr_noop!("Graphics quality level"),
            ),
            number(
                "FIntFRMMaxGrassDistance",
                tr_noop!("Maximum grass distance"),
            ),
            number(
                "FIntFRMMinGrassDistance",
                tr_noop!("Minimum grass distance"),
            ),
        ],
    },
    FlagCategory {
        title: tr_noop!("User interface"),
        flags: &[number(
            "FIntGrassMovementReducedMotionFactor",
            tr_noop!("Grass movement with reduced motion"),
        )],
    },
];

pub fn is_listed(name: &str) -> bool {
    ALLOWLIST
        .iter()
        .flat_map(|category| category.flags)
        .any(|flag| flag.name == name)
}
