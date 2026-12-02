//! App-wide Settings (Defaults, Theme, Log level), saved to the database on every change.
use amunduh_core::default_format::DefaultFormat;
use amunduh_core::filename_template::FilenameTemplate;
use amunduh_core::settings::{LogLevel, Settings, Theme as AppTheme};
use freya::prelude::*;

use crate::settings_env::SettingsEnv;

/// Current Settings and how to change them; cheap to copy.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SettingsState {
    settings: State<Settings>,
    env: State<SettingsEnv>,
}

impl SettingsState {
    /// The current settings (subscribes the caller).
    pub(crate) fn current(&self) -> Settings {
        self.settings.read().clone()
    }

    /// The chosen theme (subscribes the caller).
    pub(crate) fn theme(&self) -> AppTheme {
        self.settings.read().theme
    }

    /// Whether the OS currently prefers dark; cheap, meant for polling.
    pub(crate) fn os_prefers_dark(&self) -> bool {
        self.env.peek().os_prefers_dark()
    }

    /// Sets the Default Format Choice and saves it.
    pub(crate) fn set_format(&self, format: DefaultFormat) -> Result<(), String> {
        self.update(|s| s.format = format.to_choice())
    }

    /// Sets the theme and saves it.
    pub(crate) fn set_theme(&self, theme: AppTheme) -> Result<(), String> {
        self.update(|s| s.theme = theme)
    }

    /// Sets the default Filename Template and saves it. The builder never passes an empty one.
    pub(crate) fn set_filename_template(&self, template: FilenameTemplate) -> Result<(), String> {
        self.update(|s| s.filename_template = template)
    }

    /// Switches the running log level, then saves it. If switching fails nothing changes.
    pub(crate) fn set_log_level(&self, level: LogLevel) -> Result<(), String> {
        self.env.peek().set_log_level(level)?;
        self.update(|s| s.log_level = level)
    }

    /// Opens the folder picker; a cancel leaves the value unchanged and is not an error.
    pub(crate) fn browse_download_dir(&self) -> Result<(), String> {
        let picked = self.env.peek().pick_folder();
        let Some(dir) = picked else {
            return Ok(());
        };
        self.update(|s| s.download_dir = dir)
    }

    /// Saves the changed settings, then shows them. With no Store (the database failed
    /// to open, already reported at startup) the change only lasts this session.
    fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
        let mut next = self.settings.peek().clone();
        change(&mut next);
        if let Some(store) = self.env.peek().store() {
            store
                .save_settings(&next)
                .map_err(|e| format!("Couldn't save your settings ({e})."))?;
        }
        let mut settings = self.settings;
        *settings.write() = next;
        Ok(())
    }
}

/// Provides SettingsState as context, starting from the settings loaded at startup.
pub(crate) fn use_init_settings(env: SettingsEnv) -> SettingsState {
    let settings = use_state(|| env.initial_settings().clone());
    let env = use_state(|| env);
    use_provide_context(|| SettingsState { settings, env })
}

/// Gets the SettingsState provided by the root.
pub(crate) fn use_settings() -> SettingsState {
    use_consume::<SettingsState>()
}
