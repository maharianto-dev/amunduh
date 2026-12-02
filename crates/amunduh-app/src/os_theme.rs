//! The OS light/dark preference, read with the dark-light crate.
use std::cell::Cell;
use std::rc::Rc;

use dark_light::Mode;

use crate::settings_env::OsPrefersDark;

/// Watches the OS theme. The String, if any, is a problem to show the user.
pub(crate) fn watch_os_theme() -> (OsPrefersDark, Option<String>) {
    let initial = match dark_light::detect() {
        Ok(mode) => mode,
        Err(e) => {
            // Reported to the user: System stays Light, matching Mode::Unspecified.
            return (Rc::new(|| false), Some(unreadable(&e)));
        }
    };
    let watcher = match dark_light::subscribe() {
        Ok(watcher) => watcher,
        Err(e) => {
            let dark = prefers_dark(initial);
            return (
                Rc::new(move || dark),
                Some(format!(
                    "Couldn't watch the system theme ({e}). System keeps the theme your OS had at launch."
                )),
            );
        }
    };
    let current = Cell::new(initial);
    (
        Rc::new(move || {
            if let Some(mode) = watcher.try_iter().last() {
                current.set(mode);
            }
            prefers_dark(current.get())
        }),
        None,
    )
}

fn unreadable(e: &dark_light::Error) -> String {
    format!("Couldn't read the system theme ({e}). The System theme will stay Light.")
}

/// Unspecified uses Light, as decided on issue #6.
fn prefers_dark(mode: Mode) -> bool {
    mode == Mode::Dark
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dark_counts_as_dark() {
        assert!(prefers_dark(Mode::Dark));
        assert!(!prefers_dark(Mode::Light));
        assert!(!prefers_dark(Mode::Unspecified));
    }
}
