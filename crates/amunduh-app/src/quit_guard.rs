//! Keeps the window open while a Download runs and asks the user first (spec §6).

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use freya::prelude::CloseDecision;

/// Shared by the window's close hook and the app; cheap to clone.
#[derive(Clone, Default)]
pub struct QuitGuard {
    inner: Rc<Inner>,
}

#[derive(Default)]
struct Inner {
    running: Cell<bool>,
    ask: RefCell<Option<Box<dyn Fn()>>>,
}

impl QuitGuard {
    /// Records whether a Download is running right now.
    pub(crate) fn set_running(&self, running: bool) {
        self.inner.running.set(running);
    }

    /// Registers how to ask the user to confirm quitting.
    pub(crate) fn set_ask(&self, ask: impl Fn() + 'static) {
        *self.inner.ask.borrow_mut() = Some(Box::new(ask));
    }

    /// What the close hook should do: close when idle; otherwise ask the user
    /// and keep the window open until they confirm.
    pub fn on_close_requested(&self) -> CloseDecision {
        if !self.inner.running.get() {
            return CloseDecision::Close;
        }
        match self.inner.ask.borrow().as_ref() {
            Some(ask) => {
                ask();
                CloseDecision::KeepOpen
            }
            None => {
                tracing::error!("a download is running but no quit prompt is registered; closing");
                CloseDecision::Close
            }
        }
    }
}

impl fmt::Debug for QuitGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QuitGuard")
            .field("running", &self.inner.running.get())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_closes() {
        let guard = QuitGuard::default();
        assert!(matches!(guard.on_close_requested(), CloseDecision::Close));
    }

    #[test]
    fn running_asks_and_keeps_open() {
        let guard = QuitGuard::default();
        let asked = Rc::new(Cell::new(false));
        let flag = asked.clone();
        guard.set_running(true);
        guard.set_ask(move || {
            flag.set(true);
        });
        assert!(matches!(
            guard.on_close_requested(),
            CloseDecision::KeepOpen
        ));
        assert!(asked.get());
    }

    #[test]
    fn running_without_prompt_closes() {
        let guard = QuitGuard::default();
        guard.set_running(true);
        assert!(matches!(guard.on_close_requested(), CloseDecision::Close));
    }

    #[test]
    fn stopped_running_closes_again() {
        let guard = QuitGuard::default();
        let asked = Rc::new(Cell::new(false));
        let flag = asked.clone();
        guard.set_running(true);
        guard.set_ask(move || {
            flag.set(true);
        });
        guard.set_running(false);
        assert!(matches!(guard.on_close_requested(), CloseDecision::Close));
        assert!(!asked.get());
    }
}
