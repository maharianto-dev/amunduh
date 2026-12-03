//! App-wide Tool status, detected at startup and changed from Settings.

use std::path::{Path, PathBuf};

use amunduh_core::download_run::runner::RunTools;
use amunduh_core::tools::{Tool, ToolStatus};
use freya::prelude::*;

use crate::tool_actions::{choose, detect, forget_user_path};
use crate::tool_env::ToolEnv;

/// App-wide Tool statuses; cheap to copy.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ToolsState {
    statuses: [State<ToolStatus>; 2],
    env: State<ToolEnv>,
    generation: State<u64>,
}

impl ToolsState {
    fn state(&self, tool: Tool) -> State<ToolStatus> {
        self.statuses[Self::index(tool)]
    }

    fn index(tool: Tool) -> usize {
        match tool {
            Tool::YtDlp => 0,
            Tool::Ffmpeg => 1,
        }
    }

    /// Current status of `tool` (subscribes the caller).
    pub(crate) fn status(&self, tool: Tool) -> ToolStatus {
        self.state(tool).read().clone()
    }

    /// Whether Downloads can run: yt-dlp is ready.
    pub(crate) fn can_download(&self) -> bool {
        self.state(Tool::YtDlp).read().is_ready()
    }

    /// Whether Merging is possible: ffmpeg is ready.
    pub(crate) fn can_merge(&self) -> bool {
        self.state(Tool::Ffmpeg).read().is_ready()
    }

    /// The Tool Paths a Download runs with right now; None while yt-dlp isn't ready.
    pub(crate) fn run_tools(&self) -> Option<RunTools> {
        let ToolStatus::Ready { path: ytdlp, .. } = self.state(Tool::YtDlp).peek().clone() else {
            return None;
        };
        let ffmpeg = match &*self.state(Tool::Ffmpeg).peek() {
            ToolStatus::Ready { path, .. } => Some(path.clone()),
            _ => None,
        };
        Some(RunTools { ytdlp, ffmpeg })
    }

    /// Runs detection again for both Tools without a restart.
    pub(crate) fn redetect(&self) {
        let env = self.env.peek().clone();
        for tool in Tool::ALL {
            *self.state(tool).write() = detect(&env, tool);
        }
        let mut generation = self.generation;
        *generation.write() += 1;
    }

    /// Increases on every Re-detect; rows use it to drop messages from before it.
    pub(crate) fn generation(&self) -> u64 {
        *self.generation.read()
    }

    /// Asks the user to pick a binary for `tool`; None if they cancelled.
    pub(crate) fn pick(&self, tool: Tool) -> Option<PathBuf> {
        self.env.peek().pick(tool)
    }

    /// Validates and saves `path` as the user-set Tool Path.
    /// On failure nothing changes and the message to show is returned.
    pub(crate) fn choose(&self, tool: Tool, path: &Path) -> Result<(), String> {
        let env = self.env.peek().clone();
        let status = choose(&env, tool, path)?;
        *self.state(tool).write() = status;
        Ok(())
    }

    /// Forgets the saved user-set Tool Path so Auto-Detect applies again.
    pub(crate) fn forget_user_path(&self, tool: Tool) -> Result<(), String> {
        let env = self.env.peek().clone();
        let status = forget_user_path(&env, tool)?;
        *self.state(tool).write() = status;
        Ok(())
    }
}

/// Detects both Tools once and provides ToolsState as context.
pub(crate) fn use_init_tools(env: ToolEnv) -> ToolsState {
    // Runs once: detection spawns each tool's version check and must not repeat on every render.
    let detected = use_hook(|| Tool::ALL.map(|tool| detect(&env, tool)));
    let yt_dlp = use_state(|| detected[0].clone());
    let ffmpeg = use_state(|| detected[1].clone());
    let env = use_state(|| env);
    let generation = use_state(|| 0u64);
    use_provide_context(|| ToolsState {
        statuses: [yt_dlp, ffmpeg],
        env,
        generation,
    })
}

/// Gets the ToolsState provided by the root.
pub(crate) fn use_tools() -> ToolsState {
    use_consume::<ToolsState>()
}
