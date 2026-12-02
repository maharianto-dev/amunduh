use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use amunduh_core::store::Store;
use amunduh_core::tools::Tool;

/// Asks the user to pick a binary for a Tool; None if they cancelled.
pub type PickTool = Rc<dyn Fn(Tool) -> Option<PathBuf>>;

/// Store, search PATH and picker used to detect and choose Tools.
#[derive(Clone)]
pub struct ToolEnv {
    store: Option<Rc<Store>>,
    search_path: OsString,
    pick: PickTool,
}

impl ToolEnv {
    /// `search_path` is what Auto-Detect searches (PATH syntax).
    pub fn new(store: Option<Rc<Store>>, search_path: OsString, pick: PickTool) -> Self {
        Self {
            store,
            search_path,
            pick,
        }
    }

    /// The Store to persist Tool state into; None if the database failed to open.
    pub fn store(&self) -> Option<&Store> {
        self.store.as_deref()
    }

    /// A shared handle to the Store, for Downloads.
    pub(crate) fn store_handle(&self) -> Option<Rc<Store>> {
        self.store.clone()
    }

    /// What Auto-Detect searches for Tools (PATH syntax).
    pub fn search_path(&self) -> &OsStr {
        &self.search_path
    }

    /// Asks the user to pick a binary for `tool`; None if they cancelled.
    pub fn pick(&self, tool: Tool) -> Option<PathBuf> {
        (self.pick)(tool)
    }
}

impl fmt::Debug for ToolEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolEnv")
            .field("store", &self.store.is_some())
            .field("search_path", &self.search_path)
            .field("pick", &"<fn>")
            .finish()
    }
}
