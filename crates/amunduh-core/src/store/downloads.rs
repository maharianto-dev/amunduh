use rusqlite::{OptionalExtension, params};

use super::download_row::{DOWNLOAD_COLUMNS, RawDownload, to_sql_int};
use super::error::path_to_text;
use super::format_columns::format_to_columns;
use super::{Store, StoreError};
use crate::download::{Download, DownloadId, DownloadState, NewDownload};

impl Store {
    /// Add a new Download in the Queued state, stamped with `now_ms`.
    pub fn add_download(&self, new: &NewDownload, now_ms: i64) -> Result<Download, StoreError> {
        let (format_video, format_audio) = format_to_columns(&new.format_choice);
        let duration_secs = new.duration_secs.map(to_sql_int).transpose()?;
        self.conn.execute(
            "INSERT INTO downloads \
             (video_id, title, channel, duration_secs, thumbnail_url, format_video, \
              format_audio, download_dir, filename_template, state, created_at_ms, updated_at_ms) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                new.video_id,
                new.title,
                new.channel,
                duration_secs,
                new.thumbnail_url,
                format_video,
                format_audio,
                path_to_text(&new.download_dir)?,
                new.filename_template,
                DownloadState::Queued.as_str(),
                now_ms,
                now_ms,
            ],
        )?;

        let id = self.conn.last_insert_rowid();
        Ok(Download {
            id: DownloadId(id),
            video_id: new.video_id.clone(),
            title: new.title.clone(),
            channel: new.channel.clone(),
            duration_secs: new.duration_secs,
            thumbnail_url: new.thumbnail_url.clone(),
            format_choice: new.format_choice.clone(),
            download_dir: new.download_dir.clone(),
            filename_template: new.filename_template.clone(),
            state: DownloadState::Queued,
            error_message: None,
            output_path: None,
            speed_summary: None,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
            finished_at_ms: None,
        })
    }

    /// The Download with this id, if any.
    pub fn download(&self, id: DownloadId) -> Result<Option<Download>, StoreError> {
        let sql = format!("SELECT {DOWNLOAD_COLUMNS} FROM downloads WHERE id = ?1");
        let raw = self
            .conn
            .query_row(sql.as_str(), [id.0], RawDownload::from_row)
            .optional()?;
        raw.map(Download::try_from).transpose()
    }

    /// Overwrite every stored field of an existing Download.
    pub fn update_download(&self, download: &Download) -> Result<(), StoreError> {
        let (format_video, format_audio) = format_to_columns(&download.format_choice);
        let duration_secs = download.duration_secs.map(to_sql_int).transpose()?;
        let output_path = download
            .output_path
            .as_deref()
            .map(path_to_text)
            .transpose()?;
        let (
            speed_min_bps,
            speed_max_bps,
            speed_avg_bps,
            speed_total_time_ms,
            speed_final_size_bytes,
        ) = match download.speed_summary {
            Some(summary) => (
                Some(to_sql_int(summary.min_bps)?),
                Some(to_sql_int(summary.max_bps)?),
                Some(to_sql_int(summary.avg_bps)?),
                Some(to_sql_int(summary.total_time_ms)?),
                Some(to_sql_int(summary.final_size_bytes)?),
            ),
            None => (None, None, None, None, None),
        };

        let rows = self.conn.execute(
            "UPDATE downloads SET video_id=?1, title=?2, channel=?3, duration_secs=?4, \
             thumbnail_url=?5, format_video=?6, format_audio=?7, download_dir=?8, \
             filename_template=?9, state=?10, error_message=?11, output_path=?12, \
             speed_min_bps=?13, speed_max_bps=?14, speed_avg_bps=?15, speed_total_time_ms=?16, \
             speed_final_size_bytes=?17, created_at_ms=?18, updated_at_ms=?19, finished_at_ms=?20 \
             WHERE id=?21",
            params![
                download.video_id,
                download.title,
                download.channel,
                duration_secs,
                download.thumbnail_url,
                format_video,
                format_audio,
                path_to_text(&download.download_dir)?,
                download.filename_template,
                download.state.as_str(),
                download.error_message,
                output_path,
                speed_min_bps,
                speed_max_bps,
                speed_avg_bps,
                speed_total_time_ms,
                speed_final_size_bytes,
                download.created_at_ms,
                download.updated_at_ms,
                download.finished_at_ms,
                download.id.0,
            ],
        )?;

        if rows == 0 {
            return Err(StoreError::DownloadNotFound(download.id.0));
        }
        Ok(())
    }

    /// Puts every Download still marked Downloading (left over from a previous run)
    /// back to Queued, stamped with `now_ms`. Returns the ids that were reset.
    pub fn reset_interrupted_downloads(&self, now_ms: i64) -> Result<Vec<DownloadId>, StoreError> {
        let mut stmt = self.conn.prepare(
            "UPDATE downloads SET state = ?1, updated_at_ms = ?2 WHERE state = ?3 RETURNING id",
        )?;
        let mut ids = stmt
            .query_map(
                params![
                    DownloadState::Queued.as_str(),
                    now_ms,
                    DownloadState::Downloading.as_str()
                ],
                |row| row.get::<_, i64>(0),
            )?
            .map(|id| id.map(DownloadId))
            .collect::<Result<Vec<_>, _>>()?;
        // RETURNING has no defined order.
        ids.sort_by_key(|id| id.0);
        Ok(ids)
    }

    /// All Downloads, oldest first.
    pub fn list_downloads(&self) -> Result<Vec<Download>, StoreError> {
        let sql = format!("SELECT {DOWNLOAD_COLUMNS} FROM downloads ORDER BY id");
        let mut stmt = self.conn.prepare(sql.as_str())?;
        let rows = stmt.query_map([], RawDownload::from_row)?;
        rows.map(|raw| Download::try_from(raw?))
            .collect::<Result<Vec<_>, StoreError>>()
    }

    /// Delete a Download.
    pub fn delete_download(&self, id: DownloadId) -> Result<(), StoreError> {
        let rows = self
            .conn
            .execute("DELETE FROM downloads WHERE id = ?1", [id.0])?;
        if rows == 0 {
            return Err(StoreError::DownloadNotFound(id.0));
        }
        Ok(())
    }
}
