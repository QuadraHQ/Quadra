mod document;

use super::prefix;
use crate::i18n::tr;
use crate::state::{
    AppState, ROBLOX_FRAME_RATE, RobloxSetting, RobloxSettings, SettingKind, SettingValue,
};
use anyhow::{Context, bail};
use document::Property;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const USERS_INSIDE_PREFIX: &str = "root/Users";
const ROBLOX_INSIDE_USER: &str = "Library/Roblox";
const FILE_NAME_START: &str = "GlobalBasicSettings_";
const FILE_NAME_END: &str = ".xml";
const UNFINISHED_EXTENSION: &str = "xml.partial";

pub fn refresh(state: &AppState) {
    read_from_file(state);
    if let Some(frame_rate) = state.frame_rate_roblox_awaits() {
        state.set_roblox_awaits_fps_limit(false);
        change(state, ROBLOX_FRAME_RATE, SettingValue::Integer(frame_rate));
    }
}

fn read_from_file(state: &AppState) {
    let settings = prefix::location_of(&state.prefix())
        .and_then(|prefix_directory| settings_file(&prefix_directory))
        .map_or(RobloxSettings::NotCreated, |file| load(&file));
    if state.roblox_settings() != settings {
        state.set_roblox_settings(settings);
    }
}

pub fn change(state: &AppState, setting: RobloxSetting, value: SettingValue) {
    let changed = try_change(state, setting, value);
    read_from_file(state);
    if let Err(error) = changed {
        state.notify_roblox_settings();
        state.report_error(&format!("{error:#}"));
    }
}

fn try_change(state: &AppState, setting: RobloxSetting, value: SettingValue) -> anyhow::Result<()> {
    if state.running() {
        bail!(
            "{}",
            tr!("Close Roblox before changing its settings, or it would overwrite them.")
        );
    }
    let file = prefix::location_of(&state.prefix())
        .and_then(|prefix_directory| settings_file(&prefix_directory))
        .context(tr!(
            "Roblox hasn't created its settings file in this prefix yet."
        ))?;
    save(&file, setting, value).with_context(|| {
        tr!(
            "Couldn't change Roblox's settings in {file}",
            file = file.display()
        )
    })
}

fn settings_file(prefix_directory: &Path) -> Option<PathBuf> {
    fs::read_dir(prefix_directory.join(USERS_INSIDE_PREFIX))
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|user| {
            fs::read_dir(user.path().join(ROBLOX_INSIDE_USER))
                .into_iter()
                .flatten()
                .flatten()
        })
        .filter_map(|entry| {
            let version = file_version(entry.file_name().to_str()?)?;
            let metadata = fs::metadata(entry.path()).ok()?;
            let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            metadata
                .is_file()
                .then(|| ((version, modified), entry.path()))
        })
        .max()
        .map(|(_, file)| file)
}

fn file_version(file_name: &str) -> Option<u32> {
    file_name
        .strip_prefix(FILE_NAME_START)?
        .strip_suffix(FILE_NAME_END)?
        .parse()
        .ok()
}

fn load(file: &Path) -> RobloxSettings {
    match fs::read_to_string(file) {
        Ok(xml) => match values_in(&xml) {
            Ok(values) => RobloxSettings::Found(values),
            Err(error) => RobloxSettings::Unreadable(format!("{error:#}")),
        },
        Err(error) if error.kind() == ErrorKind::NotFound => RobloxSettings::NotCreated,
        Err(error) => RobloxSettings::Unreadable(error.to_string()),
    }
}

fn save(file: &Path, setting: RobloxSetting, value: SettingValue) -> anyhow::Result<()> {
    let xml = fs::read_to_string(file)?;
    let changed = with_value(&xml, setting, value)?;
    if changed != xml {
        replace_contents(file, &changed)?;
    }
    Ok(())
}

fn values_in(xml: &str) -> anyhow::Result<BTreeMap<(String, SettingKind), SettingValue>> {
    Ok(document::settings_properties(xml)?
        .into_iter()
        .filter_map(|property| {
            let kind = kind_of(&property)?;
            let value = parse_value(kind, &xml[property.value])?;
            Some(((property.name.to_owned(), kind), value))
        })
        .collect())
}

