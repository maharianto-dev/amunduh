//! What the Settings feature needs from outside the UI, injectable for tests.
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use amunduh_core::settings::{LogLevel, Settings};
use amunduh_core::store::Store;

/// Asks the user to pick a folder; None if they cancelled.
pub type PickFolder = Rc<dyn Fn() -> Option<PathBuf>>;

/// Switches the running logger's level; Err holds a message for the user.
pub type SetLogLevel = Rc<dyn Fn(LogLevel) -> Result<(), String>>;

/// Whether the OS currently prefers a dark theme. Polled every 250 ms, so it must be cheap.
pub type OsPrefersDark = Rc<dyn Fn() -> bool>;

/// Saved settings, Store, folder picker, log level switch and OS theme source.
#[derive(Clone)]
pub struct SettingsEnv {
    settings: Settings,
    store: Option<Rc<Store>>,
    pick_folder: PickFolder,
    set_log_level: SetLogLevel,
    os_prefers_dark: OsPrefersDark,
}

impl SettingsEnv {
    /// `settings` are the values loaded at startup (or the initial ones on a fresh database).
    pub fn new(
        settings: Settings,
        store: Option<Rc<Store>>,
        pick_folder: PickFolder,
        set_log_level: SetLogLevel,
        os_prefers_dark: OsPrefersDark,
    ) -> Self {
        Self {
            settings,
            store,
            pick_folder,
            set_log_level,
            os_prefers_dark,
        }
    }

    /// The settings loaded at startup.
    pub fn initial_settings(&self) -> &Settings {
        &self.settings
    }

    /// The Store to save settings into; None if the database failed to open.
    pub fn store(&self) -> Option<&Store> {
        self.store.as_deref()
    }

    /// Asks the user to pick a folder; None if they cancelled.
    pub fn pick_folder(&self) -> Option<PathBuf> {
        (self.pick_folder)()
    }

    /// Switches the running logger to `level`.
    pub fn set_log_level(&self, level: LogLevel) -> Result<(), String> {
        (self.set_log_level)(level)
    }

    /// Whether the OS currently prefers a dark theme.
    pub fn os_prefers_dark(&self) -> bool {
        (self.os_prefers_dark)()
    }
}

impl fmt::Debug for SettingsEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsEnv")
            .field("settings", &self.settings)
            .field("store", &self.store.is_some())
            .field("pick_folder", &"<fn>")
            .field("set_log_level", &"<fn>")
            .field("os_prefers_dark", &"<fn>")
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_exposes_injected_values() {
        let settings = Settings::initial(PathBuf::from("/tmp/dl"));
        let env = SettingsEnv::new(
            settings.clone(),
            None,
            Rc::new(|| Some(PathBuf::from("/x"))),
            Rc::new(|_level| Ok(())),
            Rc::new(|| true),
        );

        assert_eq!(env.initial_settings(), &settings);
        assert!(env.store().is_none());
        assert_eq!(env.pick_folder(), Some(PathBuf::from("/x")));
        assert!(env.set_log_level(LogLevel::Info).is_ok());
        assert!(env.os_prefers_dark());
    }
}
