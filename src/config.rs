use crate::{
    file_io::{atomic_write, read_utf8_limited, MAX_SETTINGS_FILE_BYTES},
    model::AppSettings,
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        .join("KeyboardClicker")
}

pub fn config_path() -> PathBuf {
    config_dir().join("settings.json")
}

pub fn load() -> AppSettings {
    let path = config_path();
    read_utf8_limited(&path, MAX_SETTINGS_FILE_BYTES)
        .ok()
        .and_then(|data| serde_json::from_str::<AppSettings>(&data).ok())
        .unwrap_or_default()
}

fn serialize_settings(settings: &AppSettings) -> io::Result<Vec<u8>> {
    let bytes = serde_json::to_vec_pretty(settings)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    if bytes.len() as u64 > MAX_SETTINGS_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Settings files cannot be larger than 4 MiB.",
        ));
    }
    Ok(bytes)
}

pub fn save(settings: &AppSettings) -> io::Result<()> {
    let dir = config_dir();
    fs::create_dir_all(&dir)?;
    let destination = dir.join("settings.json");
    let bytes = serialize_settings(settings)?;
    atomic_write(&destination, &bytes)
}

pub fn export_to(path: &Path, settings: &AppSettings) -> io::Result<()> {
    settings
        .validate()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    let bytes = serialize_settings(settings)?;
    atomic_write(path, &bytes)
}

pub fn import_from(path: &Path) -> io::Result<AppSettings> {
    let contents = read_utf8_limited(path, MAX_SETTINGS_FILE_BYTES)?;
    let settings: AppSettings = serde_json::from_str(&contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    settings
        .validate()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_path_is_inside_the_application_config_folder() {
        assert!(config_path().ends_with("KeyboardClicker/settings.json"));
    }

    #[test]
    fn settings_can_be_exported_and_imported_without_loss() {
        let path =
            std::env::temp_dir().join(format!("keyboard-clicker-{}.json", std::process::id()));
        let expected = AppSettings::default();
        export_to(&path, &expected).unwrap();
        let imported = import_from(&path).unwrap();
        let _ = fs::remove_file(path);
        assert_eq!(imported, expected);
    }

    #[test]
    fn settings_import_rejects_files_over_the_size_limit() {
        let path = std::env::temp_dir().join(format!(
            "keyboard-clicker-oversized-settings-{}.json",
            std::process::id()
        ));
        fs::write(&path, vec![b' '; MAX_SETTINGS_FILE_BYTES as usize + 1]).unwrap();
        assert_eq!(
            import_from(&path).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn settings_export_failure_does_not_damage_existing_destination() {
        let directory = std::env::temp_dir().join(format!(
            "keyboard-clicker-settings-export-failure-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let destination = directory.join("settings.json");
        fs::create_dir(&destination).unwrap();
        let sentinel = destination.join("keep.txt");
        fs::write(&sentinel, b"preserve me").unwrap();

        assert!(export_to(&destination, &AppSettings::default()).is_err());
        assert_eq!(fs::read(&sentinel).unwrap(), b"preserve me");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn oversized_settings_export_is_rejected_without_replacing_the_destination() {
        let path = std::env::temp_dir().join(format!(
            "keyboard-clicker-oversized-settings-export-{}.json",
            std::process::id()
        ));
        fs::write(&path, b"keep existing export").unwrap();
        let mut settings = AppSettings::default();
        settings.sequence[0].action = crate::model::Action::TypeText {
            text: "x".repeat(MAX_SETTINGS_FILE_BYTES as usize),
        };

        assert_eq!(
            export_to(&path, &settings).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(fs::read(&path).unwrap(), b"keep existing export");
        fs::remove_file(path).unwrap();
    }
}
