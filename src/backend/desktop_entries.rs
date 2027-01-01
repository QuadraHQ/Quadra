use super::{paths, updater};
use crate::i18n::tr;
use crate::state::Interface;
use crate::utils::{APP_ICON_PNG, is_running_in_flatpak};
use anyhow::Context;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

const TERMINAL_COMMAND: &str = "tui";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Opens {
    Nothing,
    Link,
    File,
}

pub struct DesktopEntry {
    pub file_name: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub command_line_option: Option<&'static str>,
    pub opens: Opens,
    pub mime_types: &'static [&'static str],
    pub shown_in_app_menu: bool,
    pub terminal: bool,
}

pub(super) enum Launcher {
    Flatpak { app_id: String },
    Executable(PathBuf),
}

impl Launcher {
    pub(super) fn current() -> anyhow::Result<Self> {
        if is_running_in_flatpak() {
            let app_id =
                std::env::var("FLATPAK_ID").context(tr!("Couldn't find Quadra's Flatpak ID"))?;
            return Ok(Self::Flatpak { app_id });
        }
        match updater::running_appimage()
            .or_else(|| fhs_launcher_from(std::env::var_os("QUADRA_FHS_LAUNCHER")))
        {
            Some(executable) => Ok(Self::Executable(executable)),
            None => std::env::current_exe()
                .map(Self::Executable)
                .context(tr!("Couldn't find Quadra's executable")),
        }
    }
}

fn fhs_launcher_from(value: Option<OsString>) -> Option<PathBuf> {
    value
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

impl DesktopEntry {
    fn path(&self) -> PathBuf {
        paths::applications_directory().join(self.file_name)
    }

    pub fn exists(&self) -> bool {
        self.path().is_file()
    }

    pub fn add(&self) -> anyhow::Result<()> {
        self.write(&Launcher::current()?)
    }

    pub fn launch(&self) -> anyhow::Result<()> {
        let status = std::process::Command::new("gio")
            .arg("launch")
            .arg(self.path())
            .status()
            .context(tr!("couldn't run gio to open the shortcut"))?;
        anyhow::ensure!(
            status.success(),
            "{}",
            tr!("gio couldn't open the shortcut ({status})", status = status)
        );
        Ok(())
    }

    pub fn refresh(&self) -> anyhow::Result<()> {
        if !self.exists() {
            return Ok(());
        }
        let launcher = Launcher::current()?;
        let wanted = self.contents(&paths::desktop_entry_icon_file(), &launcher);
        let is_up_to_date = fs::read_to_string(self.path()).is_ok_and(|written| written == wanted);
        if is_up_to_date {
            return Ok(());
        }
        self.write(&launcher)
    }

    fn write(&self, launcher: &Launcher) -> anyhow::Result<()> {
        let icon = paths::desktop_entry_icon_file();
        if let Some(directory) = icon.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(&icon, APP_ICON_PNG)
            .with_context(|| tr!("Couldn't save the icon to {icon}", icon = icon.display()))?;

        let path = self.path();
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(&path, self.contents(&icon, launcher))
            .with_context(|| tr!("Couldn't add {path}", path = path.display()))
    }

    pub fn remove(&self) -> anyhow::Result<()> {
        let path = self.path();
        match fs::remove_file(&path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(error).with_context(|| tr!("Couldn't remove {path}", path = path.display()))
            }
            _ => Ok(()),
        }
    }

    fn contents(&self, icon: &Path, launcher: &Launcher) -> String {
        let mut contents = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name={}\n\
             Comment={}\n\
             Exec={}\n\
             Icon={}\n\
             Terminal={}\n\
             Categories=Game;\n\
             StartupNotify=true\n",
            self.name,
            self.description,
            self.exec(launcher),
            icon.display(),
            self.terminal
        );
        if !self.mime_types.is_empty() {
            contents.push_str(&format!("MimeType={};\n", self.mime_types.join(";")));
        }
        if !self.shown_in_app_menu {
            contents.push_str("NoDisplay=true\n");
        }
        contents
    }

    fn exec(&self, launcher: &Launcher) -> String {
        let mut exec = match launcher {
            Launcher::Flatpak { app_id } if self.opens == Opens::File => {
                format!("flatpak run --file-forwarding {app_id}")
            }
            Launcher::Flatpak { app_id } => format!("flatpak run {app_id}"),
            Launcher::Executable(executable) => quoted_for_exec(&executable.display().to_string()),
        };

        if let Some(option) = self.command_line_option {
            exec.push(' ');
            exec.push_str(option);
        }

        match (self.opens, launcher) {
            (Opens::Nothing, _) => {}
            (Opens::Link, _) => exec.push_str(" %u"),
            (Opens::File, Launcher::Flatpak { .. }) => exec.push_str(" @@ %f @@"),
            (Opens::File, Launcher::Executable(_)) => exec.push_str(" %f"),
        }

        exec
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    Quadra,
    Roblox,
    Studio,
}

