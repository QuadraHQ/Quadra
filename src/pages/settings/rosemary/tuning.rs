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
    AppState, CLOUD_DETAILS, Choice, EFFECT_STRENGTHS, EnvironmentVariables, HDR_PEAKS,
    LATE_WARP_AHEADS, LIGHT_BOUNCES, MOUSE_SMOOTHINGS, MainThreadCore, RAY_LIGHTS, REDRAWN_EVERY,
    RENDER_SCALES, Rays, Reflex, WORLD_SCALES,
};
use iced::Element;

const FIRST_CUSTOM_FRAME_RATE: u32 = 90;
const MOST_LOCK_SPINS: u32 = 100_000;

const EFFECT_ICON: f32 = 20.0;
const NEEDS_REDRAWING: &str = "Needs a limit or Fill in frames";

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
        .push(overrides.explain(slider_row(
                state,
                look,
                "3D scene scale",
                applied.world_scale(),
                SpinRange { values: WORLD_SCALES, step: 5, unit: "%" },
                |state, value| state.set_world_scale(value),
                overrides.leave_free(tuning::WORLD_SCALE),
            )
            .details("Draws the 3D scene smaller and enlarges it with FSR 1, or with DLSS if its folder is chosen. Helps when the graphics card limits your FPS"), tuning::WORLD_SCALE, "Lower means more FPS. Menus and text stay sharp"))
        .into()
}

pub fn rays_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    let rays = applied.rays();
    let fixed_by = tuning::RAY_VARIABLES
        .into_iter()
        .find(|name| !overrides.leave_free(name));
    let is_free = fixed_by.is_none();
    let has_shadows = applied.lamp_shadows() > 0 || applied.sun_shadows() > 0;
    let explanation = match rays {
        Rays::Shadows if !has_shadows => "Turn on Lamp shadows or Sun shadows for this",
        _ => "Real light and shadows, for a lot of FPS",
    };
    preference_group(look)
        .title("Ray tracing")
        .push(overrides.explain(
            choice_row_when(look, "Rays", rays, |state, rays| state.set_rays(rays), is_free)
                .details("Needs a graphics card with ray tracing. Shadows cost the least. Ray traced light can halve your FPS or worse, and path tracing costs more still"),
            fixed_by.unwrap_or(tuning::RAY_TRACING),
            explanation,
        ))
        .push_maybe((rays == Rays::Light).then(|| {
            slider_row(
                state,
                look,
                "Ray light strength",
                applied.ray_light(),
                SpinRange { values: RAY_LIGHTS, step: 10, unit: "%" },
                |state, percent| state.set_ray_light(percent),
                is_free,
            )
            .subtitle("How strongly surfaces light each other")
        }))
        .push_maybe((rays == Rays::Paths).then(|| {
            slider_row(
                state,
                look,
                "Light bounces",
                applied.light_bounces(),
                SpinRange { values: LIGHT_BOUNCES, step: 1, unit: "" },
                |state, bounces| state.set_light_bounces(bounces),
                is_free,
            )
            .subtitle("More light rooms better and cost FPS. 3 does for most")
        }))
        .into()
}

