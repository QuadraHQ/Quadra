use super::rows::Page;
use crate::backend;
use crate::i18n::tr;
use crate::pages::settings::fast_flag_allowlist::is_listed;
use crate::state::{AppState, EnvironmentVariable, EnvironmentVariables, FastFlagValue, FastFlags};
use gtk::prelude::*;
use std::fs;
use std::path::Path;

pub const EXPORT_FILE_NAME: &str = "ClientAppSettings.json";

impl Page {
    pub const ALL: [Page; 4] = [
        Self::PlayerEnvironment,
        Self::StudioEnvironment,
        Self::PlayerFlags,
        Self::StudioFlags,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::PlayerEnvironment => "environment",
            Self::StudioEnvironment => "studio-environment",
            Self::PlayerFlags => "flags",
            Self::StudioFlags => "studio-flags",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::PlayerEnvironment => tr!("environment variables"),
            Self::StudioEnvironment => tr!("studio environment variables"),
            Self::PlayerFlags => tr!("custom fastflags"),
            Self::StudioFlags => tr!("studio custom fastflags"),
        }
    }

    pub fn is_environment(self) -> bool {
        matches!(self, Self::PlayerEnvironment | Self::StudioEnvironment)
    }

    fn property(self) -> &'static str {
        match self {
            Self::PlayerEnvironment => "environment-variables",
            Self::StudioEnvironment => "studio-environment-variables",
            Self::PlayerFlags => "fast-flags",
            Self::StudioFlags => "studio-fast-flags",
        }
    }

    pub fn item_prompt(self) -> &'static str {
        tr!("name=value")
    }

    fn hides_allowlisted_flags(self) -> bool {
        self == Self::PlayerFlags
    }
}

pub fn split_assignment(text: &str) -> (&str, &str) {
    let (name, value) = text.split_once('=').unwrap_or((text, ""));
    (name.trim(), value)
}

pub fn environment_with_added(
    variables: EnvironmentVariables,
    text: &str,
) -> Result<EnvironmentVariables, String> {
    let (name, value) = split_assignment(text);
    if name.is_empty() {
        return Err(tr!("a variable needs a name").to_owned());
    }
    let mut variables = variables;
    variables.0.push(EnvironmentVariable {
        name: name.to_owned(),
        value: value.to_owned(),
        enabled: true,
    });
    Ok(variables)
}

pub fn environment_with_edited(
    mut variables: EnvironmentVariables,
    index: usize,
    text: &str,
) -> Result<EnvironmentVariables, String> {
    let (name, value) = split_assignment(text);
    if name.is_empty() {
        return Err(tr!("a variable needs a name").to_owned());
    }
    let variable = variables
        .0
        .get_mut(index)
        .ok_or_else(|| tr!("that variable is gone").to_owned())?;
    variable.name = name.to_owned();
    variable.value = value.to_owned();
    Ok(variables)
}

pub fn environment_without(
    mut variables: EnvironmentVariables,
    index: usize,
) -> EnvironmentVariables {
    if index < variables.0.len() {
        variables.0.remove(index);
    }
    variables
}

pub fn environment_toggled(
    mut variables: EnvironmentVariables,
    index: usize,
) -> EnvironmentVariables {
    if let Some(variable) = variables.0.get_mut(index) {
        variable.enabled = !variable.enabled;
    }
    variables
}

pub fn flags_with(
    flags: FastFlags,
    replacing: Option<&str>,
    text: &str,
) -> Result<FastFlags, String> {
    let (name, value) = split_assignment(text);
    if name.is_empty() {
        return Err(tr!("a flag needs a name").to_owned());
    }
    let flags = match replacing {
        Some(old) if old != name => flags.with(old, None),
        _ => flags,
    };
    Ok(flags.with(name, Some(FastFlagValue::parse(value))))
}

pub fn flags_with_toggled(flags: FastFlags, name: &str) -> FastFlags {
    match flags.get(name) {
        Some(FastFlagValue::Toggle(value)) => flags.with(name, Some(FastFlagValue::Toggle(!value))),
        _ => flags,
    }
}

pub struct Entry {
    pub key: String,
    pub text: String,
    pub editable_text: String,
}

