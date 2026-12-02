use std::path::PathBuf;

use rusqlite::Row;

use super::error::StoreError;
use crate::download::{Download, DownloadId, DownloadState, SpeedSummary};

/// The `downloads` table columns in row order.
pub(crate) const DOWNLOAD_COLUMNS: &str = "id, video_id, title, channel, duration_secs, \
     thumbnail_url, format_video, format_audio, download_dir, filename_template, state, \
     error_message, output_path, speed_min_bps, speed_max_bps, speed_avg_bps, \
     speed_total_time_ms, speed_final_size_bytes, created_at_ms, updated_at_ms, finished_at_ms";

/// A `downloads` row read as raw SQL types, before domain conversion.
pub(crate) struct RawDownload {
    pub(crate) id: i64,
    pub(crate) video_id: String,
    pub(crate) title: String,
    pub(crate) channel: String,
    pub(crate) duration_secs: Option<i64>,
    pub(crate) thumbnail_url: Option<String>,
    pub(crate) format_video: Option<String>,
    pub(crate) format_audio: Option<String>,
    pub(crate) download_dir: String,
    pub(crate) filename_template: String,
    pub(crate) state: String,
    pub(crate) error_message: Option<String>,
    pub(crate) output_path: Option<String>,
    pub(crate) speed_min_bps: Option<i64>,
    pub(crate) speed_max_bps: Option<i64>,
    pub(crate) speed_avg_bps: Option<i64>,
    pub(crate) speed_total_time_ms: Option<i64>,
    pub(crate) speed_final_size_bytes: Option<i64>,
    pub(crate) created_at_ms: i64,
    pub(crate) updated_at_ms: i64,
    pub(crate) finished_at_ms: Option<i64>,
}

impl RawDownload {
    /// Read the 21 `downloads` columns by index.
    pub(crate) fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            video_id: row.get(1)?,
            title: row.get(2)?,
            channel: row.get(3)?,
            duration_secs: row.get(4)?,
            thumbnail_url: row.get(5)?,
            format_video: row.get(6)?,
            format_audio: row.get(7)?,
            download_dir: row.get(8)?,
            filename_template: row.get(9)?,
            state: row.get(10)?,
            error_message: row.get(11)?,
            output_path: row.get(12)?,
            speed_min_bps: row.get(13)?,
            speed_max_bps: row.get(14)?,
            speed_avg_bps: row.get(15)?,
            speed_total_time_ms: row.get(16)?,
            speed_final_size_bytes: row.get(17)?,
            created_at_ms: row.get(18)?,
            updated_at_ms: row.get(19)?,
            finished_at_ms: row.get(20)?,
        })
    }
}

/// Convert a u64 domain value to the signed 64-bit form used for storage.
pub(crate) fn to_sql_int(value: u64) -> Result<i64, StoreError> {
    i64::try_from(value).map_err(|_| StoreError::TooLarge(value))
}

/// Convert a stored non-negative integer column to its u64 domain form.
fn to_u64(value: i64, id: i64) -> Result<u64, StoreError> {
    if value < 0 {
        return Err(StoreError::CorruptDownload {
            id,
            reason: "negative value",
        });
    }
    Ok(value as u64)
}

impl TryFrom<RawDownload> for Download {
    type Error = StoreError;

    fn try_from(raw: RawDownload) -> Result<Self, Self::Error> {
        let format_choice =
            super::format_columns::format_from_columns(raw.format_video, raw.format_audio)?;
        let state = raw.state.parse::<DownloadState>()?;
        let output_path = raw.output_path.map(PathBuf::from);

        let duration_secs = raw
            .duration_secs
            .map(|secs| to_u64(secs, raw.id))
            .transpose()?;

        let speed_summary = match (
            raw.speed_min_bps,
            raw.speed_max_bps,
            raw.speed_avg_bps,
            raw.speed_total_time_ms,
            raw.speed_final_size_bytes,
        ) {
            (Some(min), Some(max), Some(avg), Some(total), Some(final_size)) => {
                Some(SpeedSummary {
                    min_bps: to_u64(min, raw.id)?,
                    max_bps: to_u64(max, raw.id)?,
                    avg_bps: to_u64(avg, raw.id)?,
                    total_time_ms: to_u64(total, raw.id)?,
                    final_size_bytes: to_u64(final_size, raw.id)?,
                })
            }
            (None, None, None, None, None) => None,
            _ => {
                return Err(StoreError::CorruptDownload {
                    id: raw.id,
                    reason: "partial speed summary",
                });
            }
        };

        Ok(Self {
            id: DownloadId(raw.id),
            video_id: raw.video_id,
            title: raw.title,
            channel: raw.channel,
            duration_secs,
            thumbnail_url: raw.thumbnail_url,
            format_choice,
            download_dir: PathBuf::from(raw.download_dir),
            filename_template: raw.filename_template,
            state,
            error_message: raw.error_message,
            output_path,
            speed_summary,
            created_at_ms: raw.created_at_ms,
            updated_at_ms: raw.updated_at_ms,
            finished_at_ms: raw.finished_at_ms,
        })
    }
}
