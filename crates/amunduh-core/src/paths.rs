use std::path::{Path, PathBuf};

/// Filesystem locations Amunduh owns under the user's home directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    root: PathBuf,
    home: PathBuf,
}

impl AppDirs {
    /// The app data root: `<home>/.config/amunduh` on every OS (ADR-0001).
    pub fn under_home(home: &Path) -> Self {
        Self {
            root: home.join(".config").join("amunduh"),
            home: home.to_path_buf(),
        }
    }

    /// Resolve the app dirs from the user's actual home directory.
    pub fn from_home_dir() -> Result<Self, PathsError> {
        let home = dirs::home_dir().ok_or(PathsError::NoHome)?;
        Ok(Self::under_home(&home))
    }

    /// The app data root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The user's home directory these dirs live under.
    pub fn home(&self) -> &Path {
        &self.home
    }

    /// Directory for log files: `<root>/logs`.
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    /// Path of the SQLite database file: `<root>/db.sqlite`.
    pub fn db_path(&self) -> PathBuf {
        self.root.join("db.sqlite")
    }

    /// Create the root and logs directories if they do not exist.
    pub fn ensure(&self) -> Result<(), PathsError> {
        let root = self.root().to_path_buf();
        std::fs::create_dir_all(&root)
            .map_err(|source| PathsError::Create { path: root, source })?;
        let logs = self.logs_dir();
        std::fs::create_dir_all(&logs)
            .map_err(|source| PathsError::Create { path: logs, source })?;
        Ok(())
    }
}

/// Failure to resolve or create the app directories.
#[derive(Debug, thiserror::Error)]
pub enum PathsError {
    /// The OS did not expose a home directory.
    #[error("could not find the home directory")]
    NoHome,
    /// A required directory could not be created.
    #[error("could not create {}: {source}", path.display())]
    Create {
        /// The directory that failed to be created.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_home_places_root_under_config() {
        let home = Path::new("/home/user");
        let app = AppDirs::under_home(home);
        assert_eq!(app.root(), Path::new("/home/user/.config/amunduh"));
        assert_eq!(app.home(), Path::new("/home/user"));
        assert_eq!(
            app.logs_dir(),
            PathBuf::from("/home/user/.config/amunduh/logs")
        );
        assert_eq!(
            app.db_path(),
            PathBuf::from("/home/user/.config/amunduh/db.sqlite")
        );
    }

    #[test]
    fn ensure_creates_root_and_logs() {
        let tmp = tempfile::tempdir().unwrap();
        let app = AppDirs::under_home(tmp.path());
        app.ensure().unwrap();
        assert!(app.root().is_dir());
        assert!(app.logs_dir().is_dir());
    }

    #[test]
    fn ensure_is_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let app = AppDirs::under_home(tmp.path());
        app.ensure().unwrap();
        app.ensure().unwrap();
        assert!(app.logs_dir().is_dir());
    }

    #[test]
    fn ensure_fails_when_config_is_a_file() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join(".config"), "not a dir").unwrap();
        let app = AppDirs::under_home(tmp.path());
        match app.ensure() {
            Err(PathsError::Create { path, .. }) => {
                assert_eq!(path, tmp.path().join(".config/amunduh"))
            }
            other => panic!("expected PathsError::Create, got {other:?}"),
        }
    }
}
