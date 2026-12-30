use crate::backend::rosemary_variables::{
    self as variables, HIGHEST_FRAME_RATE, count_fixed_by_variables, has_movable_variables,
    move_variables_into_settings, overriding_value,
};
use crate::components::bound_rows::{
    Steps, choice_row, number_row, segments, show_segment, slider_row, switch_row, text_row,
};
use crate::components::buttons::text_button;
use crate::components::file_row::{Pick, file_row};
use crate::components::rosemary_option::{Need, RosemaryOption, rosemary_option};
use crate::i18n::{tr, tr_noop};
use crate::state::{
    AppState, Choice, EFFECT_STRENGTHS, LATE_WARP_AHEADS, MOUSE_SMOOTHINGS, MainThreadCore,
    RENDER_SCALES, Reflex, Upscaler,
};
use adw::prelude::*;
use gtk::glib;

const FIRST_CUSTOM_FRAME_RATE: u32 = 90;
const MOST_LOCK_SPINS: u32 = 100_000;
const NEEDS_A_LIMIT: Need = Need {
    decided_by: "tick-fps",
    variable: variables::TICK_FPS,
    is_met: |state| state.tick_fps() > 0,
    otherwise: tr_noop!("Needs a limit"),
};
const NEEDS_LATE_WARP: Need = Need {
    decided_by: "late-warp",
    variable: variables::LATE_WARP,
    is_met: AppState::late_warp,
    otherwise: "",
};
const NEEDS_REFLEX: Need = Need {
    decided_by: "reflex",
    variable: variables::REFLEX,
    is_met: |state| state.reflex() != Reflex::Off,
    otherwise: "",
};
const NEEDS_A_MAIN_THREAD_CORE: Need = Need {
    decided_by: "main-thread-core",
    variable: variables::MAIN_THREAD_CORE,
    is_met: |state| state.main_thread_core() != MainThreadCore::Shared,
    otherwise: "",
};

struct Effect {
    property: &'static str,
    variable: &'static str,
    icon: &'static str,
    title: &'static str,
    subtitle: &'static str,
}

const EFFECTS: [Effect; 6] = [
    Effect {
        property: "smooth-edges",
        variable: variables::SMOOTH_EDGES,
        icon: "quadra-bezier-curve-symbolic",
        title: tr_noop!("Smooth edges"),
        subtitle: tr_noop!("No jagged edges. Up to 7% less FPS"),
    },
    Effect {
        property: "corner-shadows",
        variable: variables::CORNER_SHADOWS,
        icon: "quadra-cube-symbolic",
        title: tr_noop!("Corner shadows"),
        subtitle: tr_noop!("Darker where surfaces meet"),
    },
    Effect {
        property: "lamp-shadows",
        variable: variables::LAMP_SHADOWS,
        icon: "quadra-lamp-symbolic",
        title: tr_noop!("Lamp shadows"),
        subtitle: tr_noop!("Shadows for lamps without them"),
    },
    Effect {
        property: "sun-shadows",
        variable: variables::SUN_SHADOWS,
        icon: "quadra-sun-symbolic",
        title: tr_noop!("Sun shadows"),
        subtitle: tr_noop!("Fine shadows from the sun"),
    },
    Effect {
        property: "shine",
        variable: variables::SHINE,
        icon: "quadra-sparkle-symbolic",
        title: tr_noop!("Shine"),
        subtitle: tr_noop!("Light glinting near lamps"),
    },
    Effect {
        property: "lamp-glow",
        variable: variables::LAMP_GLOW,
        icon: "quadra-lightbulb-symbolic",
        title: tr_noop!("Lamp glow"),
        subtitle: tr_noop!("Soft light in the air"),
    },
];

fn group(title: &str) -> adw::PreferencesGroup {
    adw::PreferencesGroup::builder().title(title).build()
}

fn percent(range: std::ops::RangeInclusive<u32>, step: u32) -> Steps {
    Steps {
        range,
        step,
        unit: "%",
    }
}