pub fn entries(state: &AppState, page: Page) -> Vec<Entry> {
    if page.is_environment() {
        return state
            .property::<EnvironmentVariables>(page.property())
            .0
            .iter()
            .map(|variable| {
                let assignment = format!("{}={}", variable.name, variable.value);
                let mark = if variable.enabled { "[x]" } else { "[ ]" };
                Entry {
                    key: variable.name.clone(),
                    text: format!("{mark} {assignment}"),
                    editable_text: assignment,
                }
            })
            .collect();
    }
    state
        .property::<FastFlags>(page.property())
        .0
        .iter()
        .filter(|(name, _)| !(page.hides_allowlisted_flags() && is_listed(name)))
        .map(|(name, value)| {
            let assignment = format!("{name}={}", value.as_text());
            let ignored = page.hides_allowlisted_flags() && backend::flag_is_ignored(name);
            Entry {
                key: name.clone(),
                text: if ignored {
                    tr!(
                        "{assignment}   (roblox ignores this flag)",
                        assignment = assignment
                    )
                } else {
                    assignment.clone()
                },
                editable_text: assignment,
            }
        })
        .collect()
}

pub fn add(state: &AppState, page: Page, text: &str) -> Result<(), String> {
    if page.is_environment() {
        let variables = state.property::<EnvironmentVariables>(page.property());
        state.set_property(page.property(), environment_with_added(variables, text)?);
    } else {
        let flags = state.property::<FastFlags>(page.property());
        state.set_property(page.property(), flags_with(flags, None, text)?);
    }
    Ok(())
}

pub fn edit(
    state: &AppState,
    page: Page,
    index: usize,
    key: &str,
    text: &str,
) -> Result<(), String> {
    if page.is_environment() {
        let variables = state.property::<EnvironmentVariables>(page.property());
        state.set_property(
            page.property(),
            environment_with_edited(variables, index, text)?,
        );
    } else {
        let flags = state.property::<FastFlags>(page.property());
        state.set_property(page.property(), flags_with(flags, Some(key), text)?);
    }
    Ok(())
}

pub fn remove(state: &AppState, page: Page, index: usize, key: &str) {
    if page.is_environment() {
        let variables = state.property::<EnvironmentVariables>(page.property());
        state.set_property(page.property(), environment_without(variables, index));
    } else {
        let flags = state.property::<FastFlags>(page.property());
        state.set_property(page.property(), flags.with(key, None));
    }
}

pub fn toggle(state: &AppState, page: Page, index: usize, key: &str) {
    if page.is_environment() {
        let variables = state.property::<EnvironmentVariables>(page.property());
        state.set_property(page.property(), environment_toggled(variables, index));
    } else {
        let flags = state.property::<FastFlags>(page.property());
        state.set_property(page.property(), flags_with_toggled(flags, key));
    }
}

pub fn import(state: &AppState, page: Page, path: &str) -> Result<String, String> {
    let json = fs::read_to_string(Path::new(path.trim()))
        .map_err(|error| tr!("couldn't read that file: {error}", error = error))?;
    let flags = state.property::<FastFlags>(page.property());
    let (flags, count) = flags
        .merged_with_json(&json)
        .map_err(|error| tr!("couldn't import the flags: {error}", error = error))?;
    state.set_property(page.property(), flags);
    Ok(tr!("imported {count} flags", count = count))
}

