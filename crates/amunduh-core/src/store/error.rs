use std::path::{Path, PathBuf};

/// Anything that can go wrong reading or writing the store.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// The database file could not be opened.
    #[error("could not open the database at {}: {source}", path.display())]
    Open {
        /// Path of the database that failed to open.
        path: PathBuf,
        /// Underlying SQLite error.
        #[source]
        source: rusqlite::Error,
    },
    /// Running schema migrations failed.
    #[error("could not migrate the database: {0}")]
    Migrate(#[from] rusqlite_migration::Error),
    /// A query failed.
    #[error("database query failed: {0}")]
    Query(#[from] rusqlite::Error),
    /// A stored text value is not a known variant.
    #[error("stored value is invalid: {0}")]
    Invalid(#[from] crate::parse::UnknownVariant),
    /// A stored Format Choice has neither side.
    #[error("stored format choice is empty: {0}")]
    EmptyFormatChoice(#[from] crate::format::EmptyFormatChoice),
    /// A stored Filename Template cannot be parsed.
    #[error("stored filename template is invalid: {0}")]
    Template(#[from] crate::filename_template::TemplateParseError),
    /// A path cannot be stored because it is not valid UTF-8.
    #[error("path is not valid UTF-8: {}", .0.display())]
    NonUtf8Path(PathBuf),
    /// A stored Download row has inconsistent columns.
    #[error("stored download {id} is corrupt: {reason}")]
    CorruptDownload {
        /// Row id.
        id: i64,
        /// What is wrong.
        reason: &'static str,
    },
    /// No Download has this id.
    #[error("download {0} not found")]
    DownloadNotFound(i64),
    /// A number is too large for SQLite's signed 64-bit integers.
    #[error("value {0} is too large to store")]
    TooLarge(u64),
}

/// Convert a filesystem path to the text form used for storage.
pub(crate) fn path_to_text(path: &Path) -> Result<&str, StoreError> {
    path.to_str()
        .ok_or_else(|| StoreError::NonUtf8Path(path.to_path_buf()))
}