pub fn effects_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Graphics extras"));
    group.set_description(Some(tr!("Drawn over Roblox. Off costs nothing.")));
    for effect in EFFECTS {
        let title = crate::i18n::translate(effect.title);
        let row = slider_row(state, effect.property, title, percent(EFFECT_STRENGTHS, 10));
        row.add_prefix(
            &gtk::Image::builder()
                .icon_name(effect.icon)
                .pixel_size(20)
                .build(),
        );
        group.add(&rosemary_option(
            row,
            state,
            RosemaryOption {
                variable: effect.variable,
                subtitle: effect.subtitle,
                details: "",
                needs: None,
            },
        ));
    }
    group
}

pub fn picture_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Picture size"));
    group.add(&rosemary_option(
        slider_row(
            state,
            "render-scale",
            tr!("Render scale"),
            percent(RENDER_SCALES, 5),
        ),
        state,
        RosemaryOption {
            variable: variables::RENDER_SCALE,
            subtitle: tr_noop!("Lower means more FPS and a softer picture"),
            details: tr_noop!("Draws Roblox smaller and scales it up to the window, for more FPS"),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        choice_row::<Upscaler>(state, "upscaler", tr!("Upscaler")),
        state,
        RosemaryOption {
            variable: variables::UPSCALER,
            subtitle: tr_noop!("Sharpens the picture below 100%"),
            details: tr_noop!("How a render scale below 100 is scaled up"),
            needs: None,
        },
    ));
    group
}

pub fn nvidia_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("NVIDIA");
    group.add(&dlss_row(state));
    group.add(&rosemary_option(
        switch_row(state, "smooth-motion", tr!("NVIDIA Smooth Motion")),
        state,
        RosemaryOption {
            variable: variables::SMOOTH_MOTION,
            subtitle: tr_noop!("Smoother, with a little more delay"),
            details: tr_noop!(
                "The driver adds a generated frame between every two. Smoother, with more latency. RTX 40 and newer"
            ),
            needs: None,
        },
    ));
    group
}

fn dlss_row(state: &AppState) -> adw::ActionRow {
    let row = file_row(
        state,
        "dlss-directory",
        tr!("DLSS antialiasing"),
        &[Pick::Folder],
    );
    row.set_tooltip_text(Some(tr!("The folder that holds libnvidia-ngx-dlss")));
    state.follow_properties(
        &["environment-variables"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let fixed = overriding_value(&state.environment_variables(), variables::DLSS);
                row.set_sensitive(fixed.is_none());
            }
        ),
    );
    row
}

pub fn latency_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Mouse and latency"));
    group.add_css_class("filled");
    group.add(&fixed_row(state, &variables::SPEED_VARIABLES));
    group.add(&rosemary_option(
        switch_row(state, "late-warp", tr!("Late warp")),
        state,
        RosemaryOption {
            variable: variables::LATE_WARP,
            subtitle: tr_noop!(
                "Aiming feels quicker: every picture uses your latest mouse movement"
            ),
            details: tr_noop!(
                "The view follows your newest mouse movement, so aiming feels quicker"
            ),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        choice_row::<Reflex>(state, "reflex", "NVIDIA Reflex"),
        state,
        RosemaryOption {
            variable: variables::REFLEX,
            subtitle: tr_noop!("Less delay between mouse and screen"),
            details: tr_noop!(
                "Less delay between your mouse and the screen. Automatic turns it on with late warp, Boost uses more power"
            ),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        switch_row(
            state,
            "confine-pointer",
            tr!("Keep the pointer in the window"),
        ),
        state,
        RosemaryOption {
            variable: variables::CONFINE_POINTER,
            subtitle: tr_noop!("While Roblox has focus"),
            details: "",
            needs: None,
        },
    ));
    group
}

pub fn fine_latency_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Latency details"));
    group.add(&rosemary_option(
        slider_row(
            state,
            "late-warp-ahead",
            tr!("Late warp prediction"),
            percent(LATE_WARP_AHEADS, 25),
        ),
        state,
        RosemaryOption {
            variable: variables::LATE_WARP_AHEAD,
            subtitle: tr_noop!("More hides more delay, but overshoots when you stop"),
            details: tr_noop!(
                "How far ahead to aim. More hides more delay, but overshoots when you stop. 100 is one refresh"
            ),
            needs: Some(NEEDS_LATE_WARP),
        },
    ));
    group.add(&rosemary_option(
        frame_rate_row(state, "reflex-fps", tr!("Reflex frame rate cap")),
        state,
        RosemaryOption {
            variable: variables::REFLEX_FPS,
            subtitle: tr_noop!("Only while Reflex is on. 0 is no cap"),
            details: "",
            needs: Some(NEEDS_REFLEX),
        },
    ));
    group
}

