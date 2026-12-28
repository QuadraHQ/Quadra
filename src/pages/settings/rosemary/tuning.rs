use crate::backend::rosemary_tuning as tuning;
use crate::components::file_row::{ChosenPath, Pick, file_row};
use crate::components::preferences::{
    PreferenceRow, preference_group, preference_row, push_button,
};
use crate::components::style::{self, Emphasis, Look};
use crate::pages::settings::SettingsMessage;
use crate::pages::settings::bound_rows::{
    SpinRange, choice_row_when, spin_row, switch_row_when, typed_spin_row,
};
use crate::quadra::{Message, act};
use crate::state::{
    AppState, EnvironmentVariables, LATE_WARP_AHEADS, MOUSE_SMOOTHINGS, MainThreadCore,
    RENDER_SCALES, Reflex,
};
use iced::Element;
use iced::widget::text_input;

const HIGHEST_FRAME_RATE: u32 = 1000;
const MOST_LOCK_SPINS: u32 = 100_000;
const CPU_LIST_WIDTH: f32 = 140.0;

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
        match tuning::overriding_value(&self.0, name) {
            Some(value) => row
                .subtitle(format!("Set by your environment variable {name}={value}"))
                .enabled(false),
            None => row.subtitle(subtitle),
        }
    }
}

pub fn tuning_groups<'a>(state: &AppState, look: Look) -> [Element<'a, Message>; 2] {
    let overrides = Overrides(state.environment_variables());
    [
        frames_group(state, &overrides, look),
        performance_group(state, &overrides, look),
    ]
}

fn frames_group<'a>(state: &AppState, overrides: &Overrides, look: Look) -> Element<'a, Message> {
    let move_row = tuning::has_movable_variables(&overrides.0).then(|| {
        preference_row(look, "Some of these are environment variables")
            .subtitle("Move their values into these settings and turn the variables off")
            .suffix(
                push_button(look, "Move here", Emphasis::Suggested)
                    .on_press(Message::Settings(SettingsMessage::MoveTuningVariables)),
            )
    });
    let warps = state.late_warp() || !overrides.leave_free(tuning::LATE_WARP);
    let redraws = state.tick_fps() > 0 || !overrides.leave_free(tuning::TICK_FPS);
    let dlss_row: Element<'a, Message> = if overrides.leave_free(tuning::DLSS) {
        file_row(
            state,
            look,
            ChosenPath::DlssDirectory,
            "DLSS antialiasing (libnvidia-ngx-dlss folder)",
            &[Pick::Folder],
        )
    } else {
        overrides
            .explain(preference_row(look, "DLSS antialiasing"), tuning::DLSS, "")
            .into()
    };

    preference_group(look)
        .title("Late warp and latency")
        .description(
            "For Rosemary builds with late warp, such as redybcs/rosemary; other builds ignore \
             what they don't know. Applies to Roblox, not Studio, the next time it starts.",
        )
        .push_maybe(move_row)
        .push(overrides.explain(
            switch_row_when(
                look,
                "Late warp",
                state.late_warp(),
                |state, on| state.set_late_warp(on),
                overrides.leave_free(tuning::LATE_WARP),
            ),
            tuning::LATE_WARP,
            "Turns each finished frame by your newest mouse movement before it's shown",
        ))
        .push(overrides.explain(
            spin_row(
                look,
                "Late warp prediction (%)",
                state.late_warp_ahead(),
                SpinRange {
                    values: LATE_WARP_AHEADS,
                    step: 25,
                },
                |state, percent| state.set_late_warp_ahead(percent),
                warps && overrides.leave_free(tuning::LATE_WARP_AHEAD),
            ),
            tuning::LATE_WARP_AHEAD,
            "How far ahead to aim, 100 is one refresh. More covers more delay but overshoots when you stop",
        ))
        .push(overrides.explain(
            choice_row_when(
                look,
                "NVIDIA Reflex",
                state.reflex(),
                |state, reflex| state.set_reflex(reflex),
                overrides.leave_free(tuning::REFLEX),
            ),
            tuning::REFLEX,
            "Automatic turns it on with late warp. Boost also keeps the GPU's clocks up",
        ))
        .push(overrides.explain(
            typed_spin_row(
                look,
                "Reflex frame rate cap",
                state.reflex_fps(),
                HIGHEST_FRAME_RATE,
                10,
                |state, fps| state.set_reflex_fps(fps),
                state.reflex() != Reflex::Off && overrides.leave_free(tuning::REFLEX_FPS),
            ),
            tuning::REFLEX_FPS,
            "Only while Reflex is on. 0 is no cap",
        ))
        .push(overrides.explain(
            typed_spin_row(
                look,
                "Game frame rate",
                state.tick_fps(),
                HIGHEST_FRAME_RATE,
                10,
                |state, fps| state.set_tick_fps(fps),
                overrides.leave_free(tuning::TICK_FPS),
            ),
            tuning::TICK_FPS,
            "Roblox makes this many frames, and the rest up to your refresh rate are redrawn from the \
             mouse. Not with DLSS. 0 turns it off",
        ))
        .push(overrides.explain(
            spin_row(
                look,
                "Mouse smoothing (ms)",
                state.mouse_smooth(),
                SpinRange {
                    values: MOUSE_SMOOTHINGS,
                    step: 1,
                },
                |state, milliseconds| state.set_mouse_smooth(milliseconds),
                redraws && overrides.leave_free(tuning::MOUSE_SMOOTH),
            ),
            tuning::MOUSE_SMOOTH,
            "Only with a game frame rate. Half of it is added delay",
        ))
        .push(overrides.explain(
            switch_row_when(
                look,
                "Start a frame early on input",
                state.tick_on_input(),
                |state, on| state.set_tick_on_input(on),
                redraws && overrides.leave_free(tuning::TICK_ON_INPUT),
            ),
            tuning::TICK_ON_INPUT,
            "Only with a game frame rate. Clicks and keys don't wait for the next frame",
        ))
        .push(dlss_row)
        .push(overrides.explain(
            switch_row_when(
                look,
                "NVIDIA Smooth Motion",
                state.smooth_motion(),
                |state, on| state.set_smooth_motion(on),
                overrides.leave_free(tuning::SMOOTH_MOTION),
            ),
            tuning::SMOOTH_MOTION,
            "The driver adds a generated frame between every two. Smoother, with more latency. RTX 40 and newer",
        ))
        .into()
}

