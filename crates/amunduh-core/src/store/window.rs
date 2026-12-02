use rusqlite::{OptionalExtension, params};

use super::{Store, StoreError};
use crate::window::WindowSize;

impl Store {
    /// The saved window size, or None if never saved.
    pub fn load_window_size(&self) -> Result<Option<WindowSize>, StoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT width, height FROM window_size WHERE id = 1",
                [],
                |row| Ok((row.get::<_, f64>(0)?, row.get::<_, f64>(1)?)),
            )
            .optional()?;

        let Some((width, height)) = row else {
            return Ok(None);
        };

        Ok(Some(WindowSize { width, height }))
    }

    /// Save the window size, replacing any previous one.
    pub fn save_window_size(&self, size: WindowSize) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO window_size (id, width, height) VALUES (1, ?1, ?2)",
            params![size.width, size.height],
        )?;
        Ok(())
    }
}
