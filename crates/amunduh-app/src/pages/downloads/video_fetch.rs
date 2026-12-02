//! Video fetch state for the URL input.
//!
//! Validates the user's input into a Video ID and, on success, fetches the
//! Video Metadata with yt-dlp on the shared tokio runtime. Exposes the fetch
//! as [`FetchState`]: `Idle`, `Invalid`, `Loading`, `Loaded`, or `Failed`.

use std::path::PathBuf;

use amunduh_core::format::FormatChoice;
use amunduh_core::runtime;
use amunduh_core::video_id;
use amunduh_core::video_metadata::{VideoMetadata, fetch};
use freya::prelude::*;

/// Shown under the URL input when the input isn't a Video.
pub(crate) const INVALID_INPUT: &str = "Enter a YouTube video link or an 11-character video ID.";

/// Where the Video fetch for the URL input is.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FetchState {
    /// No fetch has been started yet.
    Idle,
    /// The input isn't a Video.
    Invalid,
    /// A fetch is in flight.
    Loading,
    /// The fetch finished and the Video Metadata is available.
    Loaded(VideoMetadata),
    /// The fetch finished with an error.
    Failed(String),
}

/// Copyable handle to the fetch state of the URL input.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct VideoFetch {
    state: State<FetchState>,
    request: State<u64>,
    choice: State<FormatChoice>,
}

impl VideoFetch {
    /// Current fetch state (subscribes the caller).
    pub(crate) fn current(&self) -> FetchState {
        self.state.read().clone()
    }

    /// The Format Choice for the loaded Video; reset each time a Video loads.
    pub(crate) fn choice(&self) -> State<FormatChoice> {
        self.choice
    }

    /// Validates `input`; on success starts fetching with `ytdlp` in the background.
    pub(crate) fn submit(&self, input: &str, ytdlp: PathBuf, initial_choice: FormatChoice) {
        let Ok(id) = video_id::parse(input) else {
            let mut state = self.state;
            *state.write() = FetchState::Invalid;
            // Bump the request so a late result from an earlier fetch
            // can't overwrite the Invalid state.
            let mut request = self.request;
            *request.write() += 1;
            tracing::info!("rejected video input {input:?}");
            return;
        };

        let this_request = *self.request.peek() + 1;
        let mut request = self.request;
        *request.write() = this_request;
        let mut state = self.state;
        let mut choice = self.choice;
        *state.write() = FetchState::Loading;
        tracing::info!("fetching Video Metadata for {id}");

        let fetch_id = id.clone();
        spawn_in_window(async move {
            // yt-dlp runs on the shared tokio runtime; Freya only awaits the handle.
            let joined = runtime::spawn(async move { fetch(&ytdlp, &fetch_id).await }).await;
            if *request.peek() != this_request {
                return;
            }
            match joined {
                Ok(Ok(meta)) => {
                    *choice.write() = initial_choice;
                    *state.write() = FetchState::Loaded(meta);
                }
                Ok(Err(err)) => {
                    tracing::error!("fetching Video Metadata for {id} failed: {err}");
                    *state.write() = FetchState::Failed(err.to_string());
                }
                Err(join_err) => {
                    tracing::error!("fetching Video Metadata for {id} crashed: {join_err}");
                    *state.write() = FetchState::Failed(join_err.to_string());
                }
            }
        });
    }
}

/// Creates the fetch state for one URL input.
pub(crate) fn use_video_fetch() -> VideoFetch {
    let state = use_state(|| FetchState::Idle);
    let request = use_state(|| 0u64);
    let choice = use_state(FormatChoice::best_video_and_audio); // replaced by the form's initial choice when a Video loads
    VideoFetch {
        state,
        request,
        choice,
    }
}
