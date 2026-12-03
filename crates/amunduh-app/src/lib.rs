use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;

use freya::prelude::*;

mod active_run;
mod app_context;
mod done_list;
mod download_runner;
mod footer;
pub mod main_window;
mod open_env;
mod os_theme;
mod page;
mod pages;
mod palette;
mod quit_dialog;
mod quit_guard;
mod settings_env;
mod settings_state;
mod sidebar;
pub mod startup;
mod template_builder;
mod theme_sync;
mod toasts;
mod tool_actions;
mod tool_env;
mod tools_state;
mod ui;

pub use app_context::AppContext;
pub use open_env::OpenPath;
pub use quit_guard::QuitGuard;
pub use settings_env::{OsPrefersDark, PickFolder, SetLogLevel, SettingsEnv};
pub use toasts::{ToastStack, Toasts, use_init_toasts, use_toasts};
pub use tool_env::{PickTool, ToolEnv};

use crate::app_context::use_startup_effects;
use crate::footer::footer;
use crate::page::Page;
use crate::pages::page_view;
use crate::sidebar::Sidebar;
use amunduh_core::settings::Settings;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;

/// Root element of the Amunduh window, fed by startup.
pub fn app_with(ctx: AppContext) -> impl IntoElement {
    let page = use_state(|| Page::Downloads);
    let toasts = use_init_toasts();
    let tools = crate::tools_state::use_init_tools(ctx.tool_env());
    let done = crate::done_list::use_init_done_list(ctx.store(), ctx.opener(), toasts);
    crate::download_runner::use_init_download_runner(
        ctx.store(),
        ctx.quit_guard(),
        toasts,
        tools,
        done,
    );
    let settings = crate::settings_state::use_init_settings(ctx.settings_env());
    crate::theme_sync::use_app_theme(settings);
    use_startup_effects(&ctx, toasts);

    rect()
        .expanded()
        .theme_background()
        .theme_color()
        .vertical()
        .content(Content::Flex)
        .children([
            rect()
                .horizontal()
                .width(Size::fill())
                .height(Size::flex(1.))
                .children([
                    rect()
                        .width(Size::px(200.))
                        .height(Size::fill())
                        .child(Sidebar { page })
                        .into_element(),
                    rect()
                        .expanded()
                        .padding((24., 12., 0., 24.))
                        .child(page_view(page))
                        .into_element(),
                ])
                .into_element(),
            footer(),
        ])
        .child(ToastStack { toasts })
        .child(crate::quit_dialog::QuitDialog)
}

/// Root element with no startup problems; used by tests.
pub fn app() -> impl IntoElement {
    let tools = ToolEnv::new(None, OsString::new(), Rc::new(|_| None));
    let settings = SettingsEnv::new(
        Settings::initial(PathBuf::new()),
        None,
        Rc::new(|| None),
        Rc::new(|_| Ok(())),
        Rc::new(|| false),
    );
    app_with(AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools,
        settings,
    ))
}
