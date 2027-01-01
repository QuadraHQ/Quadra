use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use overlay_config::settings_directory;

const NOTES_FILE: &str = "overlay-notes.txt";
const RECOVERY_FILE: &str = "overlay-notes.txt.bak";
const SAVED_AT_FILE: &str = "overlay-notes.saved-at";

pub struct Notes {
    pub text: String,
    pub saved_at: Option<SystemTime>,
    unsaved_generation: u64,
}

impl Notes {
    pub fn load() -> Self {
        let directory = settings_directory();
        let path = directory.join(NOTES_FILE);
        let backup = directory.join(RECOVERY_FILE);
        let text = fs::read_to_string(&path)
            .or_else(|_| fs::read_to_string(&backup))
            .unwrap_or_default();
        let saved_at = fs::read_to_string(directory.join(SAVED_AT_FILE))
            .ok()
            .and_then(|seconds| seconds.trim().parse::<u64>().ok())
            .map(|seconds| UNIX_EPOCH + std::time::Duration::from_secs(seconds));
        Self {
            text,
            saved_at,
            unsaved_generation: 0,
        }
    }

    pub fn saved_label(&self) -> String {
        match self.saved_at {
            Some(time) => format!("Saved at {}", clock_time(time)),
            None => "Not saved yet".to_owned(),
        }
    }

    pub fn edit(&mut self, text: String) -> u64 {
        if text != self.text {
            self.text = text;
            self.unsaved_generation += 1;
        }
        self.unsaved_generation
    }

    pub fn clear(&mut self) -> u64 {
        self.edit(String::new())
    }

    pub fn save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let directory = settings_directory();
        ensure_directory(&directory)?;
        let path = directory.join(NOTES_FILE);
        let temporary = directory.join("overlay-notes.txt.partial");
        {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&temporary)?;
            file.set_permissions(fs::Permissions::from_mode(0o600))?;
            file.write_all(self.text.as_bytes())?;
            file.sync_all()?;
        }
        let backup = directory.join(RECOVERY_FILE);
        if path.exists() {
            let _ = fs::copy(&path, &backup);
            let _ = fs::set_permissions(&backup, fs::Permissions::from_mode(0o600));
        }
        fs::rename(&temporary, &path)?;
        let now = SystemTime::now();
        self.saved_at = Some(now);
        if let Ok(seconds) = now.duration_since(UNIX_EPOCH) {
            let saved_at = directory.join(SAVED_AT_FILE);
            let _ = fs::write(&saved_at, seconds.as_secs().to_string());
            let _ = fs::set_permissions(&saved_at, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}

fn ensure_directory(directory: &Path) -> std::io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(directory)
}

fn clock_time(time: SystemTime) -> String {
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    let Ok(date) = glib::DateTime::from_unix_local(seconds) else {
        return "--:--".to_owned();
    };
    date.format("%H:%M")
        .map(|time| time.to_string())
        .unwrap_or_else(|_| "--:--".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_creates_a_private_directory_but_keeps_an_existing_one() {
        let fresh = std::env::temp_dir().join(format!("quadra-notes-fresh-{}", std::process::id()));
        let existing =
            std::env::temp_dir().join(format!("quadra-notes-existing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&fresh);
        let _ = fs::remove_dir_all(&existing);
        fs::create_dir_all(&existing).unwrap();
        fs::set_permissions(&existing, fs::Permissions::from_mode(0o755)).unwrap();

        ensure_directory(&fresh).unwrap();
        ensure_directory(&existing).unwrap();

        let fresh_mode = fs::metadata(&fresh).unwrap().permissions().mode() & 0o777;
        let existing_mode = fs::metadata(&existing).unwrap().permissions().mode() & 0o777;
        assert_eq!(fresh_mode, 0o700);
        assert_eq!(existing_mode, 0o755);

        let _ = fs::remove_dir_all(&fresh);
        let _ = fs::remove_dir_all(&existing);
    }

    #[test]
    fn editing_advances_the_generation_and_clearing_empties_the_notes() {
        let mut notes = Notes {
            text: "first".to_owned(),
            saved_at: None,
            unsaved_generation: 0,
        };
        let generation = notes.edit("second".to_owned());
        assert_eq!(generation, 1);
        assert_eq!(notes.edit("second".to_owned()), 1);
        assert_eq!(notes.clear(), 2);
        assert!(notes.text.is_empty());
    }
}
