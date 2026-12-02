use rusqlite_migration::{M, Migrations};

const INITIAL_SCHEMA: &str = "CREATE TABLE settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  format_video TEXT, format_audio TEXT, download_dir TEXT NOT NULL, filename_template TEXT NOT NULL,
  theme TEXT NOT NULL, log_level TEXT NOT NULL
);
CREATE TABLE window_size (
  id INTEGER PRIMARY KEY CHECK (id = 1), width REAL NOT NULL, height REAL NOT NULL
);
CREATE TABLE downloads (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  video_id TEXT NOT NULL, title TEXT NOT NULL, channel TEXT NOT NULL,
  duration_secs INTEGER, thumbnail_url TEXT,
  format_video TEXT, format_audio TEXT,
  download_dir TEXT NOT NULL, filename_template TEXT NOT NULL,
  state TEXT NOT NULL, error_message TEXT, output_path TEXT,
  speed_min_bps INTEGER, speed_max_bps INTEGER, speed_avg_bps INTEGER,
  speed_total_time_ms INTEGER, speed_final_size_bytes INTEGER,
  created_at_ms INTEGER NOT NULL, updated_at_ms INTEGER NOT NULL, finished_at_ms INTEGER
);";

const TOOL_PATHS: &str = "CREATE TABLE tool_paths (tool TEXT PRIMARY KEY, path TEXT NOT NULL);";

const MIGRATION_LIST: &[M<'_>] = &[M::up(INITIAL_SCHEMA), M::up(TOOL_PATHS)];

/// All schema migrations, oldest first.
pub(crate) const MIGRATIONS: Migrations<'_> = Migrations::from_slice(MIGRATION_LIST);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_valid() {
        assert!(MIGRATIONS.validate().is_ok());
    }
}