impl Shortcut {
    pub const ALL: [Self; 3] = [Self::Quadra, Self::Roblox, Self::Studio];

    pub fn entry(self) -> DesktopEntry {
        self.entry_for(Interface::default())
    }

    pub fn entry_for(self, interface: Interface) -> DesktopEntry {
        let in_terminal = self == Self::Quadra && interface == Interface::Terminal;
        let (file_name, name, description, command_line_option) = match self {
            Self::Quadra if in_terminal => (
                "org.quadrahq.Quadra.desktop",
                "Quadra",
                tr!("Open Quadra's TUI"),
                Some(TERMINAL_COMMAND),
            ),
            Self::Quadra => (
                "org.quadrahq.Quadra.desktop",
                "Quadra",
                tr!("Opens Quadra"),
                None,
            ),
            Self::Roblox => (
                "org.quadrahq.Quadra.Roblox.desktop",
                "Roblox",
                tr!("Starts Roblox without opening Quadra"),
                Some("--roblox"),
            ),
            Self::Studio => (
                "org.quadrahq.Quadra.Studio.desktop",
                tr!("Roblox Studio"),
                tr!("Starts Roblox Studio without opening Quadra"),
                Some("--studio"),
            ),
        };

        DesktopEntry {
            file_name,
            name,
            description,
            command_line_option,
            opens: Opens::Nothing,
            mime_types: &[],
            shown_in_app_menu: true,
            terminal: in_terminal,
        }
    }
}

