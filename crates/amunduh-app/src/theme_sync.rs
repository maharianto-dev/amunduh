//! Applies the chosen Theme to Freya, following the OS live while System is chosen.
use std::time::Duration;

use amunduh_core::settings::Theme as AppTheme;
use freya::prelude::*;

use crate::settings_state::SettingsState;

/// How often the OS preference is checked while the app runs.
const OS_POLL: Duration = Duration::from_millis(250);

/// Provides the Freya theme and keeps it in sync with the Theme setting and the OS.
pub(crate) fn use_app_theme(settings: SettingsState) {
    let mut theme = use_init_theme(light_theme);
    let mut os_dark = use_state(|| settings.os_prefers_dark());
    use_hook(move || {
        spawn(async move {
            loop {
                timer(OS_POLL).await;
                let now = settings.os_prefers_dark();
                if now != *os_dark.peek() {
                    os_dark.set(now);
                }
            }
        })
    });
    use_side_effect(move || {
        let dark = resolve_dark(settings.theme(), *os_dark.read());
        *theme.write() = if dark { dark_theme() } else { light_theme() };
    });
}

/// Whether the app should be dark for `choice` when the OS prefers dark (`os_dark`).
fn resolve_dark(choice: AppTheme, os_dark: bool) -> bool {
    match choice {
        AppTheme::System => os_dark,
        AppTheme::Dark => true,
        AppTheme::Light => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_dark_covers_all_choices() {
        // System follows the OS preference.
        assert!(resolve_dark(AppTheme::System, true));
        assert!(!resolve_dark(AppTheme::System, false));
        // Dark is always dark.
        assert!(resolve_dark(AppTheme::Dark, true));
        assert!(resolve_dark(AppTheme::Dark, false));
        // Light is always light.
        assert!(!resolve_dark(AppTheme::Light, true));
        assert!(!resolve_dark(AppTheme::Light, false));
    }
}
