//! The settings used when nothing is saved yet.
use std::path::{Path, PathBuf};

use amunduh_core::settings::{Settings, SettingsError};

/// Initial settings with `downloads` (the OS Downloads folder lookup) as Download Directory.
/// If that failed, uses `home` and returns a message for the user; with no home either,
/// the Download Directory is left empty for the user to choose.
pub(super) fn initial_settings(
    downloads: Result<PathBuf, SettingsError>,
    home: Option<&Path>,
) -> (Settings, Option<String>) {
    match (downloads, home) {
        (Ok(dir), _) => (Settings::initial(dir), None),
        (Err(e), Some(home)) => {
            tracing::warn!(error = %e, "no OS Downloads folder; using home");
            (
                Settings::initial(home.to_path_buf()),
                Some(format!(
                    "Couldn't find your Downloads folder, so new downloads go to {}. You can change this in Settings.",
                    home.display()
                )),
            )
        }
        (Err(e), None) => {
            tracing::warn!(error = %e, "no OS Downloads folder and no home");
            (
                Settings::initial(PathBuf::new()),
                Some(
                    "Couldn't find your Downloads folder. Choose a Download Directory in Settings."
                        .to_string(),
                ),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_downloads_dir_when_available() {
        let (settings, problem) = initial_settings(
            Ok(PathBuf::from("/home/user/Downloads")),
            Some(Path::new("/home/user")),
        );
        assert_eq!(settings.download_dir, PathBuf::from("/home/user/Downloads"));
        assert!(problem.is_none());
    }

    #[test]
    fn falls_back_to_home_with_message() {
        let (settings, problem) = initial_settings(
            Err(SettingsError::NoDownloadsDir),
            Some(Path::new("/home/user")),
        );
        assert_eq!(settings.download_dir, PathBuf::from("/home/user"));
        let problem = problem.expect("expected a user-facing problem");
        assert!(problem.contains("/home/user"));
    }

    #[test]
    fn empty_dir_and_message_without_home() {
        let (settings, problem) = initial_settings(Err(SettingsError::NoDownloadsDir), None);
        assert_eq!(settings.download_dir, PathBuf::new());
        let problem = problem.expect("expected a user-facing problem");
        assert!(problem.contains("Choose a Download Directory in Settings."));
    }
}
