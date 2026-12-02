//! Domain logic for Amunduh; no GUI dependencies.

pub mod default_format;
pub mod download;
pub mod download_run;
pub mod filename_template;
pub mod format;
pub mod format_menu;
pub mod logging;
pub mod parse;
pub mod paths;
pub mod process;
pub mod runtime;
pub mod settings;
pub mod store;
pub mod tool_version;
pub mod tools;
pub mod video_id;
pub mod video_metadata;
pub mod window;

#[cfg(all(test, unix))]
mod test_support;
