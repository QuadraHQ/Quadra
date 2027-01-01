use super::desktop_entries::Launcher;
use anyhow::Context;
use serde_json::json;

pub const COMMAND_LINE_OPTION: &str = "studio-mcp";

const SERVER_NAME: &str = "Roblox_Studio";

struct ServerCommand {
    program: String,
    arguments: Vec<String>,
}

pub fn client_configuration() -> anyhow::Result<String> {
    Ok(ServerCommand::started_by(Launcher::current()?).as_client_configuration())
}

pub fn command_line() -> anyhow::Result<String> {
    ServerCommand::started_by(Launcher::current()?).as_command_line()
}

impl ServerCommand {
    fn started_by(launcher: Launcher) -> Self {
        let option = format!("--{COMMAND_LINE_OPTION}");
        match launcher {
            Launcher::Flatpak { app_id } => Self {
                program: "flatpak".to_owned(),
                arguments: vec!["run".to_owned(), app_id, option],
            },
            Launcher::Executable(executable) => Self {
                program: executable.display().to_string(),
                arguments: vec![option],
            },
        }
    }

    fn as_client_configuration(&self) -> String {
        let configuration = json!({
            "mcpServers": {
                SERVER_NAME: { "command": self.program, "args": self.arguments }
            }
        });
        format!("{configuration:#}")
    }

    fn as_command_line(&self) -> anyhow::Result<String> {
        shlex::try_join(
            std::iter::once(&self.program)
                .chain(&self.arguments)
                .map(String::as_str),
        )
        .context("Quadra's path can't be written as a command")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn flatpak() -> ServerCommand {
        ServerCommand::started_by(Launcher::Flatpak {
            app_id: "org.quadrahq.Quadra".to_owned(),
        })
    }

    fn appimage() -> ServerCommand {
        ServerCommand::started_by(Launcher::Executable(PathBuf::from(
            "/home/someone/My Apps/Quadra.AppImage",
        )))
    }

    #[test]
    fn a_flatpak_is_started_through_flatpak_run() {
        let configuration: serde_json::Value =
            serde_json::from_str(&flatpak().as_client_configuration()).unwrap();
        assert_eq!(
            configuration["mcpServers"]["Roblox_Studio"],
            json!({
                "command": "flatpak",
                "args": ["run", "org.quadrahq.Quadra", "--studio-mcp"]
            })
        );
        assert_eq!(
            flatpak().as_command_line().unwrap(),
            "flatpak run org.quadrahq.Quadra --studio-mcp"
        );
    }

    #[test]
    fn a_path_with_spaces_is_quoted_only_for_the_shell() {
        let configuration: serde_json::Value =
            serde_json::from_str(&appimage().as_client_configuration()).unwrap();
        assert_eq!(
            configuration["mcpServers"]["Roblox_Studio"]["command"],
            "/home/someone/My Apps/Quadra.AppImage"
        );
        assert_eq!(
            appimage().as_command_line().unwrap(),
            "'/home/someone/My Apps/Quadra.AppImage' --studio-mcp"
        );
    }
}
