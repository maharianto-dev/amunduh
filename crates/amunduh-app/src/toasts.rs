//! App-wide toast notifications.
mod stack;

pub use stack::ToastStack;

use std::time::Duration;

use freya::prelude::*;

/// How long an info toast stays on screen before closing by itself.
pub(crate) const INFO_TOAST_DURATION: Duration = Duration::from_secs(5);

/// The kind of a toast, which controls its styling and lifetime.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ToastKind {
    /// A transient notification that closes after [`INFO_TOAST_DURATION`].
    Info,
    /// A persistent notification that stays until dismissed.
    Error,
}

/// A single toast message shown in the stack.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Toast {
    /// Unique identifier used to dismiss the toast.
    pub(crate) id: u64,
    /// The kind of toast, controlling styling and lifetime.
    pub(crate) kind: ToastKind,
    /// The text shown in the toast.
    pub(crate) message: String,
}

/// App-wide handle for showing toasts.
#[derive(Clone, Copy, PartialEq)]
pub struct Toasts {
    items: State<Vec<Toast>>,
    next_id: State<u64>,
}

impl Toasts {
    /// Shows an info toast that closes by itself after five seconds.
    pub fn push_info(&self, message: impl Into<String>) {
        self.push(ToastKind::Info, message);
    }

    /// Shows an error toast that stays until dismissed.
    pub fn push_error(&self, message: impl Into<String>) {
        self.push(ToastKind::Error, message);
    }

    /// Removes the toast with the given id from the stack.
    pub(crate) fn dismiss(&self, id: u64) {
        let mut items = self.items;
        items.write().retain(|toast| toast.id != id);
    }

    /// The current list of toasts (subscribes the caller).
    pub(crate) fn items(&self) -> Vec<Toast> {
        self.items.read().clone()
    }

    fn push(&self, kind: ToastKind, message: impl Into<String>) {
        let mut next_id = self.next_id;
        let id = *next_id.read();
        *next_id.write() = id + 1;

        let mut items = self.items;
        items.write().push(Toast {
            id,
            kind,
            message: message.into(),
        });

        if kind == ToastKind::Info {
            let toasts = *self;
            spawn_in_window(async move {
                timer(INFO_TOAST_DURATION).await;
                toasts.dismiss(id);
            });
        }
    }
}

/// Creates the Toasts store and provides it as context. Call once in the root.
pub fn use_init_toasts() -> Toasts {
    let items = use_state(Vec::new);
    let next_id = use_state(|| 0u64);
    use_provide_context(|| Toasts { items, next_id })
}

/// Gets the Toasts handle provided by an ancestor.
pub fn use_toasts() -> Toasts {
    use_consume::<Toasts>()
}
