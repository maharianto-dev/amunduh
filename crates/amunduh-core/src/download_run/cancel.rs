//! Cancelling a running Download, and why.

use std::sync::{Arc, OnceLock};

use tokio::sync::Notify;

/// Why a run was stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelReason {
    /// The user pressed Cancel: the Download becomes Cancelled.
    User,
    /// The user confirmed quitting the app: the Download goes back to Queued.
    Quit,
}

/// Cancels a running Download. The first reason given wins; cancelling before
/// the run waits for it is remembered.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<Inner>);

#[derive(Debug, Default)]
struct Inner {
    notify: Notify,
    reason: OnceLock<CancelReason>,
}

impl CancelToken {
    /// A fresh token.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stops the run that holds this token, for `reason`. Later calls change nothing.
    pub fn cancel(&self, reason: CancelReason) {
        if self.0.reason.set(reason).is_ok() {
            self.0.notify.notify_one();
        }
    }

    /// Waits until [`CancelToken::cancel`] is called, then returns its reason.
    pub(crate) async fn cancelled(&self) -> CancelReason {
        self.0.notify.notified().await;
        *self
            .0
            .reason
            .get()
            .expect("the reason is set before notifying")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_reason_wins() {
        let token = CancelToken::new();
        token.cancel(CancelReason::User);
        token.cancel(CancelReason::Quit);
        assert_eq!(
            crate::runtime::block_on(token.cancelled()),
            CancelReason::User
        );
    }

    #[test]
    fn cancel_before_waiting_is_remembered() {
        let token = CancelToken::new();
        token.cancel(CancelReason::Quit);
        assert_eq!(
            crate::runtime::block_on(token.cancelled()),
            CancelReason::Quit
        );
    }
}