pub fn more_frames_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    preference_group(look)
        .title("For more FPS")
        .push(overrides.explain(switch_row_when(
                look,
                "Least graphics",
                applied.least_graphics(),
                |state, on| state.set_least_graphics(on),
                overrides.leave_free(tuning::POTATO),
            )
            .details("The least that still shows a game: also no clouds, bloom, blur or lamp shadows, blurry textures and a 3D scene at half size. Turns the graphics extras and ray tracing off. Seeing through fog may count as cheating in some games"), tuning::POTATO, "No fog, sky or shadows. Some games may call it cheating"))
        .push(overrides.explain(number_row(
                look,
                "Drop effects below",
                applied.auto_quality(),
                HIGHEST_FRAME_RATE,
                |state, number| state.set_auto_quality(number),
                overrides.leave_free(tuning::AUTO_QUALITY),
            )
            .details("While the graphics card is too slow for this frame rate, ray traced light goes first, then shadows, then corner shadows, then the size of the 3D scene. They come back once there is time"), tuning::AUTO_QUALITY, "Does without effects while FPS is lower. 0 is never"))
        .push(overrides.explain(slider_row(
                state,
                look,
                "Redraw shadows every",
                applied.shadow_every(),
                SpinRange { values: REDRAWN_EVERY, step: 1, unit: "" },
                |state, value| state.set_shadow_every(value),
                overrides.leave_free(tuning::SHADOW_EVERY),
            ), tuning::SHADOW_EVERY, "Frames apart. Above 1, moving shadows lag behind"))
        .push(overrides.explain(slider_row(
                state,
                look,
                "Redraw reflections every",
                applied.reflection_every(),
                SpinRange { values: REDRAWN_EVERY, step: 1, unit: "" },
                |state, value| state.set_reflection_every(value),
                overrides.leave_free(tuning::REFLECTION_EVERY),
            ), tuning::REFLECTION_EVERY, "Frames apart. Above 1 saves a little time"))
        .into()
}

pub fn look_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    preference_group(look)
        .title("Look")
        .push(overrides.explain(slider_row(
                state,
                look,
                "Motion blur",
                applied.motion_blur(),
                SpinRange { values: EFFECT_STRENGTHS, step: 10, unit: "%" },
                |state, value| state.set_motion_blur(value),
                overrides.leave_free(tuning::MOTION_BLUR),
            ), tuning::MOTION_BLUR, "Blurs what moves, not what you turn past"))
        .push(overrides.explain(slider_row(
                state,
                look,
                "Shadow sharpness",
                applied.shadow_sharpness(),
                SpinRange { values: EFFECT_STRENGTHS, step: 10, unit: "%" },
                |state, value| state.set_shadow_sharpness(value),
                overrides.leave_free(tuning::SHADOW_SHARPNESS),
            ), tuning::SHADOW_SHARPNESS, "Sharper Roblox shadows. 100% shows their squares"))
        .push(overrides.explain(slider_row(
                state,
                look,
                "Cloud detail",
                applied.cloud_detail(),
                SpinRange { values: CLOUD_DETAILS, step: 1, unit: "×" },
                |state, value| state.set_cloud_detail(value),
                overrides.leave_free(tuning::CLOUD_DETAIL),
            ), tuning::CLOUD_DETAIL, "Finer edges on Roblox's clouds"))
        .push(overrides.explain(number_row(
                look,
                "HDR brightness",
                applied.hdr_peak(),
                *HDR_PEAKS.end(),
                |state, number| state.set_hdr_peak(number),
                overrides.leave_free(tuning::HDR),
            )
            .details("In cd/m². Shows Roblox in HDR where your desktop takes it. Off while a frame generation layer is active"), tuning::HDR, "Your display's peak, 203 to 10000. 0 is off"))
        .push(folder_row(
            state,
            look,
            overrides,
            "Replacement textures",
            ChosenPath::MaterialsDirectory,
            tuning::MATERIALS,
            "A folder of .pam pictures shown in place of the game's textures",
        ))
        .push(folder_row(
            state,
            look,
            overrides,
            "Photo folder",
            ChosenPath::PhotoDirectory,
            tuning::PHOTO,
            "Ctrl+F12 saves the 3D scene here without the HUD. Hold the camera still for smoother edges",
        ))
        .into()
}

fn folder_row<'a>(
    state: &AppState,
    look: Look,
    overrides: &Overrides,
    title: &'static str,
    folder: ChosenPath,
    variable: &str,
    details: &'static str,
) -> PreferenceRow<'a> {
    if overrides.leave_free(variable) {
        file_row(state, look, folder, title, &[Pick::Folder]).details(details)
    } else {
        overrides.explain(preference_row(look, title), variable, "")
    }
}

