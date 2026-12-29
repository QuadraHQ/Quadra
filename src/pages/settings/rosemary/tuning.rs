use crate::backend::rosemary_tuning as tuning;
use crate::backend::rosemary_tuning::HIGHEST_FRAME_RATE;
use crate::components::fields::field;
use crate::components::file_row::{ChosenPath, Pick, file_row};
use crate::components::focus::inert_when;
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{
    PreferenceRow, preference_group, preference_row, push_button,
};
use crate::components::sizes::{FIELD_WIDTH, SMALL};
use crate::components::style::{Emphasis, Look};
use crate::pages::settings::SettingsMessage;
use crate::pages::settings::bound_rows::{
    SpinRange, choice_row_when, number_row, segments, slider_row, switch_row_when,
};
use crate::quadra::{Message, act};
use crate::state::{
    AppState, Choice, EFFECT_STRENGTHS, EnvironmentVariables, LATE_WARP_AHEADS, MOUSE_SMOOTHINGS,
    MainThreadCore, RENDER_SCALES, Reflex,
};
use iced::Element;

const FIRST_CUSTOM_FRAME_RATE: u32 = 90;
const MOST_LOCK_SPINS: u32 = 100_000;

const EFFECT_ICON: f32 = 20.0;

struct Overrides(EnvironmentVariables);

impl Overrides {
    fn leave_free(&self, name: &str) -> bool {
        tuning::overriding_value(&self.0, name).is_none()
    }

    fn explain<'a>(
        &self,
        row: PreferenceRow<'a>,
        name: &str,
        subtitle: &'static str,
    ) -> PreferenceRow<'a> {
        let row = row.subtitle_maybe((!subtitle.is_empty()).then_some(subtitle));
        match tuning::overriding_value(&self.0, name) {
            Some(value) => row
                .details(format!("Fixed by your environment variable {name}={value}"))
                .enabled(false),
            None => row,
        }
    }
}

pub fn fixed_row<'a>(state: &AppState, look: Look, names: &[&str]) -> Option<PreferenceRow<'a>> {
    let variables = state.environment_variables();
    let count = tuning::count_fixed_by_variables(&variables, names);
    let title = match count {
        0 => return None,
        1 => "1 of these is set in Environment variables".to_owned(),
        count => format!("{count} of these are set in Environment variables"),
    };
    let row = preference_row(look, title)
        .prefix(icon::tinted(Symbol::Warning, look.warning))
        .not_a_setting();
    Some(if tuning::has_movable_variables(&variables) {
        row.subtitle("Move them here to use the sliders and loadouts")
            .suffix(
                push_button(look, "Move here", Emphasis::Normal)
                    .on_press(Message::Settings(SettingsMessage::MoveTuningVariables)),
            )
    } else {
        row.subtitle("Change them in Settings, Advanced")
    })
}

pub fn effects_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    let strength_row = |symbol, title, percent, set: fn(&AppState, u32), variable, subtitle| {
        overrides.explain(
            slider_row(
                state,
                look,
                title,
                percent,
                SpinRange {
                    values: EFFECT_STRENGTHS,
                    step: 10,
                    unit: "%",
                },
                set,
                overrides.leave_free(variable),
            )
            .prefix(icon::sized(symbol, look.dimmed, EFFECT_ICON)),
            variable,
            subtitle,
        )
    };
    preference_group(look)
        .title("Graphics extras")
        .description("Drawn over Roblox. Off costs nothing.")
        .push(strength_row(
            Symbol::SmoothEdges,
            "Smooth edges",
            applied.smooth_edges(),
            |state, percent| state.set_smooth_edges(percent),
            tuning::SMOOTH_EDGES,
            "No jagged edges. Up to 7% less FPS",
        ))
        .push(strength_row(
            Symbol::CornerShadows,
            "Corner shadows",
            applied.corner_shadows(),
            |state, percent| state.set_corner_shadows(percent),
            tuning::CORNER_SHADOWS,
            "Darker where surfaces meet",
        ))
        .push(strength_row(
            Symbol::LampShadows,
            "Lamp shadows",
            applied.lamp_shadows(),
            |state, percent| state.set_lamp_shadows(percent),
            tuning::LAMP_SHADOWS,
            "Shadows for lamps without them",
        ))
        .push(strength_row(
            Symbol::SunShadows,
            "Sun shadows",
            applied.sun_shadows(),
            |state, percent| state.set_sun_shadows(percent),
            tuning::SUN_SHADOWS,
            "Fine shadows from the sun",
        ))
        .push(strength_row(
            Symbol::Shine,
            "Shine",
            applied.shine(),
            |state, percent| state.set_shine(percent),
            tuning::SHINE,
            "Light glinting near lamps",
        ))
        .push(strength_row(
            Symbol::LampGlow,
            "Lamp glow",
            applied.lamp_glow(),
            |state, percent| state.set_lamp_glow(percent),
            tuning::LAMP_GLOW,
            "Soft light in the air",
        ))
        .into()
}

