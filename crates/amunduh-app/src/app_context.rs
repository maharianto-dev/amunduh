use std::cell::Cell;
use std::rc::Rc;

use amunduh_core::window::WindowSize;
use freya::prelude::*;

use crate::Toasts;

/// Data the root component needs from startup.
#[derive(Clone, Debug)]
pub struct AppContext {
    problems: Rc<[String]>,
    window_size: Rc<Cell<WindowSize>>,
}

impl AppContext {
    /// `problems` become error toasts; `window_size` is the size the window opens with.
    pub fn new(problems: Vec<String>, window_size: WindowSize) -> Self {
        Self {
            problems: problems.into(),
            window_size: Rc::new(Cell::new(window_size)),
        }
    }

    /// Shared handle to the last known window size, kept current while the window is open.
    pub fn window_size(&self) -> Rc<Cell<WindowSize>> {
        Rc::clone(&self.window_size)
    }

    pub(crate) fn problems(&self) -> Rc<[String]> {
        Rc::clone(&self.problems)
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
