use crate::state::{
    AppState, DEFAULT_LOCK_SPINS, DEFAULT_MOUSE_SMOOTHING, EnvironmentVariables, FULL_RENDER_SCALE,
    LATE_WARP_AHEADS, MOUSE_SMOOTHINGS, MainThreadCore, RENDER_SCALES, Reflex, Upscaler,
};

pub const LATE_WARP: &str = "ROSEMARY_LATE_WARP";
pub const LATE_WARP_AHEAD: &str = "ROSEMARY_LATE_WARP_AHEAD";
pub const REFLEX: &str = "ROSEMARY_REFLEX";
pub const REFLEX_FPS: &str = "ROSEMARY_REFLEX_FPS";
pub const TICK_FPS: &str = "ROSEMARY_TICK_FPS";
pub const MOUSE_SMOOTH: &str = "ROSEMARY_MOUSE_SMOOTH";
pub const TICK_ON_INPUT: &str = "ROSEMARY_TICK_ON_INPUT";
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

pub fn environment(state: &AppState) -> Vec<(&'static str, String)> {
    let switched_on = |name, on: bool| on.then(|| (name, "1".to_owned()));
    let number = |name, value: u32, unset: u32| (value != unset).then(|| (name, value.to_string()));
    let fraction = |name, percent: u32| (name, (f64::from(percent) / 100.0).to_string());

    let warps = state.late_warp();
    let redraws = state.tick_fps() > 0;
    let main_thread_core = state.main_thread_core();
    let spare_cpus = state.spare_cpus();
    let dlss = state.dlss_directory();

    [
        switched_on(LATE_WARP, warps),
        (warps && state.late_warp_ahead() > 0)
            .then(|| fraction(LATE_WARP_AHEAD, state.late_warp_ahead())),
        reflex_value(state.reflex()).map(|value| (REFLEX, value.to_owned())),
        number(REFLEX_FPS, state.reflex_fps(), 0).filter(|_| state.reflex() != Reflex::Off),
        number(TICK_FPS, state.tick_fps(), 0),
        number(MOUSE_SMOOTH, state.mouse_smooth(), DEFAULT_MOUSE_SMOOTHING).filter(|_| redraws),
        (redraws && !state.tick_on_input()).then(|| (TICK_ON_INPUT, "0".to_owned())),
        (!dlss.is_empty()).then_some((DLSS, dlss)),
        switched_on(SMOOTH_MOTION, state.smooth_motion()),
        (state.render_scale() < FULL_RENDER_SCALE)
            .then(|| fraction(RENDER_SCALE, state.render_scale())),
        upscaler_value(state.upscaler()).map(|value| (UPSCALER, value.to_owned())),
        number(BACKGROUND_FPS, state.background_fps(), 0),
        main_thread_core_value(main_thread_core).map(|value| (MAIN_THREAD_CORE, value.to_owned())),
        (main_thread_core != MainThreadCore::Shared && is_cpu_list(&spare_cpus))
            .then_some((SPARE_CPUS, spare_cpus)),
        number(LOCK_SPINS, state.lock_spins(), DEFAULT_LOCK_SPINS),
        switched_on(HUGE_PAGES, state.huge_pages()),
        switched_on(DEAD_FLAGS, state.dead_flags()),
        switched_on(CONFINE_POINTER, state.confine_pointer()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub fn is_cpu_list(text: &str) -> bool {
    !text.trim().is_empty()
        && text.trim().split(',').all(|part| {
            let (first, last) = part.split_once('-').unwrap_or((part, part));
            matches!((first.parse::<u16>(), last.parse::<u16>()), (Ok(first), Ok(last)) if first <= last)
        })
}

pub fn overriding_value(variables: &EnvironmentVariables, name: &str) -> Option<String> {
    variables
        .enabled()
        .filter(|variable| variable.name == name)
        .last()
        .map(|variable| variable.value.clone())
}

pub fn has_movable_variables(variables: &EnvironmentVariables) -> bool {
    let scratch = AppState::default();
    variables
        .enabled()
        .any(|variable| adopt(&scratch, &variable.name, &variable.value))
}

pub fn move_variables_into_settings(state: &AppState) {
    let mut variables = state.environment_variables();
    for variable in &mut variables.0 {
        if variable.enabled && adopt(state, &variable.name, &variable.value) {
            variable.enabled = false;
        }
    }
    state.set_environment_variables(variables);
}

fn adopt(state: &AppState, name: &str, value: &str) -> bool {
    adopted(state, name, value.trim()).is_some()
}

fn adopted(state: &AppState, name: &str, value: &str) -> Option<()> {
    let is_on = value == "1";
    let number = || value.parse::<u32>().ok();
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
        REFLEX_FPS => state.set_reflex_fps(number()?),
        TICK_FPS => state.set_tick_fps(number()?),
        MOUSE_SMOOTH => {
            state.set_mouse_smooth(number().filter(|smooth| MOUSE_SMOOTHINGS.contains(smooth))?);
        }
        TICK_ON_INPUT => state.set_tick_on_input(value != "0"),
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
        BACKGROUND_FPS => state.set_background_fps(number()?),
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
        _ => return None,
    }
    Some(())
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
    use crate::state::{AppState, EnvironmentVariable};

    fn untouched() -> AppState {
        let state = AppState::default();
        state.set_mouse_smooth(DEFAULT_MOUSE_SMOOTHING);
        state.set_tick_on_input(true);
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
    fn variables_the_settings_cannot_hold_stay_variables() {
        let state = untouched();
        with_variables(
            &state,
            &[
                (LATE_WARP_AHEAD, "1.2345"),
                (TICK_FPS, "59.94"),
                (SPARE_CPUS, "15-8"),
                ("ROSEMARY_CONTROL_SOCKET", "1"),
            ],
        );
        assert!(!has_movable_variables(&state.environment_variables()));
        move_variables_into_settings(&state);
        assert_eq!(state.environment_variables().enabled().count(), 4);
        assert_eq!(environment(&state), []);
    }

    #[test]
    fn settings_that_need_another_one_wait_for_it() {
        let state = untouched();
        state.set_late_warp_ahead(100u32);
        state.set_mouse_smooth(2u32);
        state.set_spare_cpus("8-15");
        state.set_reflex(Reflex::Off);
        state.set_reflex_fps(120u32);
        assert_eq!(environment(&state), [(REFLEX, "0".to_owned())]);
    }
}