pub fn picture_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    preference_group(look)
        .title("Picture size")
        .push(
            overrides.explain(
                slider_row(
                    state,
                    look,
                    "Render scale",
                    applied.render_scale(),
                    SpinRange {
                        values: RENDER_SCALES,
                        step: 5,
                        unit: "%",
                    },
                    |state, percent| state.set_render_scale(percent),
                    overrides.leave_free(tuning::RENDER_SCALE),
                )
                .details("Draws Roblox smaller and scales it up to the window, for more FPS"),
                tuning::RENDER_SCALE,
                "Lower means more FPS and a softer picture",
            ),
        )
        .push(
            overrides.explain(
                choice_row_when(
                    look,
                    "Upscaler",
                    applied.upscaler(),
                    |state, upscaler| state.set_upscaler(upscaler),
                    overrides.leave_free(tuning::UPSCALER),
                )
                .details("How a render scale below 100 is scaled up"),
                tuning::UPSCALER,
                "Sharpens the picture below 100%",
            ),
        )
        .into()
}

pub fn nvidia_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    let dlss_row: PreferenceRow<'a> = if overrides.leave_free(tuning::DLSS) {
        file_row(
            state,
            look,
            ChosenPath::DlssDirectory,
            "DLSS antialiasing",
            &[Pick::Folder],
        )
    } else {
        overrides.explain(preference_row(look, "DLSS antialiasing"), tuning::DLSS, "")
    };

    preference_group(look)
        .title("NVIDIA")
        .push(dlss_row)
        .push(overrides.explain(switch_row_when(
                look,
                "NVIDIA Smooth Motion",
                applied.smooth_motion(),
                |state, on| state.set_smooth_motion(on),
                overrides.leave_free(tuning::SMOOTH_MOTION),
            )
                .details("The driver adds a generated frame between every two. Smoother, with more latency. RTX 40 and newer"), tuning::SMOOTH_MOTION, "Smoother, with a little more delay"))
        .into()
}

pub fn latency_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    preference_group(look)
        .filled()
        .title("Mouse and latency")
        .push_maybe(fixed_row(state, look, &tuning::SPEED_VARIABLES))
        .push(overrides.explain(switch_row_when(
                look,
                "Late warp",
                applied.late_warp(),
                |state, on| state.set_late_warp(on),
                overrides.leave_free(tuning::LATE_WARP),
            )
                .details("The view follows your newest mouse movement, so aiming feels quicker"), tuning::LATE_WARP, "Aiming feels quicker: every picture uses your latest mouse movement"))
        .push(overrides.explain(choice_row_when(
                look,
                "NVIDIA Reflex",
                applied.reflex(),
                |state, reflex| state.set_reflex(reflex),
                overrides.leave_free(tuning::REFLEX),
            )
                .details("Less delay between your mouse and the screen. Automatic turns it on with late warp, Boost uses more power"), tuning::REFLEX, "Less delay between mouse and screen"))
        .push(overrides.explain(switch_row_when(
                look,
                "Keep the pointer in the window",
                applied.confine_pointer(),
                |state, on| state.set_confine_pointer(on),
                overrides.leave_free(tuning::CONFINE_POINTER),
            ), tuning::CONFINE_POINTER, "While Roblox has focus"))
        .into()
}

pub fn fine_latency_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    let warps = applied.late_warp();
    preference_group(look)
        .title("Fine tuning")
        .push(overrides.explain(slider_row(
                state,
                look,
                "Late warp prediction",
                applied.late_warp_ahead(),
                SpinRange {
                    values: LATE_WARP_AHEADS,
                    step: 25, unit: "%",
                },
                |state, percent| state.set_late_warp_ahead(percent),
                warps && overrides.leave_free(tuning::LATE_WARP_AHEAD),
            )
                .details("How far ahead to aim. More hides more delay, but overshoots when you stop. 100 is one refresh"), tuning::LATE_WARP_AHEAD, "More hides more delay, but overshoots when you stop"))
        .push(overrides.explain(number_row(
                look,
                "Reflex frame rate cap",
                applied.reflex_fps(),
                HIGHEST_FRAME_RATE,
                |state, fps| state.set_reflex_fps(fps),
                applied.reflex() != Reflex::Off && overrides.leave_free(tuning::REFLEX_FPS),
            ), tuning::REFLEX_FPS, "Only while Reflex is on. 0 is no cap"))
        .into()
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
            Self::NoLimit => "No limit",
            Self::Sixty => "60",
            Self::OneTwenty => "120",
            Self::Custom => "Custom",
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

    fn choose(state: &AppState, rate: Self) {
        match rate {
            Self::NoLimit => state.set_tick_fps(0u32),
            Self::Sixty => state.set_tick_fps(60u32),
            Self::OneTwenty => state.set_tick_fps(120u32),
            Self::Custom if Self::of(state.tick_fps()) != Self::Custom => {
                state.set_tick_fps(FIRST_CUSTOM_FRAME_RATE);
            }
            Self::Custom => {}
        }
    }
}

