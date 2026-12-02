use std::cell::Cell;
use std::rc::Rc;

use amunduh_core::window::WindowSize;
use freya::prelude::*;

use crate::Toasts;
use crate::settings_env::SettingsEnv;
use crate::tool_env::ToolEnv;

/// Data the root component needs from startup.
#[derive(Clone, Debug)]
pub struct AppContext {
    problems: Rc<[String]>,
    window_size: Rc<Cell<WindowSize>>,
    tools: ToolEnv,
    settings: SettingsEnv,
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
