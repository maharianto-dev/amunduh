//! The order Downloads run in: one at a time, in the order they were chosen (spec §6, §7).

use std::collections::VecDeque;

use crate::download::{Download, DownloadId};

/// Downloads waiting to run, and the one running now.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunQueue {
    waiting: VecDeque<Download>,
    running: Option<DownloadId>,
}

impl RunQueue {
    /// An empty queue with nothing running.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `download` behind the ones already waiting, unless it is already
    /// waiting or running. Returns whether it was added.
    #[must_use = "false means the Download was already waiting or running"]
    pub fn push(&mut self, download: Download) -> bool {
        if self.running == Some(download.id) || self.is_waiting(download.id) {
            return false;
        }
        self.waiting.push_back(download);
        true
    }

    /// Whether the Download `id` is waiting its turn.
    pub fn is_waiting(&self, id: DownloadId) -> bool {
        self.waiting.iter().any(|d| d.id == id)
    }

    /// Whether any Download is waiting its turn.
    pub fn has_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Takes the Download `id` out of the waiting line; the running one stays.
    pub fn remove(&mut self, id: DownloadId) {
        self.waiting.retain(|d| d.id != id);
    }

    /// Stop queue: nothing else starts; the running Download carries on.
    pub fn clear_waiting(&mut self) {
        self.waiting.clear();
    }

    /// The next Download to start, if nothing is running; from now on it counts as running.
    pub fn start_next(&mut self) -> Option<Download> {
        if self.running.is_some() {
            return None;
        }
        let next = self.waiting.pop_front()?;
        self.running = Some(next.id);
        Some(next)
    }

    /// The running Download ended, so the next one may start.
    pub fn finish(&mut self) {
        self.running = None;
    }

    /// The Download running now, if any.
    pub fn running(&self) -> Option<DownloadId> {
        self.running
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::DownloadState;
    use crate::format::FormatChoice;
    use std::path::PathBuf;

    fn download(id: i64) -> Download {
        Download {
            id: DownloadId(id),
            video_id: "vid-1".into(),
            title: "Title".into(),
            channel: "Channel".into(),
            duration_secs: None,
            thumbnail_url: None,
            format_choice: FormatChoice::best_video_and_audio(),
            download_dir: PathBuf::from("/downloads"),
            filename_template: "%(title)s.%(ext)s".into(),
            state: DownloadState::Queued,
            error_message: None,
            output_path: None,
            speed_summary: None,
            created_at_ms: 0,
            updated_at_ms: 0,
            finished_at_ms: None,
        }
    }

    #[test]
    fn first_pushed_starts_first() {
        let mut q = RunQueue::new();
        assert!(q.push(download(1)));
        assert!(q.push(download(2)));
        let next = q.start_next().expect("a Download to start");
        assert_eq!(next.id, DownloadId(1));
        assert_eq!(q.running(), Some(DownloadId(1)));
    }

    #[test]
    fn nothing_starts_while_one_runs() {
        let mut q = RunQueue::new();
        assert!(q.push(download(1)));
        assert!(q.push(download(2)));
        let first = q.start_next().expect("a Download to start");
        assert_eq!(first.id, DownloadId(1));
        assert_eq!(q.start_next(), None);
    }

    #[test]
    fn finish_lets_the_next_start() {
        let mut q = RunQueue::new();
        assert!(q.push(download(1)));
        assert!(q.push(download(2)));
        let first = q.start_next().expect("a Download to start");
        assert_eq!(first.id, DownloadId(1));
        q.finish();
        let next = q.start_next().expect("a Download to start");
        assert_eq!(next.id, DownloadId(2));
    }

    #[test]
    fn empty_queue_starts_nothing() {
        let mut q = RunQueue::new();
        assert_eq!(q.start_next(), None);
        assert_eq!(q.running(), None);
    }

    #[test]
    fn pushing_a_waiting_or_running_download_again_is_ignored() {
        let mut q = RunQueue::new();
        assert!(q.push(download(1)));
        assert!(q.push(download(2)));
        assert!(!q.push(download(2)));
        let first = q.start_next().expect("a Download to start");
        assert_eq!(first.id, DownloadId(1));
        assert!(!q.push(download(1)));
        q.finish();
        assert_eq!(q.start_next().map(|d| d.id), Some(DownloadId(2)));
        q.finish();
        assert_eq!(q.start_next(), None);
    }

    #[test]
    fn removed_download_does_not_start() {
        let mut q = RunQueue::new();
        assert!(q.push(download(1)));
        assert!(q.push(download(2)));
        q.remove(DownloadId(1));
        assert!(!q.is_waiting(DownloadId(1)));
        assert_eq!(q.start_next().map(|d| d.id), Some(DownloadId(2)));
    }

    #[test]
    fn clear_waiting_keeps_the_running_one() {
        let mut q = RunQueue::new();
        assert!(q.push(download(1)));
        assert!(q.push(download(2)));
        q.start_next().expect("a Download to start");
        assert!(q.has_waiting());
        q.clear_waiting();
        assert!(!q.has_waiting());
        assert_eq!(q.running(), Some(DownloadId(1)));
        q.finish();
        assert_eq!(q.start_next(), None);
    }
}