fn with_value(xml: &str, setting: RobloxSetting, value: SettingValue) -> anyhow::Result<String> {
    let name = setting.name;
    let property = document::settings_properties(xml)?
        .into_iter()
        .find(|property| property.name == name && kind_of(property) == Some(setting.kind))
        .with_context(|| tr!("The file has no {name} setting.", name = name))?;
    let text = value_text(setting.kind, value).with_context(|| {
        tr!(
            "{value} isn't a valid value for {name}.",
            value = format!("{:?}", value),
            name = name
        )
    })?;

    let mut changed = xml.to_owned();
    changed.replace_range(property.value, &text);
    Ok(changed)
}

fn kind_of(property: &Property) -> Option<SettingKind> {
    match (property.kind, property.component) {
        ("bool", None) => Some(SettingKind::Toggle),
        ("int", None) => Some(SettingKind::Integer),
        ("token", None) => Some(SettingKind::Token),
        ("float", None) => Some(SettingKind::Decimal),
        ("Vector2", Some("X")) => Some(SettingKind::VectorX),
        ("Vector2", Some("Y")) => Some(SettingKind::VectorY),
        _ => None,
    }
}

fn parse_value(kind: SettingKind, text: &str) -> Option<SettingValue> {
    let text = text.trim();
    match kind {
        SettingKind::Toggle => text.parse().ok().map(SettingValue::Toggle),
        SettingKind::Integer | SettingKind::Token => text.parse().ok().map(SettingValue::Integer),
        SettingKind::Decimal | SettingKind::VectorX | SettingKind::VectorY => text
            .parse()
            .ok()
            .filter(|number: &f64| number.is_finite())
            .map(SettingValue::Decimal),
    }
}

fn value_text(kind: SettingKind, value: SettingValue) -> Option<String> {
    match (kind, value) {
        (SettingKind::Toggle, SettingValue::Toggle(toggle)) => Some(toggle.to_string()),
        (SettingKind::Integer | SettingKind::Token, SettingValue::Integer(number)) => {
            Some(number.to_string())
        }
        (
            SettingKind::Decimal | SettingKind::VectorX | SettingKind::VectorY,
            SettingValue::Decimal(number),
        ) if number.is_finite() => Some((number as f32).to_string()),
        _ => None,
    }
}

fn replace_contents(file: &Path, contents: &str) -> std::io::Result<()> {
    let target = file.canonicalize()?;
    let unfinished = target.with_extension(UNFINISHED_EXTENSION);
    let written = write_synced(&unfinished, contents, fs::metadata(&target)?.permissions())
        .and_then(|()| fs::rename(&unfinished, &target));
    if written.is_err() {
        let _ = fs::remove_file(&unfinished);
    }
    written
}

fn write_synced(path: &Path, contents: &str, permissions: fs::Permissions) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.set_permissions(permissions)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const FIXTURE: &str = r#"<roblox version="4">
	<External>null</External>
	<Item class="UserGameSettings" referent="MADEUP">
		<Properties>
			<bool name="Fullscreen">false</bool>
			<int name="FramerateCap">75</int>
			<token name="SavedQualityLevel">3</token>
			<float name="MasterVolume">0.300000012</float>
			<float name="MouseSensitivity">INF</float>
			<string name="ReducedMotion">not a bool</string>
			<Vector2 name="MouseSensitivityFirstPerson">
				<X>1</X>
				<Y>2</Y>
			</Vector2>
			<string name="Unmanaged">a &lt;b&gt; &amp; c</string>
		</Properties>
	</Item>
	<SharedStrings></SharedStrings>
