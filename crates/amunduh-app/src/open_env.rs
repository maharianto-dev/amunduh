//! Opening files and folders with the OS default app, injectable for tests.
use std::path::Path;
use std::rc::Rc;

/// Opens `path` with the OS default app; Err holds a message for the user.
pub type OpenPath = Rc<dyn Fn(&Path) -> Result<(), String>>;

/// The real opener: hands `path` to the OS (`xdg-open`, `open`, `start`).
pub(crate) fn system_opener() -> OpenPath {
    Rc::new(|path: &Path| opener::open(path).map_err(|e| e.to_string()))
}
