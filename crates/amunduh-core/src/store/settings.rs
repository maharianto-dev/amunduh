use std::path::PathBuf;

use rusqlite::{OptionalExtension, params};

use super::error::path_to_text;
use super::format_columns::{format_from_columns, format_to_columns};
use super::{Store, StoreError};
use crate::filename_template::FilenameTemplate;
use crate::settings::Settings;

impl Store {
    /// The saved Settings, or None if never saved.
    pub fn load_settings(&self) -> Result<Option<Settings>, StoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT format_video, format_audio, download_dir, filename_template, theme, log_level \
                 FROM settings WHERE id = 1",
                [],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                    ))
                },
            )
            .optional()?;

        let Some((video, audio, download_dir, filename_template, theme, log_level)) = row else {
            return Ok(None);
        };

        Ok(Some(Settings {
            format: format_from_columns(video, audio)?,
            download_dir: PathBuf::from(download_dir),
            filename_template: FilenameTemplate::parse(&filename_template)?,
            theme: theme.parse()?,
            log_level: log_level.parse()?,
        }))
    }

    /// Save Settings, replacing any previous ones.
    pub fn save_settings(&self, settings: &Settings) -> Result<(), StoreError> {
        let (video, audio) = format_to_columns(&settings.format);
        self.conn.execute(
            "INSERT OR REPLACE INTO settings \
             (id, format_video, format_audio, download_dir, filename_template, theme, log_level) \
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                video,
                audio,
                path_to_text(&settings.download_dir)?,
                settings.filename_template.to_ytdlp(),
                settings.theme.as_str(),
                settings.log_level.as_str(),
            ],
        )?;
        Ok(())
    }
}