fn quoted_for_exec(argument: &str) -> String {
    let argument = argument.replace('%', "%%");
    let needs_quotes = argument
        .chars()
        .any(|character| character.is_whitespace() || "\"'\\$`<>|&;*?#()".contains(character));
    if !needs_quotes {
        return argument;
    }

    let escaped: String = argument
        .chars()
        .flat_map(|character| match character {
            '"' | '`' | '$' | '\\' => vec!['\\', character],
            _ => vec![character],
        })
        .collect();
    format!("\"{}\"", escaped.replace('\\', "\\\\"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(opens: Opens, command_line_option: Option<&'static str>) -> DesktopEntry {
        DesktopEntry {
            file_name: "test.desktop",
            name: "Test",
            description: "Test",
            command_line_option,
            opens,
            mime_types: &[],
            shown_in_app_menu: false,
            terminal: false,
        }
    }

    #[test]
    fn appimage_entries_start_the_appimage_itself() {
        let launcher = Launcher::Executable(PathBuf::from("/home/someone/Apps/Quadra.AppImage"));
        assert_eq!(
            entry(Opens::Link, Some("--roblox")).exec(&launcher),
            "/home/someone/Apps/Quadra.AppImage --roblox %u"
        );
    }

    #[test]
    fn paths_with_spaces_are_quoted() {
        let launcher = Launcher::Executable(PathBuf::from("/home/someone/My Apps/Quadra.AppImage"));
        assert_eq!(
            entry(Opens::File, Some("--studio")).exec(&launcher),
            "\"/home/someone/My Apps/Quadra.AppImage\" --studio %f"
        );
    }

    #[test]
    fn fhs_launcher_is_used_only_when_it_exists() {
        let existing = std::env::current_exe().unwrap();
        assert_eq!(
            fhs_launcher_from(Some(existing.clone().into_os_string())),
            Some(existing)
        );
        assert_eq!(fhs_launcher_from(Some("/nowhere/bin/quadra".into())), None);
        assert_eq!(fhs_launcher_from(Some("".into())), None);
        assert_eq!(fhs_launcher_from(None), None);
    }

    #[test]
    fn flatpak_entries_forward_opened_files() {
        let launcher = Launcher::Flatpak {
            app_id: "org.quadrahq.Quadra".to_owned(),
        };
        assert_eq!(
            entry(Opens::File, Some("--studio")).exec(&launcher),
            "flatpak run --file-forwarding org.quadrahq.Quadra --studio @@ %f @@"
        );
        assert_eq!(
            entry(Opens::Nothing, None).exec(&launcher),
            "flatpak run org.quadrahq.Quadra"
        );
    }

    fn executable_launcher() -> Launcher {
        Launcher::Executable(PathBuf::from("/opt/quadra/quadra"))
    }

    fn quadra_contents(interface: Interface) -> String {
        Shortcut::Quadra
            .entry_for(interface)
            .contents(Path::new("/icon.png"), &executable_launcher())
    }

    #[test]
    fn the_graphical_shortcut_runs_quadra_without_a_terminal() {
        let contents = quadra_contents(Interface::Graphical);
        assert!(contents.contains("\nExec=/opt/quadra/quadra\n"));
        assert!(contents.contains("\nTerminal=false\n"));
        assert!(contents.contains("\nComment=Opens Quadra\n"));
    }

    #[test]
    fn the_terminal_shortcut_runs_the_tui_in_a_terminal() {
        let contents = quadra_contents(Interface::Terminal);
        assert!(contents.contains("\nExec=/opt/quadra/quadra tui\n"));
        assert!(contents.contains("\nTerminal=true\n"));
        assert!(contents.contains("\nComment=Open Quadra's TUI\n"));
    }

    #[test]
    fn only_the_quadra_shortcut_follows_the_interface() {
        for shortcut in [Shortcut::Roblox, Shortcut::Studio] {
            let contents = shortcut
                .entry_for(Interface::Terminal)
                .contents(Path::new("/icon.png"), &executable_launcher());
            assert!(contents.contains("\nTerminal=false\n"));
            assert!(!contents.contains(" tui"));
        }
    }

    #[test]
    fn the_flatpak_terminal_shortcut_passes_the_subcommand() {
        let launcher = Launcher::Flatpak {
            app_id: "org.quadrahq.Quadra".to_owned(),
        };
        assert_eq!(
            Shortcut::Quadra
                .entry_for(Interface::Terminal)
                .exec(&launcher),
            "flatpak run org.quadrahq.Quadra tui"
        );
    }

    #[test]
    fn switching_interface_rewrites_the_shortcut_in_place() {
        let directory = std::env::temp_dir().join(format!("quadra-entry-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let file = directory.join("org.quadrahq.Quadra.desktop");
        let launcher = executable_launcher();
        for interface in [Interface::Terminal, Interface::Graphical] {
            let contents = Shortcut::Quadra
                .entry_for(interface)
                .contents(Path::new("/icon.png"), &launcher);
            std::fs::write(&file, &contents).unwrap();
            let written = std::fs::read_to_string(&file).unwrap();
            assert_eq!(
                written.contains("Terminal=true"),
                interface == Interface::Terminal
            );
        }
        std::fs::remove_dir_all(directory).unwrap();
    }
}
