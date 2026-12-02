use std::path::PathBuf;
use std::str::FromStr;

use crate::format::FormatChoice;
use crate::parse::UnknownVariant;

/// The application theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Follow the operating system setting.
    System,
    /// Always dark.
    Dark,
    /// Always light.
    Light,
}

impl Theme {
    /// The stable string form used in settings storage.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

impl FromStr for Theme {
    type Err = UnknownVariant;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "system" => Ok(Self::System),
            "dark" => Ok(Self::Dark),
            "light" => Ok(Self::Light),
            other => Err(UnknownVariant {
                kind: "theme",
                value: other.to_string(),
            }),
        }
    }
}

/// The log level the app runs at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// Normal logging: state changes, commands and errors.
    Info,
    /// Verbose diagnostics.
    Debug,
}

impl LogLevel {
    /// The stable string form used in settings storage.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }
}

impl FromStr for LogLevel {
    type Err = UnknownVariant;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            other => Err(UnknownVariant {
                kind: "log level",
                value: other.to_string(),
            }),
        }
    }
}

/// Default yt-dlp output template for new downloads.
pub const INITIAL_FILENAME_TEMPLATE: &str = "%(title)s [%(id)s].%(ext)s";

/// The Defaults and app preferences saved between launches.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The Default Format Choice (Generic Formats only).
    pub format: FormatChoice,
    /// Directory new downloads are saved into.
    pub download_dir: PathBuf,
    /// yt-dlp output template for filenames.
    pub filename_template: String,
    /// Application theme.
    pub theme: Theme,
    /// Log level.
    pub log_level: LogLevel,
}

impl Settings {
    /// The settings used on first launch.
    pub fn initial(download_dir: PathBuf) -> Self {
        Self {
            format: FormatChoice::best_video_and_audio(),
            download_dir,
            filename_template: INITIAL_FILENAME_TEMPLATE.to_string(),
            theme: Theme::System,
            log_level: LogLevel::Info,
        }
    }
}

/// Failure to locate a system directory.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// The OS did not expose a Downloads folder.
    #[error("could not find the OS Downloads folder")]
    NoDownloadsDir,
}

/// The OS Downloads folder, if the platform exposes one.
pub fn os_downloads_dir() -> Result<PathBuf, SettingsError> {
    dirs::download_dir().ok_or(SettingsError::NoDownloadsDir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_settings_use_defaults() {
        let dir = PathBuf::from("/tmp/dl");
        let s = Settings::initial(dir.clone());
        assert_eq!(s.format, FormatChoice::best_video_and_audio());
        assert_eq!(s.download_dir, dir);
        assert_eq!(s.filename_template, INITIAL_FILENAME_TEMPLATE);
        assert_eq!(s.theme, Theme::System);
        assert_eq!(s.log_level, LogLevel::Info);
    }

    #[test]
    fn theme_and_log_level_round_trip() {
        for t in [Theme::System, Theme::Dark, Theme::Light] {
            let parsed: Result<Theme, _> = t.as_str().parse();
            assert_eq!(parsed.unwrap(), t);
        }
        for l in [LogLevel::Info, LogLevel::Debug] {
            let parsed: Result<LogLevel, _> = l.as_str().parse();
            assert_eq!(parsed.unwrap(), l);
        }
    }

    #[test]
    fn unknown_theme_is_an_error() {
        let err = "neon".parse::<Theme>().unwrap_err();
        assert_eq!(err.kind, "theme");
        assert_eq!(err.value, "neon");
    }
}
