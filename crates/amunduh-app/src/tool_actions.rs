//! Detecting and choosing Tools; the UI state in `tools_state` calls these.

use std::path::Path;

use amunduh_core::tool_version::check_version;
use amunduh_core::tools::{Tool, ToolSource, ToolStatus, resolve};

use crate::tool_env::ToolEnv;

/// Message when there is no Store to save settings in this session.
const NO_STORE: &str = "Settings can't be saved this session, so the Tool wasn't changed.";

/// Detect `tool`: a saved user-set Tool Path wins, otherwise Auto-Detect.
pub(crate) fn detect(env: &ToolEnv, tool: Tool) -> ToolStatus {
    let Some(store) = env.store() else {
        return resolve(tool, None, env.search_path());
    };
    match store.load_tool_path(tool) {
        Ok(user_path) => resolve(tool, user_path.as_deref(), env.search_path()),
        Err(e) => {
            tracing::error!(%tool, error = %e, "could not read the saved tool path");
            ToolStatus::DetectionFailed {
                error: format!("Couldn't read the saved path for {tool} ({e})."),
            }
        }
    }
}

/// Validate `path` with the tool's version flag, then save it as the user-set Tool Path.
/// On any failure nothing is saved and the message to show is returned.
pub(crate) fn choose(env: &ToolEnv, tool: Tool, path: &Path) -> Result<ToolStatus, String> {
    let version = match check_version(path, tool.version_flag()) {
        Ok(version) => version,
        Err(e) => {
            tracing::warn!(%tool, path = %path.display(), error = %e, "chosen tool is invalid");
            return Err(e.to_string());
        }
    };
    let Some(store) = env.store() else {
        return Err(NO_STORE.to_string());
    };
    if let Err(e) = store.save_tool_path(tool, path) {
        tracing::error!(%tool, error = %e, "could not save the chosen tool path");
        return Err(format!("Couldn't save the path ({e})."));
    }
    tracing::info!(%tool, path = %path.display(), version = %version, "tool path set by user");
    Ok(ToolStatus::Ready {
        path: path.to_path_buf(),
        version,
        source: ToolSource::UserSet,
    })
}

/// Forgets the saved user-set Tool Path so Auto-Detect applies again.
pub(crate) fn forget_user_path(env: &ToolEnv, tool: Tool) -> Result<ToolStatus, String> {
    let Some(store) = env.store() else {
        return Err(NO_STORE.to_string());
    };
    if let Err(e) = store.clear_tool_path(tool) {
        tracing::error!(%tool, error = %e, "could not clear the saved tool path");
        return Err(format!("Couldn't forget the saved path ({e})."));
    }
    tracing::info!(%tool, "user-set tool path forgotten; back to Auto-Detect");
    Ok(resolve(tool, None, env.search_path()))
}