fn frame_rate_row(state: &AppState, property: &str, title: &str) -> adw::SpinRow {
    number_row(state, property, title, 0..=HIGHEST_FRAME_RATE, 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrameRate {
    NoLimit,
    Sixty,
    OneTwenty,
    Custom,
}

impl Choice for FrameRate {
    const ALL: &'static [Self] = &[Self::NoLimit, Self::Sixty, Self::OneTwenty, Self::Custom];

    fn label(self) -> &'static str {
        match self {
            Self::NoLimit => tr!("No limit"),
            Self::Sixty => "60",
            Self::OneTwenty => "120",
            Self::Custom => tr!("Custom"),
        }
    }
}

impl FrameRate {
    fn of(fps: u32) -> Self {
        match fps {
            0 => Self::NoLimit,
            60 => Self::Sixty,
            120 => Self::OneTwenty,
            _ => Self::Custom,
        }
    }

    fn choose(self, state: &AppState) {
        if self == Self::of(state.tick_fps()) {
            return;
        }
        state.set_tick_fps(match self {
            Self::NoLimit => 0,
            Self::Sixty => 60,
            Self::OneTwenty => 120,
            Self::Custom => FIRST_CUSTOM_FRAME_RATE,
        });
    }
}

pub fn frame_rate_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Game frame rate"));
    group.set_description(Some(tr!(
        "Roblox draws fewer frames and Quadra fills in the rest. Roblox's own limit is on the Roblox tab."
    )));
    group.add(&rosemary_option(
        limit_row(state),
        state,
        RosemaryOption {
            variable: variables::TICK_FPS,
            subtitle: "",
            details: tr_noop!(
                "How many frames Roblox itself makes. The rest, up to your refresh rate, follow your mouse. Not with DLSS"
            ),
            needs: None,
        },
    ));
    group.add(&custom_limit_row(state));
    group.add(&rosemary_option(
        slider_row(
            state,
            "mouse-smooth",
            tr!("Mouse smoothing"),
            Steps {
                range: MOUSE_SMOOTHINGS,
                step: 1,
                unit: " ms",
            },
        ),
        state,
        RosemaryOption {
            variable: variables::MOUSE_SMOOTH,
            subtitle: tr_noop!("Evens out aiming between frames"),
            details: tr_noop!(
                "Only with a game frame rate. Steadier turns, for a delay of half of this"
            ),
            needs: Some(NEEDS_A_LIMIT),
        },
    ));
    group.add(&rosemary_option(
        switch_row(state, "tick-on-input", tr!("Answer clicks early")),
        state,
        RosemaryOption {
            variable: variables::TICK_ON_INPUT,
            subtitle: tr_noop!("Clicks don't wait for the next frame"),
            details: tr_noop!(
                "Only with a game frame rate. Clicks and keys don't wait for the next frame"
            ),
            needs: Some(NEEDS_A_LIMIT),
        },
    ));
    group.add(&rosemary_option(
        switch_row(state, "tick-on-server", tr!("Follow the server")),
        state,
        RosemaryOption {
            variable: variables::TICK_ON_SERVER,
            subtitle: tr_noop!("Frames start right after news from the server"),
            details: tr_noop!(
                "Only with a game frame rate. Frames start just after news from the server, for a lower ping"
            ),
            needs: Some(NEEDS_A_LIMIT),
        },
    ));
    group
}

fn limit_row(state: &AppState) -> adw::ActionRow {
    let segments = segments(
        FrameRate::ALL,
        glib::clone!(
            #[strong]
            state,
            move |rate: FrameRate| rate.choose(&state)
        ),
    );
    state.follow_properties(
        &["tick-fps"],
        glib::clone!(
            #[weak]
            segments,
            move |state| show_segment(&segments, FrameRate::of(state.tick_fps()))
        ),
    );
    let row = adw::ActionRow::builder().title(tr!("Limit")).build();
    row.add_suffix(&segments);
    row
}