pub fn frame_rate_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    let redraws = applied.tick_fps() > 0 || !overrides.leave_free(tuning::TICK_FPS);
    let is_free = overrides.leave_free(tuning::TICK_FPS);
    preference_group(look)
        .title("Game frame rate")
        .description("Roblox draws fewer frames and Quadra fills in the rest. Roblox's own limit is on the Roblox tab.")
        .push(overrides.explain(
            preference_row(look, "Limit")
                .suffix(segments(
                    look,
                    FrameRate::of(applied.tick_fps()),
                    is_free,
                    FrameRate::choose,
                ))
                .controls_below(look.is_narrow)
                .details("How many frames Roblox itself makes. The rest, up to your refresh rate, follow your mouse. Not with DLSS"),
            tuning::TICK_FPS,
            "",
        ))
        .push_maybe((FrameRate::of(applied.tick_fps()) == FrameRate::Custom).then(|| {
            number_row(
                look,
                "Frames a second",
                applied.tick_fps(),
                HIGHEST_FRAME_RATE,
                |state, fps| state.set_tick_fps(fps),
                is_free,
            )
        }))
        .push(overrides.explain(slider_row(
                state,
                look,
                "Mouse smoothing",
                applied.mouse_smooth(),
                SpinRange {
                    values: MOUSE_SMOOTHINGS,
                    step: 1, unit: " ms",
                },
                |state, milliseconds| state.set_mouse_smooth(milliseconds),
                redraws && overrides.leave_free(tuning::MOUSE_SMOOTH),
            )
                .details("Only with a game frame rate. Steadier turns, for a delay of half of this"), tuning::MOUSE_SMOOTH, if redraws { "Evens out aiming between frames" } else { "Needs a limit" }))
        .push(overrides.explain(switch_row_when(
                look,
                "Answer clicks early",
                applied.tick_on_input(),
                |state, on| state.set_tick_on_input(on),
                redraws && overrides.leave_free(tuning::TICK_ON_INPUT),
            )
                .details("Only with a game frame rate. Clicks and keys don't wait for the next frame"), tuning::TICK_ON_INPUT, if redraws { "Clicks don't wait for the next frame" } else { "Needs a limit" }))
        .push(overrides.explain(switch_row_when(
                look,
                "Follow the server",
                applied.tick_on_server(),
                |state, on| state.set_tick_on_server(on),
                redraws && overrides.leave_free(tuning::TICK_ON_SERVER),
            )
                .details("Only with a game frame rate. Frames start just after news from the server, for a lower ping"), tuning::TICK_ON_SERVER, if redraws { "Frames start right after news from the server" } else { "Needs a limit" }))
        .into()
}

pub fn processor_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    let cpus = applied.spare_cpus();
    let reserves_a_core = applied.main_thread_core() != MainThreadCore::Shared
        || !overrides.leave_free(tuning::MAIN_THREAD_CORE);
    preference_group(look)
        .title("Processor")
        .description("Can raise or lower your FPS. Try one at a time.")
        .push(overrides.explain(choice_row_when(
                look,
                "Core for the main thread",
                applied.main_thread_core(),
                |state, core| state.set_main_thread_core(core),
                overrides.leave_free(tuning::MAIN_THREAD_CORE),
            )
                .details("Keeps other threads off one of the fastest cores. Keep the faster tries both ways"), tuning::MAIN_THREAD_CORE, "Gives the game one of the fastest cores for itself"))
        .push(overrides.explain(text_row(
                look,
                "Spare CPUs",
                &cpus,
                cpus.is_empty() || tuning::is_cpu_list(&cpus),
                |state, cpus| state.set_spare_cpus(cpus),
                reserves_a_core && overrides.leave_free(tuning::SPARE_CPUS),
            )
                .details("Only with a main thread core: CPUs for background threads, like 8-15,24-31"), tuning::SPARE_CPUS, "Which CPUs do the background work"))
        .push(overrides.explain(number_row(
                look,
                "Lock spins",
                applied.lock_spins(),
                MOST_LOCK_SPINS,
                |state, spins| state.set_lock_spins(spins),
                overrides.leave_free(tuning::LOCK_SPINS),
            )
                .details("Rosemary's default is 128. Around 10000 can raise FPS but uses more CPU"), tuning::LOCK_SPINS, "More can raise FPS, but uses more power"))
        .push(overrides.explain(switch_row_when(
                look,
                "Huge pages",
                applied.huge_pages(),
                |state, on| state.set_huge_pages(on),
                overrides.leave_free(tuning::HUGE_PAGES),
            )
                .details("Can speed up the main thread. Uses more memory and can stutter when memory is fragmented"), tuning::HUGE_PAGES, "Can raise FPS. Uses more memory"))
        .into()
}