</roblox>
"#;

    struct TemporaryPrefix(PathBuf);

    impl TemporaryPrefix {
        fn new(name: &str) -> Self {
            let directory = std::env::temp_dir().join(format!(
                "quadra-roblox-settings-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&directory);
            Self(directory)
        }

        fn add(&self, user: &str, file_name: &str) -> PathBuf {
            let roblox = self
                .0
                .join(USERS_INSIDE_PREFIX)
                .join(user)
                .join(ROBLOX_INSIDE_USER);
            fs::create_dir_all(&roblox).unwrap();
            let file = roblox.join(file_name);
            fs::write(&file, FIXTURE).unwrap();
            file
        }
    }

    impl Drop for TemporaryPrefix {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const FULLSCREEN: RobloxSetting = RobloxSetting::toggle("Fullscreen");
    const FRAME_RATE: RobloxSetting = RobloxSetting::integer("FramerateCap");
    const VOLUME: RobloxSetting = RobloxSetting::decimal("MasterVolume");

    #[test]
    fn reads_the_settings_with_the_types_the_file_gives_them() {
        let settings = RobloxSettings::Found(values_in(FIXTURE).unwrap());

        for (setting, value) in [
            (FULLSCREEN, SettingValue::Toggle(false)),
            (FRAME_RATE, SettingValue::Integer(75)),
            (
                RobloxSetting::token("SavedQualityLevel"),
                SettingValue::Integer(3),
            ),
            (VOLUME, SettingValue::Decimal(0.300000012)),
            (
                RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
                SettingValue::Decimal(2.0),
            ),
        ] {
            assert_eq!(settings.get(setting), Some(value), "{setting:?}");
        }
        for absent in [
            RobloxSetting::decimal("MouseSensitivity"),
            RobloxSetting::integer("SavedQualityLevel"),
            RobloxSetting::toggle("ReducedMotion"),
        ] {
            assert_eq!(settings.get(absent), None, "{absent:?}");
        }
    }

    #[test]
    fn changes_only_the_chosen_value() {
        let changed = with_value(FIXTURE, VOLUME, SettingValue::Decimal(0.7)).unwrap();

        assert_eq!(changed, FIXTURE.replace(">0.300000012<", ">0.7<"));
    }

    #[test]
    fn changes_one_component_of_a_vector() {
        let changed = with_value(
            FIXTURE,
            RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
            SettingValue::Decimal(0.5),
        )
        .unwrap();

        assert_eq!(changed, FIXTURE.replace("<Y>2</Y>", "<Y>0.5</Y>"));
    }

    #[test]
    fn refuses_missing_settings_and_mismatched_values() {
        for (setting, value) in [
            (
                RobloxSetting::toggle("CameraYInverted"),
                SettingValue::Toggle(true),
            ),
            (
                RobloxSetting::toggle("ReducedMotion"),
                SettingValue::Toggle(true),
            ),
            (FULLSCREEN, SettingValue::Integer(1)),
            (VOLUME, SettingValue::Decimal(f64::NAN)),
        ] {
            assert!(with_value(FIXTURE, setting, value).is_err(), "{setting:?}");
        }
    }

    #[test]
    fn saves_in_place_and_keeps_the_permissions() {
        let prefix = TemporaryPrefix::new("save");
        let file = prefix.add("someone", "GlobalBasicSettings_13.xml");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();

        save(&file, FRAME_RATE, SettingValue::Integer(144)).unwrap();

        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            FIXTURE.replace(">75<", ">144<")
        );
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn leaves_a_damaged_file_untouched() {
        let prefix = TemporaryPrefix::new("damaged");
        let file = prefix.add("someone", "GlobalBasicSettings_13.xml");
        let damaged = &FIXTURE[..FIXTURE.len() / 2];
        fs::write(&file, damaged).unwrap();

        assert!(matches!(load(&file), RobloxSettings::Unreadable(_)));
        assert!(save(&file, FULLSCREEN, SettingValue::Toggle(true)).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), damaged);
    }

    #[test]
    fn picks_the_newest_version_of_the_players_file() {
        let prefix = TemporaryPrefix::new("versions");
        assert_eq!(settings_file(&prefix.0), None);

        prefix.add("someone", "GlobalBasicSettings_9.xml");
        let newest = prefix.add("someone", "GlobalBasicSettings_13.xml");
        prefix.add("someone", "GlobalBasicSettings_14_Studio.xml");
        prefix.add("another", "GlobalBasicSettings_12.xml");

        assert_eq!(settings_file(&prefix.0), Some(newest));
    }
}
