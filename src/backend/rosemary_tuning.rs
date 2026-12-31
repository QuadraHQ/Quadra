use crate::state::{
    AppState, CLOUD_DETAILS, DEFAULT_LOCK_SPINS, EFFECT_STRENGTHS, EnvironmentVariables,
    FULL_RENDER_SCALE, HDR_PEAKS, LATE_WARP_AHEADS, LIGHT_BOUNCES, MOUSE_SMOOTHINGS,
    MainThreadCore, RAY_LIGHTS, REDRAWN_EVERY, RENDER_SCALES, Rays, Reflex, Upscaler, WORLD_SCALES,
};

pub const LATE_WARP: &str = "ROSEMARY_LATE_WARP";
pub const LATE_WARP_AHEAD: &str = "ROSEMARY_LATE_WARP_AHEAD";
pub const REFLEX: &str = "ROSEMARY_REFLEX";
pub const REFLEX_FPS: &str = "ROSEMARY_REFLEX_FPS";
pub const TICK_FPS: &str = "ROSEMARY_TICK_FPS";
pub const MOUSE_SMOOTH: &str = "ROSEMARY_MOUSE_SMOOTH";
pub const TICK_ON_INPUT: &str = "ROSEMARY_TICK_ON_INPUT";
pub const TICK_ON_SERVER: &str = "ROSEMARY_TICK_ON_SERVER";
pub const SMOOTH_EDGES: &str = "ROSEMARY_SMOOTH_EDGES";
pub const CORNER_SHADOWS: &str = "ROSEMARY_CORNER_SHADOWS";
pub const LAMP_SHADOWS: &str = "ROSEMARY_LAMP_SHADOWS";
pub const SUN_SHADOWS: &str = "ROSEMARY_SUN_SHADOWS";
pub const SHINE: &str = "ROSEMARY_SHINE";
pub const LAMP_GLOW: &str = "ROSEMARY_LAMP_GLOW";
pub const DLSS: &str = "ROSEMARY_DLSS";
pub const SMOOTH_MOTION: &str = "NVPRESENT_ENABLE_SMOOTH_MOTION";
pub const RENDER_SCALE: &str = "ROSEMARY_RENDER_SCALE";
pub const UPSCALER: &str = "ROSEMARY_UPSCALER";
pub const BACKGROUND_FPS: &str = "ROSEMARY_BACKGROUND_FPS";
pub const MAIN_THREAD_CORE: &str = "ROSEMARY_MAIN_THREAD_CORE";
pub const SPARE_CPUS: &str = "ROSEMARY_SPARE_CPUS";
pub const LOCK_SPINS: &str = "ROSEMARY_ULOCK_SPINS";
pub const HUGE_PAGES: &str = "ROSEMARY_HUGE_PAGES";
pub const DEAD_FLAGS: &str = "ROSEMARY_DEAD_FLAGS";
pub const CONFINE_POINTER: &str = "ROSEMARY_CONFINE_POINTER";
pub const PIN_PERFORMANCE_CORES: &str = "ROSEMARY_PIN_PERFORMANCE_CORES";
pub const MEMORY_SCOUT: &str = "ROSEMARY_MEMORY_SCOUT";
pub const AUDIO_INPUT: &str = "ROSEMARY_AUDIO_INPUT";
pub const KEY_MAP: &str = "ROSEMARY_KEY_MAP";
pub const HEALTH_LOG: &str = "ROSEMARY_HEALTH_LOG";
pub const RAY_TRACING: &str = "ROSEMARY_RAY_TRACING";
pub const OVERDRIVE: &str = "ROSEMARY_OVERDRIVE";
pub const PATH_TRACING: &str = "ROSEMARY_PATH_TRACING";
pub const FRAME_GENERATION: &str = "ROSEMARY_FRAME_GENERATION";
pub const AUTO_QUALITY: &str = "ROSEMARY_AUTO_QUALITY";
pub const WORLD_SCALE: &str = "ROSEMARY_WORLD_SCALE";
pub const POTATO: &str = "ROSEMARY_POTATO";
pub const SHADOW_EVERY: &str = "ROSEMARY_SHADOW_EVERY";
pub const REFLECTION_EVERY: &str = "ROSEMARY_REFLECTION_EVERY";
pub const MOTION_BLUR: &str = "ROSEMARY_MOTION_BLUR";
pub const SHADOW_SHARPNESS: &str = "ROSEMARY_SHADOW_SHARPNESS";
pub const CLOUD_DETAIL: &str = "ROSEMARY_CLOUD_DETAIL";
pub const HDR: &str = "ROSEMARY_HDR";
pub const MATERIALS: &str = "ROSEMARY_MATERIALS";
pub const PHOTO: &str = "ROSEMARY_PHOTO";
pub const DLSS5: &str = "ROSEMARY_DLSS5";
pub const STEREO: &str = "ROSEMARY_STEREO";
pub const GPU_OVERLAY: &str = "ROSEMARY_GPU_OVERLAY";
pub const RAY_VARIABLES: [&str; 3] = [RAY_TRACING, OVERDRIVE, PATH_TRACING];

