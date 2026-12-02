//! SQLite persistence for Settings, Downloads, Tool Paths and the window size.
mod download_row;
mod downloads;
mod error;
mod format_columns;
mod migrations;
mod settings;
mod tool_paths;
mod window;

use std::path::Path;

use rusqlite::Connection;

pub use error::StoreError;

/// Persistent app data in SQLite.
#[derive(Debug)]
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Open (creating if missing) the database at `path` and run all migrations.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let mut conn = Connection::open(path).map_err(|source| StoreError::Open {
            path: path.to_path_buf(),
            source,
        })?;
        migrations::MIGRATIONS.to_latest(&mut conn)?;
        Ok(Self { conn })
    }
}