pub fn rare_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    preference_group(look)
        .title("While Roblox runs")
        .push(overrides.explain(
            number_row(
                look,
                "Background frame rate",
                applied.background_fps(),
                HIGHEST_FRAME_RATE,
                |state, fps| state.set_background_fps(fps),
                overrides.leave_free(tuning::BACKGROUND_FPS),
            ),
            tuning::BACKGROUND_FPS,
            "Limits Roblox while another window has focus. 0 is no limit",
        ))
        .push(overrides.explain(
            switch_row_when(
                look,
                "Skip unused CPU flags",
                applied.dead_flags(),
                |state, on| state.set_dead_flags(on),
                overrides.leave_free(tuning::DEAD_FLAGS),
            ),
            tuning::DEAD_FLAGS,
            "Experimental. Slightly faster, but can make Roblox misbehave",
        ))
        .into()
}

pub fn experts_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    let reserves_a_core = applied.main_thread_core() != MainThreadCore::Shared
        || !overrides.leave_free(tuning::MAIN_THREAD_CORE);
    let key_map = applied.key_map();
    preference_group(look)
        .title("Rosemary extras")
        .description("Start with your next game.")
        .push(overrides.explain(text_row(
                look,
                "Key map",
                &key_map,
                key_map.is_empty() || tuning::is_key_map(&key_map),
                |state, map| state.set_key_map(map),
                overrides.leave_free(tuning::KEY_MAP),
            )
                .details("Inputs that act as others, by SDL number: 8:9 makes E act as F, mouse4:44 a side button as Space"), tuning::KEY_MAP, "Makes keys and buttons act as others"))
        .push(overrides.explain(text_row(
                look,
                "Microphone",
                &applied.audio_input(),
                true,
                |state, name| state.set_audio_input(name),
                overrides.leave_free(tuning::AUDIO_INPUT),
            ), tuning::AUDIO_INPUT, "Part of its name. Empty uses your system's default"))
        .push(overrides.explain(switch_row_when(
                look,
                "Health log",
                applied.health_log(),
                |state, on| state.set_health_log(on),
                overrides.leave_free(tuning::HEALTH_LOG),
            )
                .details("Adds a line a minute to Roblox's log with the frame rate and what may limit it"), tuning::HEALTH_LOG, "Notes the frame rate in the log every minute"))
        .push(overrides.explain(switch_row_when(
                look,
                "Keep Roblox on performance cores",
                applied.pin_performance_cores(),
                |state, on| state.set_pin_performance_cores(on),
                overrides.leave_free(tuning::PIN_PERFORMANCE_CORES),
            )
                .details("Only for CPUs with performance and efficiency cores. Not measured yet"), tuning::PIN_PERFORMANCE_CORES, "For processors with two kinds of cores"))
        .push(overrides.explain(switch_row_when(
                look,
                "Memory scout",
                applied.memory_scout(),
                |state, on| state.set_memory_scout(on),
                reserves_a_core && overrides.leave_free(tuning::MEMORY_SCOUT),
            )
                .details("Only on Intel and with a main thread core. Fetches memory the main thread is about to need"), tuning::MEMORY_SCOUT, "Fetches memory before the game needs it. Intel only"))
        .into()
}

fn text_row<'a>(
    look: Look,
    title: &'static str,
    text: &str,
    is_valid: bool,
    set: fn(&AppState, &str),
    enabled: bool,
) -> PreferenceRow<'a> {
    let input = field(look, "None", text, is_valid)
        .font(look.mono)
        .size(look.sized(SMALL))
        .width(look.sized(FIELD_WIDTH))
        .on_input_maybe(
            enabled.then_some(move |typed: String| act(move |state| set(state, &typed))),
        );
    preference_row(look, title)
        .suffix(inert_when(!enabled, input))
        .enabled(enabled)
}