pub fn nvidia_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let overrides = &Overrides(state.environment_variables());
    let applied = &tuning::as_the_game_gets_them(state);
    preference_group(look)
        .title("NVIDIA")
        .push(folder_row(
            state,
            look,
            overrides,
            "DLSS antialiasing",
            ChosenPath::DlssDirectory,
            tuning::DLSS,
            "The folder with libnvidia-ngx-dlss. Smooths edges, or enlarges the 3D scene when its scale is below 100%. With libnvidia-ngx-dlssd beside it, path tracing uses Ray Reconstruction, which costs far more FPS",
        ))
        .push(folder_row(
            state,
            look,
            overrides,
            "DLSS 5 (experimental)",
            ChosenPath::Dlss5Directory,
            tuning::DLSS5,
            "The folder Rosemary's DLSS 5 installer made. Repaints the 3D scene, names and signs in it too, and lowers FPS. Needs DLSS antialiasing and an RTX 50 card",
        ))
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
    let has_limit = applied.tick_fps() > 0 || !overrides.leave_free(tuning::TICK_FPS);
    let redraws = has_limit || applied.frame_generation();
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
        .push(overrides.explain(switch_row_when(
                look,
                "Fill in frames",
                applied.frame_generation(),
                |state, on| state.set_frame_generation(on),
                !has_limit && overrides.leave_free(tuning::FRAME_GENERATION),
            )
            .details("Draws frames between Roblox's own, up to your refresh rate, from where the mouse and camera are. Helps when the processor limits your FPS"), tuning::FRAME_GENERATION, if has_limit { "Already on with a limit" } else { "Smoother while Roblox runs as fast as it can" }))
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
                .details("Only with a game frame rate. Steadier turns, for a delay of half of this"), tuning::MOUSE_SMOOTH, if redraws { "Evens out aiming between frames" } else { NEEDS_REDRAWING }))
        .push(overrides.explain(switch_row_when(
                look,
                "Answer clicks early",
                applied.tick_on_input(),
                |state, on| state.set_tick_on_input(on),
                has_limit && overrides.leave_free(tuning::TICK_ON_INPUT),
            )
                .details("Only with a game frame rate. Clicks and keys don't wait for the next frame"), tuning::TICK_ON_INPUT, if has_limit { "Clicks don't wait for the next frame" } else { "Needs a limit" }))
        .push(overrides.explain(switch_row_when(
                look,
                "Follow the server",
                applied.tick_on_server(),
                |state, on| state.set_tick_on_server(on),
                has_limit && overrides.leave_free(tuning::TICK_ON_SERVER),
            )
                .details("Only with a game frame rate. Frames start just after news from the server, for a lower ping"), tuning::TICK_ON_SERVER, if has_limit { "Frames start right after news from the server" } else { "Needs a limit" }))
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
    let stereo = applied.stereo();
    let redraws = applied.tick_fps() > 0
        || applied.frame_generation()
        || !overrides.leave_free(tuning::TICK_FPS);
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
                "GPU overlay",
                applied.gpu_overlay(),
                |state, on| state.set_gpu_overlay(on),
                overrides.leave_free(tuning::GPU_OVERLAY),
            )
            .details("Milliseconds for each kind of pass, at the bottom left. Not shown with HDR"), tuning::GPU_OVERLAY, "Shows what takes the graphics card's time"))
        .push(overrides.explain(text_row(
                look,
                "3D side by side",
                &stereo,
                stereo.is_empty() || tuning::is_eye_distance(&stereo),
                |state, distance| state.set_stereo(distance),
                redraws && overrides.leave_free(tuning::STEREO),
            )
                .details("Experimental. A picture for each eye, for 3D displays and headsets. Studs between the eyes, 0.01 to 5, such as 0.2. Needs a game frame rate or Fill in frames"), tuning::STEREO, if redraws { "Studs between the eyes, such as 0.2" } else { NEEDS_REDRAWING }))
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