fn performance_group<'a>(
    state: &AppState,
    overrides: &Overrides,
    look: Look,
) -> Element<'a, Message> {
    preference_group(look)
        .title("Rosemary performance")
        .description("Applies to Roblox, not Studio, the next time it starts.")
        .push(overrides.explain(
            spin_row(
                look,
                "Render scale (%)",
                state.render_scale(),
                SpinRange {
                    values: RENDER_SCALES,
                    step: 5,
                },
                |state, percent| state.set_render_scale(percent),
                overrides.leave_free(tuning::RENDER_SCALE),
            ),
            tuning::RENDER_SCALE,
            "Draws Roblox smaller and scales it up to the window, for more FPS",
        ))
        .push(overrides.explain(
            choice_row_when(
                look,
                "Upscaler",
                state.upscaler(),
                |state, upscaler| state.set_upscaler(upscaler),
                overrides.leave_free(tuning::UPSCALER),
            ),
            tuning::UPSCALER,
            "How a render scale below 100 is scaled up",
        ))
        .push(overrides.explain(
            typed_spin_row(
                look,
                "Background frame rate",
                state.background_fps(),
                HIGHEST_FRAME_RATE,
                5,
                |state, fps| state.set_background_fps(fps),
                overrides.leave_free(tuning::BACKGROUND_FPS),
            ),
            tuning::BACKGROUND_FPS,
            "Limits Roblox while another window has focus. 0 is no limit",
        ))
        .push(overrides.explain(
            choice_row_when(
                look,
                "Core for the main thread",
                state.main_thread_core(),
                |state, core| state.set_main_thread_core(core),
                overrides.leave_free(tuning::MAIN_THREAD_CORE),
            ),
            tuning::MAIN_THREAD_CORE,
            "Keeps other threads off one of the fastest cores. Keep the faster tries both ways",
        ))
        .push(overrides.explain(spare_cpus_row(state, overrides, look), tuning::SPARE_CPUS,
            "Only with a main thread core: CPUs for background threads, like 8-15,24-31",
        ))
        .push(overrides.explain(
            typed_spin_row(
                look,
                "Lock spins",
                state.lock_spins(),
                MOST_LOCK_SPINS,
                1000,
                |state, spins| state.set_lock_spins(spins),
                overrides.leave_free(tuning::LOCK_SPINS),
            ),
            tuning::LOCK_SPINS,
            "Rosemary's default is 128. Around 10000 can raise FPS but uses more CPU",
        ))
        .push(overrides.explain(
            switch_row_when(
                look,
                "Huge pages",
                state.huge_pages(),
                |state, on| state.set_huge_pages(on),
                overrides.leave_free(tuning::HUGE_PAGES),
            ),
            tuning::HUGE_PAGES,
            "Can speed up the main thread. Uses more memory and can stutter when memory is fragmented",
        ))
        .push(overrides.explain(
            switch_row_when(
                look,
                "Skip unused CPU flags",
                state.dead_flags(),
                |state, on| state.set_dead_flags(on),
                overrides.leave_free(tuning::DEAD_FLAGS),
            ),
            tuning::DEAD_FLAGS,
            "Experimental. Slightly faster, but can make Roblox misbehave",
        ))
        .push(overrides.explain(
            switch_row_when(
                look,
                "Keep the pointer in the window",
                state.confine_pointer(),
                |state, on| state.set_confine_pointer(on),
                overrides.leave_free(tuning::CONFINE_POINTER),
            ),
            tuning::CONFINE_POINTER,
            "While Roblox has focus",
        ))
        .into()
}

fn spare_cpus_row<'a>(state: &AppState, overrides: &Overrides, look: Look) -> PreferenceRow<'a> {
    let cpus = state.spare_cpus();
    let is_valid = cpus.is_empty() || tuning::is_cpu_list(&cpus);
    let reserves_a_core = state.main_thread_core() != MainThreadCore::Shared
        || !overrides.leave_free(tuning::MAIN_THREAD_CORE);
    let enabled = reserves_a_core && overrides.leave_free(tuning::SPARE_CPUS);
    let input = text_input("None", &cpus)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(CPU_LIST_WIDTH)
        .padding([6, 10])
        .style(style::input(look, is_valid))
        .on_input_maybe(
            enabled.then_some(|cpus: String| act(move |state| state.set_spare_cpus(cpus.as_str()))),
        );
    preference_row(look, "Spare CPUs")
        .suffix(input)
        .enabled(enabled)
}
