use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};

use super::error::path_to_text;
use super::{Store, StoreError};
use crate::tools::Tool;

impl Store {
    /// The user-set Tool Path for `tool`, or None if the user never chose one.
    pub fn load_tool_path(&self, tool: Tool) -> Result<Option<PathBuf>, StoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT path FROM tool_paths WHERE tool = ?1",
                params![tool.as_str()],
                |row| row.get::<_, String>(0),
            )
            .optional()?;

        Ok(row.map(PathBuf::from))
    }

    /// Save the user-set Tool Path for `tool`, replacing any previous one.
    pub fn save_tool_path(&self, tool: Tool, path: &Path) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO tool_paths (tool, path) VALUES (?1, ?2)",
            params![tool.as_str(), path_to_text(path)?],
        )?;
        Ok(())
    }

    /// Forget the user-set Tool Path for `tool`, so Auto-Detect is used again. Clearing one that isn't set is fine.
    pub fn clear_tool_path(&self, tool: Tool) -> Result<(), StoreError> {
        self.conn.execute(
            "DELETE FROM tool_paths WHERE tool = ?1",
            params![tool.as_str()],
        )?;
        Ok(())
    }
}