pub const HIGHEST_FRAME_RATE: u32 = 1000;
const EYE_DISTANCES: std::ops::RangeInclusive<f32> = 0.01..=5.0;
const KEY_SCANCODES: std::ops::Range<u32> = 4..224;
const CAPS_LOCK_SCANCODE: u32 = 57;
const MOUSE_BUTTONS: std::ops::RangeInclusive<u32> = 1..=32;
const PAD_BUTTONS: std::ops::Range<u32> = 0..26;
const PAD_AXIS_HALVES: std::ops::Range<u32> = 32..44;

pub fn environment(state: &AppState) -> Vec<(&'static str, String)> {
    let switched_on = |name, on: bool| on.then(|| (name, "1".to_owned()));
    let number = |name, value: u32, unset: u32| (value != unset).then(|| (name, value.to_string()));
    let fraction = |name, percent: u32| (name, (f64::from(percent) / 100.0).to_string());

    let strength = |name, percent: u32| (percent > 0).then(|| fraction(name, percent));

    let variables = state.environment_variables();
    let is_overridden = |name| overriding_value(&variables, name).is_some();
    let warps = state.late_warp() || is_overridden(LATE_WARP);
    let above_first = |name, value: u32, range: std::ops::RangeInclusive<u32>| {
        (range.contains(&value) && value != *range.start()).then(|| (name, value.to_string()))
    };
    let folder = |name, folder: String| (!folder.is_empty()).then_some((name, folder));
    let rays = state.rays();
    let has_limit = state.tick_fps() > 0 || is_overridden(TICK_FPS);
    let redraws = has_limit || state.frame_generation() || is_overridden(FRAME_GENERATION);
    let main_thread_core = state.main_thread_core();
    let reserves_a_core =
        main_thread_core != MainThreadCore::Shared || is_overridden(MAIN_THREAD_CORE);
    let spare_cpus = state.spare_cpus();
    let uses_reflex = as_the_game_gets_them(state).reflex() != Reflex::Off;
    let dlss = state.dlss_directory();
    let has_dlss = !dlss.is_empty() || is_overridden(DLSS);
    let stereo = state.stereo();
    let audio_input = state.audio_input().trim().to_owned();
    let key_map = state.key_map();

    [
        switched_on(LATE_WARP, state.late_warp()),
        (warps && state.late_warp_ahead() > 0)
            .then(|| fraction(LATE_WARP_AHEAD, state.late_warp_ahead())),
        reflex_value(state.reflex()).map(|value| (REFLEX, value.to_owned())),
        number(REFLEX_FPS, state.reflex_fps(), 0).filter(|_| uses_reflex),
        number(TICK_FPS, state.tick_fps(), 0),
        redraws.then(|| (MOUSE_SMOOTH, state.mouse_smooth().to_string())),
        (has_limit && !state.tick_on_input()).then(|| (TICK_ON_INPUT, "0".to_owned())),
        (has_limit && !state.tick_on_server()).then(|| (TICK_ON_SERVER, "0".to_owned())),
        strength(SMOOTH_EDGES, state.smooth_edges()),
        strength(CORNER_SHADOWS, state.corner_shadows()),
        strength(LAMP_SHADOWS, state.lamp_shadows()),
        strength(SUN_SHADOWS, state.sun_shadows()),
        strength(SHINE, state.shine()),
        strength(LAMP_GLOW, state.lamp_glow()),
        folder(DLSS, dlss),
        switched_on(SMOOTH_MOTION, state.smooth_motion()),
        (state.render_scale() < FULL_RENDER_SCALE)
            .then(|| fraction(RENDER_SCALE, state.render_scale())),
        upscaler_value(state.upscaler()).map(|value| (UPSCALER, value.to_owned())),
        number(BACKGROUND_FPS, state.background_fps(), 0),
        main_thread_core_value(main_thread_core).map(|value| (MAIN_THREAD_CORE, value.to_owned())),
        (reserves_a_core && is_cpu_list(&spare_cpus)).then_some((SPARE_CPUS, spare_cpus)),
        number(LOCK_SPINS, state.lock_spins(), DEFAULT_LOCK_SPINS),
        switched_on(HUGE_PAGES, state.huge_pages()),
        switched_on(DEAD_FLAGS, state.dead_flags()),
        switched_on(CONFINE_POINTER, state.confine_pointer()),
        switched_on(PIN_PERFORMANCE_CORES, state.pin_performance_cores()),
        switched_on(MEMORY_SCOUT, reserves_a_core && state.memory_scout()),
        (!audio_input.is_empty()).then_some((AUDIO_INPUT, audio_input)),
        is_key_map(&key_map).then_some((KEY_MAP, key_map)),
        switched_on(HEALTH_LOG, state.health_log()),
        switched_on(RAY_TRACING, rays == Rays::Shadows),
        strength(OVERDRIVE, state.ray_light()).filter(|_| rays == Rays::Light),
        (rays == Rays::Paths && LIGHT_BOUNCES.contains(&state.light_bounces()))
            .then(|| (PATH_TRACING, state.light_bounces().to_string())),
        switched_on(FRAME_GENERATION, state.frame_generation()),
        number(AUTO_QUALITY, state.auto_quality(), 0),
        (WORLD_SCALES.contains(&state.world_scale()) && state.world_scale() < *WORLD_SCALES.end())
            .then(|| fraction(WORLD_SCALE, state.world_scale())),
        switched_on(POTATO, state.least_graphics()),
        above_first(SHADOW_EVERY, state.shadow_every(), REDRAWN_EVERY),
        above_first(REFLECTION_EVERY, state.reflection_every(), REDRAWN_EVERY),
        strength(MOTION_BLUR, state.motion_blur()),
        strength(SHADOW_SHARPNESS, state.shadow_sharpness()),
        above_first(CLOUD_DETAIL, state.cloud_detail(), CLOUD_DETAILS),
        number(HDR, state.hdr_peak(), 0).filter(|_| HDR_PEAKS.contains(&state.hdr_peak())),
        folder(MATERIALS, state.materials_directory()),
        folder(PHOTO, state.photo_directory()),
        folder(DLSS5, state.dlss5_directory()).filter(|_| has_dlss),
        (redraws && is_eye_distance(&stereo)).then_some((STEREO, stereo)),
        switched_on(GPU_OVERLAY, state.gpu_overlay()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub fn is_eye_distance(text: &str) -> bool {
    let distance = text.trim().parse();
    distance.is_ok_and(|distance| EYE_DISTANCES.contains(&distance))
}

pub fn is_cpu_list(text: &str) -> bool {
    !text.trim().is_empty()
        && text.trim().split(',').all(|part| {
            let (first, last) = part.split_once('-').unwrap_or((part, part));
            matches!((first.parse::<u16>(), last.parse::<u16>()), (Ok(first), Ok(last)) if first <= last)
        })
}

pub fn is_key_map(text: &str) -> bool {
    let mut mapped = Vec::new();
    let every_pair_is_valid = text
        .split(',')
        .map(str::trim)
        .filter(|pair| !pair.is_empty())
        .all(|pair| {
            let inputs = pair
                .split_once(':')
                .and_then(|(from, to)| mappable_input(from).zip(mappable_input(to)));
            let Some((from, _)) = inputs else {
                return false;
            };
            let is_new = !mapped.contains(&from);
            mapped.push(from);
            is_new
        });
    every_pair_is_valid && !mapped.is_empty()
}

fn mappable_input(text: &str) -> Option<(&'static str, u32)> {
    let text = text.trim();
    let (kind, code) = if let Some(button) = text.strip_prefix("mouse") {
        ("mouse", button)
    } else if let Some(input) = text.strip_prefix("pad") {
        ("pad", input)
    } else {
        ("key", text)
    };
    let code = code.parse::<u32>().ok()?;
    let exists = match kind {
        "mouse" => MOUSE_BUTTONS.contains(&code),
        "pad" => PAD_BUTTONS.contains(&code) || PAD_AXIS_HALVES.contains(&code),
        _ => KEY_SCANCODES.contains(&code) && code != CAPS_LOCK_SCANCODE,
    };
    exists.then_some((kind, code))
}

pub fn overriding_value(variables: &EnvironmentVariables, name: &str) -> Option<String> {
    variables
        .enabled()
        .filter(|variable| variable.name == name)
        .last()
        .map(|variable| variable.value.clone())
}

pub fn as_the_game_gets_them(state: &AppState) -> AppState {
    let settings = state.detached_copy();
    for variable in state.environment_variables().enabled() {
        adopt(&settings, &variable.name, &variable.value);
    }
    settings
}

pub fn count_fixed_by_variables(variables: &EnvironmentVariables, names: &[&str]) -> usize {
    names
        .iter()
        .filter(|name| overriding_value(variables, name).is_some())
        .count()
}

pub const GRAPHICS_VARIABLES: [&str; 25] = [
    SMOOTH_EDGES,
    CORNER_SHADOWS,
    LAMP_SHADOWS,
    SUN_SHADOWS,
    SHINE,
    LAMP_GLOW,
    DLSS,
    SMOOTH_MOTION,
    RENDER_SCALE,
    UPSCALER,
    RAY_TRACING,
    OVERDRIVE,
    PATH_TRACING,
    AUTO_QUALITY,
    WORLD_SCALE,
    POTATO,
    SHADOW_EVERY,
    REFLECTION_EVERY,
    MOTION_BLUR,
    SHADOW_SHARPNESS,
    CLOUD_DETAIL,
    HDR,
    MATERIALS,
    PHOTO,
    DLSS5,
];
pub const LOADOUT_VARIABLES: [&str; 30] = [
    SMOOTH_EDGES,
    CORNER_SHADOWS,
    LAMP_SHADOWS,
    SUN_SHADOWS,
    SHINE,
    LAMP_GLOW,
    SMOOTH_MOTION,
    RENDER_SCALE,
    UPSCALER,
    LATE_WARP,
    LATE_WARP_AHEAD,
    REFLEX,
    REFLEX_FPS,
    TICK_FPS,
    MOUSE_SMOOTH,
    TICK_ON_INPUT,
    TICK_ON_SERVER,
    BACKGROUND_FPS,
    FRAME_GENERATION,
    RAY_TRACING,
    OVERDRIVE,
    PATH_TRACING,
    AUTO_QUALITY,
    WORLD_SCALE,
    POTATO,
    SHADOW_EVERY,
    REFLECTION_EVERY,
    MOTION_BLUR,
    SHADOW_SHARPNESS,
    CLOUD_DETAIL,
];
pub const SPEED_VARIABLES: [&str; 17] = [
    LATE_WARP,
    LATE_WARP_AHEAD,
    REFLEX,
    REFLEX_FPS,
    TICK_FPS,
    MOUSE_SMOOTH,
    TICK_ON_INPUT,
    TICK_ON_SERVER,
    BACKGROUND_FPS,
    MAIN_THREAD_CORE,
    SPARE_CPUS,
    LOCK_SPINS,
    HUGE_PAGES,
    DEAD_FLAGS,
    CONFINE_POINTER,
    MEMORY_SCOUT,
    FRAME_GENERATION,
];

pub fn has_movable_variables(variables: &EnvironmentVariables) -> bool {
    let scratch = AppState::default();
    variables
        .enabled()
        .any(|variable| adopt(&scratch, &variable.name, &variable.value))
}

pub fn move_variables_into_settings(state: &AppState) {
    let mut variables = state.environment_variables();
    let mut names: Vec<String> = variables
        .enabled()
        .map(|variable| variable.name.clone())
        .collect();
    names.sort();
    names.dedup();
    for name in names {
        let Some(value) = overriding_value(&variables, &name) else {
            continue;
        };
        if adopt(state, &name, &value) {
            for variable in variables.0.iter_mut().filter(|it| it.name == name) {
                variable.enabled = false;
            }
        }
    }
    state.set_environment_variables(variables);
}

pub fn adopt(state: &AppState, name: &str, value: &str) -> bool {
    adopted(state, name, value.trim()).is_some()
}

fn adopted(state: &AppState, name: &str, value: &str) -> Option<()> {
    let is_on = value == "1";
    let number = || value.parse::<u32>().ok();
    let strength = || percent_of(value).map(|percent| percent.min(*EFFECT_STRENGTHS.end()));
    let number_in =
        |range: std::ops::RangeInclusive<u32>| number().filter(|number| range.contains(number));
    let frame_rate = || number().filter(|&rate| rate <= HIGHEST_FRAME_RATE);
    match name {
        LATE_WARP => state.set_late_warp(is_on),
        LATE_WARP_AHEAD => state.set_late_warp_ahead(
            percent_of(value).filter(|ahead| LATE_WARP_AHEADS.contains(ahead))?,
        ),
        REFLEX => state.set_reflex(match value {
            "0" | "" | "off" => Reflex::Off,
            "boost" => Reflex::Boost,
            _ => Reflex::On,
        }),
        REFLEX_FPS => state.set_reflex_fps(frame_rate()?),
        TICK_FPS => state.set_tick_fps(frame_rate()?),
        MOUSE_SMOOTH => {
            state.set_mouse_smooth(number().filter(|smooth| MOUSE_SMOOTHINGS.contains(smooth))?);
        }
        TICK_ON_INPUT => state.set_tick_on_input(value != "0"),
        TICK_ON_SERVER => state.set_tick_on_server(value != "0"),
        SMOOTH_EDGES => state.set_smooth_edges(strength()?),
        CORNER_SHADOWS => state.set_corner_shadows(strength()?),
        LAMP_SHADOWS => state.set_lamp_shadows(strength()?),
        SUN_SHADOWS => state.set_sun_shadows(strength()?),
        SHINE => state.set_shine(strength()?),
        LAMP_GLOW => state.set_lamp_glow(strength()?),
        DLSS => state.set_dlss_directory(if value == "0" { "" } else { value }),
        SMOOTH_MOTION => state.set_smooth_motion(is_on),
        RENDER_SCALE => {
            state
                .set_render_scale(percent_of(value).filter(|scale| RENDER_SCALES.contains(scale))?);
        }
        UPSCALER => state.set_upscaler(match value {
            "sgsr-ed" => Upscaler::Sgsr,
            "ravu-ar" => Upscaler::Ravu,
            _ => Upscaler::Default,
        }),
        BACKGROUND_FPS => state.set_background_fps(frame_rate()?),
        MAIN_THREAD_CORE => state.set_main_thread_core(match value {
            "1" => MainThreadCore::Reserved,
            "auto" => MainThreadCore::Automatic,
            _ => MainThreadCore::Shared,
        }),
        SPARE_CPUS if is_cpu_list(value) => state.set_spare_cpus(value),
        LOCK_SPINS => state.set_lock_spins(number()?),
        HUGE_PAGES => state.set_huge_pages(is_on),
        DEAD_FLAGS => state.set_dead_flags(matches!(
            value.to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )),
        CONFINE_POINTER => state.set_confine_pointer(value != "0"),
        PIN_PERFORMANCE_CORES => state.set_pin_performance_cores(value != "0"),
        MEMORY_SCOUT => state.set_memory_scout(is_on),
        AUDIO_INPUT => state.set_audio_input(value),
        KEY_MAP if is_key_map(value) => state.set_key_map(value),
        HEALTH_LOG => state.set_health_log(is_on),
        RAY_TRACING => switch_rays(state, Rays::Shadows, is_on),
        OVERDRIVE => {
            let light = strength()?;
            if light > 0 {
                state.set_ray_light(Some(light).filter(|light| RAY_LIGHTS.contains(light))?);
            }
            switch_rays(state, Rays::Light, light > 0);
        }
        PATH_TRACING => {
            let bounces = number()?.min(*LIGHT_BOUNCES.end());
            if bounces > 0 {
                state.set_light_bounces(bounces);
            }
            switch_rays(state, Rays::Paths, bounces > 0);
        }
        FRAME_GENERATION => state.set_frame_generation(is_on),
        AUTO_QUALITY => state.set_auto_quality(frame_rate()?),
        WORLD_SCALE => state
            .set_world_scale(percent_of(value)?.clamp(*WORLD_SCALES.start(), *WORLD_SCALES.end())),
        POTATO => state.set_least_graphics(is_on),
        SHADOW_EVERY => state.set_shadow_every(number_in(REDRAWN_EVERY)?),
        REFLECTION_EVERY => state.set_reflection_every(number_in(REDRAWN_EVERY)?),
        MOTION_BLUR => state.set_motion_blur(strength()?),
        SHADOW_SHARPNESS => state.set_shadow_sharpness(strength()?),
        CLOUD_DETAIL => state.set_cloud_detail(number_in(CLOUD_DETAILS)?),
        HDR if value == "0" => state.set_hdr_peak(0u32),
        HDR => state.set_hdr_peak(number_in(HDR_PEAKS)?),
        MATERIALS => state.set_materials_directory(value),
        PHOTO => state.set_photo_directory(value),
        DLSS5 => state.set_dlss5_directory(value),
        STEREO if is_eye_distance(value) => state.set_stereo(value),
        GPU_OVERLAY => state.set_gpu_overlay(is_on),
        _ => return None,
    }
    Some(())
}

fn switch_rays(state: &AppState, kind: Rays, is_on: bool) {
    if is_on {
        state.set_rays(state.rays().max(kind));
    } else if state.rays() == kind {
        state.set_rays(Rays::Off);
    }
}

fn percent_of(fraction: &str) -> Option<u32> {
    let percent = fraction.parse::<f64>().ok()? * 100.0;
    let whole = percent.round();
    ((percent - whole).abs() < 1e-6 && (0.0..=1000.0).contains(&whole)).then_some(whole as u32)
}

fn reflex_value(reflex: Reflex) -> Option<&'static str> {
    match reflex {
        Reflex::Automatic => None,
        Reflex::Off => Some("0"),
        Reflex::On => Some("1"),
        Reflex::Boost => Some("boost"),
    }
}

fn main_thread_core_value(core: MainThreadCore) -> Option<&'static str> {
    match core {
        MainThreadCore::Shared => None,
        MainThreadCore::Reserved => Some("1"),
        MainThreadCore::Automatic => Some("auto"),
    }
}

fn upscaler_value(upscaler: Upscaler) -> Option<&'static str> {
    match upscaler {
        Upscaler::Default => None,
        Upscaler::Sgsr => Some("sgsr-ed"),
        Upscaler::Ravu => Some("ravu-ar"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{AppState, DEFAULT_MOUSE_SMOOTHING, EnvironmentVariable};

    fn untouched() -> AppState {
        let state = AppState::default();
        state.set_mouse_smooth(DEFAULT_MOUSE_SMOOTHING);
        state.set_tick_on_input(true);
        state.set_tick_on_server(true);
        state.set_render_scale(FULL_RENDER_SCALE);
        state.set_lock_spins(DEFAULT_LOCK_SPINS);
        state
    }

    fn with_variables(state: &AppState, variables: &[(&str, &str)]) {
        state.set_environment_variables(EnvironmentVariables(
            variables
                .iter()
                .map(|(name, value)| EnvironmentVariable {
                    name: (*name).to_owned(),
                    value: (*value).to_owned(),
                    enabled: true,
                })
                .collect(),
        ));
    }

    #[test]
    fn nothing_is_sent_until_something_is_changed() {
        assert_eq!(environment(&untouched()), []);
    }

    #[test]
    fn every_variable_moves_into_settings_without_changing_what_is_sent() {
        let variables = [
            (LATE_WARP, "1"),
            (LATE_WARP_AHEAD, "1.5"),
            (REFLEX, "boost"),
            (REFLEX_FPS, "240"),
            (TICK_FPS, "60"),
            (MOUSE_SMOOTH, "4"),
            (TICK_ON_INPUT, "0"),
            (TICK_ON_SERVER, "0"),
            (SMOOTH_EDGES, "1"),
            (CORNER_SHADOWS, "0.9"),
            (LAMP_SHADOWS, "0.7"),
            (SUN_SHADOWS, "0.5"),
            (SHINE, "0.3"),
            (LAMP_GLOW, "0.1"),
            (DLSS, "/opt/dlss"),
            (SMOOTH_MOTION, "1"),
            (RENDER_SCALE, "0.75"),
            (UPSCALER, "ravu-ar"),
            (BACKGROUND_FPS, "30"),
            (MAIN_THREAD_CORE, "auto"),
            (SPARE_CPUS, "8-15,24-31"),
            (LOCK_SPINS, "10000"),
            (HUGE_PAGES, "1"),
            (DEAD_FLAGS, "1"),
            (CONFINE_POINTER, "1"),
            (PIN_PERFORMANCE_CORES, "1"),
            (MEMORY_SCOUT, "1"),
            (AUDIO_INPUT, "Yeti"),
            (KEY_MAP, "8:9,mouse4:44"),
            (HEALTH_LOG, "1"),
            (PATH_TRACING, "3"),
            (FRAME_GENERATION, "1"),
            (AUTO_QUALITY, "144"),
            (WORLD_SCALE, "0.65"),
            (POTATO, "1"),
            (SHADOW_EVERY, "4"),
            (REFLECTION_EVERY, "60"),
            (MOTION_BLUR, "0.5"),
            (SHADOW_SHARPNESS, "1"),
            (CLOUD_DETAIL, "8"),
            (HDR, "1000"),
            (MATERIALS, "/opt/materials"),
            (PHOTO, "/home/me/photos"),
            (DLSS5, "/opt/dlss5"),
            (STEREO, "0.2"),
            (GPU_OVERLAY, "1"),
        ];
        let state = untouched();
        with_variables(&state, &variables);
        assert!(has_movable_variables(&state.environment_variables()));
        move_variables_into_settings(&state);

        assert_eq!(state.environment_variables().enabled().count(), 0);
        assert_eq!(
            environment(&state),
            variables.map(|(name, value)| (name, value.to_owned()))
        );
    }

    #[test]
    fn the_last_of_several_variables_decides_and_all_are_moved() {
        let state = untouched();
        with_variables(&state, &[(SHINE, "1.5"), (SHINE, "0.6")]);
        assert_eq!(as_the_game_gets_them(&state).shine(), 60);
        move_variables_into_settings(&state);
        assert_eq!(state.shine(), 60);
        assert_eq!(state.environment_variables().enabled().count(), 0);

        with_variables(&state, &[(SHINE, "1.5")]);
        assert_eq!(as_the_game_gets_them(&state).shine(), 100);
    }

    #[test]
    fn the_strongest_ray_variable_decides_and_only_it_is_sent_afterwards() {
        for (variables, rays, sent) in [
            (vec![(RAY_TRACING, "1")], Rays::Shadows, (RAY_TRACING, "1")),
            (
                vec![(RAY_TRACING, "1"), (OVERDRIVE, "0.6")],
                Rays::Light,
                (OVERDRIVE, "0.6"),
            ),
            (
                vec![(PATH_TRACING, "20"), (OVERDRIVE, "0"), (RAY_TRACING, "1")],
                Rays::Paths,
                (PATH_TRACING, "8"),
            ),
        ] {
            let state = untouched();
            with_variables(&state, &variables);
            assert_eq!(as_the_game_gets_them(&state).rays(), rays);
            move_variables_into_settings(&state);
            assert_eq!(state.rays(), rays);
            assert_eq!(environment(&state), [(sent.0, sent.1.to_owned())]);
        }

        let state = untouched();
        state.set_rays(Rays::Shadows);
        with_variables(&state, &[(RAY_TRACING, "0")]);
        assert_eq!(as_the_game_gets_them(&state).rays(), Rays::Off);
    }

    #[test]
    fn a_reflex_cap_is_sent_when_a_variable_turns_reflex_on() {
        let state = untouched();
        state.set_reflex(Reflex::Off);
        state.set_reflex_fps(120u32);
        with_variables(&state, &[(REFLEX, "1")]);
        assert!(environment(&state).contains(&(REFLEX_FPS, "120".to_owned())));
    }

    #[test]
    fn variables_the_settings_cannot_hold_stay_variables() {
        let state = untouched();
        with_variables(
            &state,
            &[
                (LATE_WARP_AHEAD, "1.2345"),
                (SHINE, "0.125"),
                (BACKGROUND_FPS, "5.5"),
                (KEY_MAP, "e:f"),
                (SPARE_CPUS, "15-8"),
                (HDR, "100"),
                (STEREO, "9"),
                (OVERDRIVE, "0.05"),
                (SHADOW_EVERY, "61"),
                ("ROSEMARY_CONTROL_SOCKET", "1"),
            ],
        );
        assert!(!has_movable_variables(&state.environment_variables()));
        move_variables_into_settings(&state);
        assert_eq!(state.environment_variables().enabled().count(), 10);
        assert_eq!(environment(&state), []);
    }

    #[test]
    fn settings_that_need_another_one_wait_for_it() {
        let state = untouched();
        state.set_late_warp_ahead(100u32);
        state.set_mouse_smooth(2u32);
        state.set_spare_cpus("8-15");
        state.set_memory_scout(true);
        state.set_tick_on_server(false);
        state.set_dlss5_directory("/opt/dlss5");
        state.set_stereo("0.2");
        state.set_hdr_peak(100u32);
        state.set_reflex(Reflex::Off);
        state.set_reflex_fps(120u32);
        assert_eq!(environment(&state), [(REFLEX, "0".to_owned())]);
    }

    #[test]
    fn filled_in_frames_use_the_mouse_but_not_what_needs_a_limit() {
        let state = untouched();
        state.set_frame_generation(true);
        state.set_tick_on_input(false);
        state.set_tick_on_server(false);
        assert_eq!(
            environment(&state),
            [
                (MOUSE_SMOOTH, "3".to_owned()),
                (FRAME_GENERATION, "1".to_owned())
            ]
        );
    }

    #[test]
    fn a_setting_is_sent_when_a_variable_turns_on_the_one_it_needs() {
        let state = untouched();
        with_variables(&state, &[(TICK_FPS, "59.94"), (MAIN_THREAD_CORE, "1")]);
        state.set_spare_cpus("8-15");
        assert_eq!(
            environment(&state),
            [
                (MOUSE_SMOOTH, "3".to_owned()),
                (SPARE_CPUS, "8-15".to_owned())
            ]
        );
    }

    #[test]
    fn a_key_map_is_valid_only_when_rosemary_accepts_it() {
        for good in ["8:9, 9:8", "mouse4:44,8:mouse1,pad0:pad1,pad43:8"] {
            assert!(is_key_map(good), "{good}");
        }
        for bad in [
            "",
            "8",
            "8:9,8:10",
            "8:224",
            "225:8",
            "57:8",
            "e:f",
            "mouse0:8",
            "mouse33:8",
            "pad26:8",
            "pad44:8",
        ] {
            assert!(!is_key_map(bad), "{bad}");
        }
    }
}