fn custom_limit_row(state: &AppState) -> adw::SpinRow {
    let row = frame_rate_row(state, "tick-fps", tr!("Frames a second"));
    state.follow_properties(
        &["tick-fps", "environment-variables"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let fixed = overriding_value(&state.environment_variables(), variables::TICK_FPS);
                let is_custom = FrameRate::of(state.tick_fps()) == FrameRate::Custom;
                row.set_visible(is_custom && fixed.is_none());
            }
        ),
    );
    row
}

pub fn processor_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Processor"));
    group.set_description(Some(tr!("Can raise or lower your FPS. Try one at a time.")));
    group.add(&rosemary_option(
        choice_row::<MainThreadCore>(state, "main-thread-core", tr!("Core for the main thread")),
        state,
        RosemaryOption {
            variable: variables::MAIN_THREAD_CORE,
            subtitle: tr_noop!("Gives the game one of the fastest cores for itself"),
            details: tr_noop!(
                "Keeps other threads off one of the fastest cores. Keep the faster tries both ways"
            ),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        text_row(
            state,
            "spare-cpus",
            tr!("Spare CPUs"),
            variables::is_cpu_list,
        ),
        state,
        RosemaryOption {
            variable: variables::SPARE_CPUS,
            subtitle: tr_noop!("Which CPUs do the background work"),
            details: tr_noop!(
                "Only with a main thread core: CPUs for background threads, like 8-15,24-31"
            ),
            needs: Some(NEEDS_A_MAIN_THREAD_CORE),
        },
    ));
    group.add(&rosemary_option(
        number_row(
            state,
            "lock-spins",
            tr!("Lock spins"),
            0..=MOST_LOCK_SPINS,
            1,
        ),
        state,
        RosemaryOption {
            variable: variables::LOCK_SPINS,
            subtitle: tr_noop!("More can raise FPS, but uses more power"),
            details: tr_noop!(
                "Rosemary's default is 128. Around 10000 can raise FPS but uses more CPU"
            ),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        switch_row(state, "huge-pages", tr!("Huge pages")),
        state,
        RosemaryOption {
            variable: variables::HUGE_PAGES,
            subtitle: tr_noop!("Can raise FPS. Uses more memory"),
            details: tr_noop!(
                "Can speed up the main thread. Uses more memory and can stutter when memory is fragmented"
            ),
            needs: None,
        },
    ));
    group
}

pub fn rare_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("While Roblox runs"));
    group.add(&rosemary_option(
        frame_rate_row(state, "background-fps", tr!("Background frame rate")),
        state,
        RosemaryOption {
            variable: variables::BACKGROUND_FPS,
            subtitle: tr_noop!("Limits Roblox while another window has focus. 0 is no limit"),
            details: "",
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        switch_row(state, "dead-flags", tr!("Skip unused CPU flags")),
        state,
        RosemaryOption {
            variable: variables::DEAD_FLAGS,
            subtitle: tr_noop!("Experimental. Slightly faster, but can make Roblox misbehave"),
            details: "",
            needs: None,
        },
    ));
    group
}

pub fn fixed_row(state: &AppState, names: &'static [&'static str]) -> adw::ActionRow {
    let row = adw::ActionRow::new();
    row.add_prefix(
        &gtk::Image::builder()
            .icon_name("quadra-warning-symbolic")
            .pixel_size(18)
            .css_classes(["warning"])
            .build(),
    );
    let move_here = text_button(tr!("Move here"));
    move_here.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| move_variables_into_settings(&state)
    ));
    row.add_suffix(&move_here);
    state.follow_properties(
        &["environment-variables"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let fixed_by = state.environment_variables();
                let count = count_fixed_by_variables(&fixed_by, names);
                let can_move = has_movable_variables(&fixed_by);
                row.set_visible(count > 0);
                move_here.set_visible(can_move);
                row.set_title(&match count {
                    1 => tr!("1 of these is set in Environment variables").to_owned(),
                    _ => tr!(
                        "{count} of these are set in Environment variables",
                        count = count
                    ),
                });
                row.set_subtitle(if can_move {
                    tr!("Move them here to use the sliders and loadouts")
                } else {
                    tr!("Change them in Settings, Advanced")
                });
            }
        ),
    );
    row
}
