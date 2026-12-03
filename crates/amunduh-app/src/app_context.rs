use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use amunduh_core::store::Store;
use amunduh_core::window::WindowSize;
use freya::prelude::*;

use crate::Toasts;
use crate::open_env::{OpenPath, system_opener};
use crate::quit_guard::QuitGuard;
use crate::settings_env::SettingsEnv;
use crate::tool_env::ToolEnv;

/// Data the root component needs from startup.
#[derive(Clone)]
pub struct AppContext {
    problems: Rc<[String]>,
    window_size: Rc<Cell<WindowSize>>,
    tools: ToolEnv,
    settings: SettingsEnv,
    quit_guard: QuitGuard,
    opener: OpenPath,
}

impl fmt::Debug for AppContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppContext")
            .field("problems", &self.problems)
            .field("window_size", &self.window_size)
            .field("tools", &self.tools)
            .field("settings", &self.settings)
            .field("quit_guard", &self.quit_guard)
            .field("opener", &"<fn>")
            .finish()
    }
}

impl AppContext {
    /// `problems` become error toasts; `window_size` is the size the window opens with;
    /// `tools` feeds Tool detection; `settings` feeds the Settings page and theme.
    pub fn new(
        problems: Vec<String>,
        window_size: WindowSize,
        tools: ToolEnv,
        settings: SettingsEnv,
    ) -> Self {
        Self {
            problems: problems.into(),
            window_size: Rc::new(Cell::new(window_size)),
            tools,
            settings,
            quit_guard: QuitGuard::default(),
            opener: system_opener(),
        }
    }

    /// Shared handle to the last known window size, kept current while the window is open.
    pub fn window_size(&self) -> Rc<Cell<WindowSize>> {
        Rc::clone(&self.window_size)
    }

    pub(crate) fn problems(&self) -> Rc<[String]> {
        Rc::clone(&self.problems)
    }

    /// The environment Tool detection uses: Store, search PATH and picker.
    pub fn tool_env(&self) -> ToolEnv {
        self.tools.clone()
    }

    /// The environment the Settings page and theme use.
    pub fn settings_env(&self) -> SettingsEnv {
        self.settings.clone()
    }

    /// Shared with the window's close hook: tells it whether a Download is running.
    pub fn quit_guard(&self) -> QuitGuard {
        self.quit_guard.clone()
    }

    /// Replaces how files and folders are opened (tests pass a fake).
    pub fn with_opener(mut self, opener: OpenPath) -> Self {
        self.opener = opener;
        self
    }

    /// How the Done tab opens files and folders.
    pub(crate) fn opener(&self) -> OpenPath {
        Rc::clone(&self.opener)
    }

    /// The Store Downloads are saved in (the same one Tools and Settings use).
    pub(crate) fn store(&self) -> Option<Rc<Store>> {
        self.tools.store_handle()
    }
}

/// Pushes the startup problems as error toasts and keeps the tracked window size current.
pub(crate) fn use_startup_effects(ctx: &AppContext, toasts: Toasts) {
    let problems = ctx.problems();
    use_hook({
        move || {
            for problem in problems.iter() {
                toasts.push_error(problem.clone());
            }
        }
    });

    let root_size = Platform::get().current_window().root_size;
    let size = *root_size.read();
    ctx.window_size().set(WindowSize {
        width: f64::from(size.width),
        height: f64::from(size.height),
    });
}