pub fn export(state: &AppState, page: Page, path: &str) -> Result<String, String> {
    let json = state.property::<FastFlags>(page.property()).as_json();
    let path = path.trim();
    fs::write(path, json).map_err(|error| {
        tr!(
            "couldn't save to {path}: {error}",
            path = path,
            error = error
        )
    })?;
    Ok(tr!("saved the flags to {path}", path = path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::glib;

    fn variable(name: &str, value: &str, enabled: bool) -> EnvironmentVariable {
        EnvironmentVariable {
            name: name.to_owned(),
            value: value.to_owned(),
            enabled,
        }
    }

    #[test]
    fn splits_on_the_first_equals_sign_only() {
        assert_eq!(split_assignment(" A = b=c"), ("A", " b=c"));
        assert_eq!(split_assignment("LONE"), ("LONE", ""));
    }

    #[test]
    fn adds_enabled_variables_and_refuses_nameless_ones() {
        let added =
            environment_with_added(EnvironmentVariables::default(), "DXVK_HUD=fps").unwrap();
        assert_eq!(added.0, [variable("DXVK_HUD", "fps", true)]);
        assert!(environment_with_added(added, "=oops").is_err());
    }

    #[test]
    fn editing_keeps_whether_a_variable_is_enabled() {
        let variables = EnvironmentVariables(vec![variable("A", "1", false)]);
        let edited = environment_with_edited(variables, 0, "B=2").unwrap();
        assert_eq!(edited.0, [variable("B", "2", false)]);
        assert!(environment_with_edited(edited, 3, "C=3").is_err());
    }

    #[test]
    fn removes_and_toggles_variables_by_position() {
        let variables =
            EnvironmentVariables(vec![variable("A", "1", true), variable("B", "2", true)]);
        let toggled = environment_toggled(variables, 1);
        assert!(!toggled.0[1].enabled);
        let removed = environment_without(toggled, 0);
        assert_eq!(removed.0, [variable("B", "2", false)]);
        assert_eq!(environment_without(removed.clone(), 9), removed);
    }

    #[test]
    fn flags_are_typed_like_the_gui_does() {
        let flags = flags_with(FastFlags::default(), None, "FFlagA=true").unwrap();
        let flags = flags_with(flags, None, "DFIntB=12").unwrap();
        let flags = flags_with(flags, None, "DFStringC=text").unwrap();
        assert_eq!(flags.get("FFlagA"), Some(FastFlagValue::Toggle(true)));
        assert_eq!(flags.get("DFIntB"), Some(FastFlagValue::Number(12)));
        assert_eq!(
            flags.get("DFStringC"),
            Some(FastFlagValue::Text("text".to_owned()))
        );
        assert!(flags_with(flags, None, " =1").is_err());
    }

    #[test]
    fn renaming_a_flag_removes_the_old_name() {
        let flags = flags_with(FastFlags::default(), None, "Old=1").unwrap();
        let flags = flags_with(flags, Some("Old"), "New=2").unwrap();
        assert_eq!(flags.get("Old"), None);
        assert_eq!(flags.get("New"), Some(FastFlagValue::Number(2)));
    }

    #[test]
    fn only_boolean_flags_toggle() {
        let flags = flags_with(FastFlags::default(), None, "FFlagA=true").unwrap();
        let flags = flags_with(flags, None, "DFIntB=1").unwrap();
        let flags = flags_with_toggled(flags_with_toggled(flags, "FFlagA"), "DFIntB");
        assert_eq!(flags.get("FFlagA"), Some(FastFlagValue::Toggle(false)));
        assert_eq!(flags.get("DFIntB"), Some(FastFlagValue::Number(1)));
    }

    #[test]
    fn the_player_list_leaves_out_flags_with_their_own_rows() {
        let state: AppState = glib::Object::new();
        let flags = flags_with(FastFlags::default(), None, "FIntDebugForceMSAASamples=4").unwrap();
        let flags = flags_with(flags, None, "FFlagMine=true").unwrap();
        state.set_property("fast-flags", flags.clone());
        state.set_property("studio-fast-flags", flags);

        let player: Vec<String> = entries(&state, Page::PlayerFlags)
            .into_iter()
            .map(|entry| entry.key)
            .collect();
        assert_eq!(player, ["FFlagMine"]);
        assert_eq!(entries(&state, Page::StudioFlags).len(), 2);
    }

    #[test]
    fn environment_entries_show_whether_they_are_enabled() {
        let state: AppState = glib::Object::new();
        state.set_property(
            "environment-variables",
            EnvironmentVariables(vec![variable("A", "1", true), variable("B", "2", false)]),
        );
        let shown: Vec<String> = entries(&state, Page::PlayerEnvironment)
            .into_iter()
            .map(|entry| entry.text)
            .collect();
        assert_eq!(shown, ["[x] A=1", "[ ] B=2"]);
    }

    #[test]
    fn flags_round_trip_through_a_json_file() {
        let directory =
            std::env::temp_dir().join(format!("quadra-tui-flags-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join(EXPORT_FILE_NAME);

        let state: AppState = glib::Object::new();
        add(&state, Page::StudioFlags, "FFlagA=true").unwrap();
        export(&state, Page::StudioFlags, file.to_str().unwrap()).unwrap();

        let other: AppState = glib::Object::new();
        import(&other, Page::StudioFlags, file.to_str().unwrap()).unwrap();
        assert_eq!(
            other
                .property::<FastFlags>("studio-fast-flags")
                .get("FFlagA"),
            Some(FastFlagValue::Toggle(true))
        );
        assert!(import(&other, Page::StudioFlags, "/no/such/file.json").is_err());
        fs::remove_dir_all(directory).unwrap();
    }
}
