use std::ffi::OsString;
use std::rc::Rc;

use freya::prelude::*;

mod app_context;
mod footer;
pub mod main_window;
mod page;
mod pages;
mod sidebar;
pub mod startup;
mod toasts;
mod tool_actions;
mod tool_env;
mod tools_state;

pub use app_context::AppContext;
pub use toasts::{ToastStack, Toasts, use_init_toasts, use_toasts};
pub use tool_env::{PickTool, ToolEnv};

use crate::app_context::use_startup_effects;
use crate::footer::footer;
use crate::page::Page;
use crate::pages::page_view;
use crate::sidebar::Sidebar;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;

/// Root element of the Amunduh window, fed by startup.
pub fn app_with(ctx: AppContext) -> impl IntoElement {
    let page = use_state(|| Page::Downloads);
    let toasts = use_init_toasts();
    crate::tools_state::use_init_tools(ctx.tool_env());
    use_startup_effects(&ctx, toasts);

    rect()
        .expanded()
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
                        .padding(24.)
                        .child(page_view(page))
                        .into_element(),
                ])
                .into_element(),
            footer(),
        ])
        .child(ToastStack { toasts })
}

/// Root element with no startup problems; used by tests.
pub fn app() -> impl IntoElement {
    let tools = ToolEnv::new(None, OsString::new(), Rc::new(|_| None));
    app_with(AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools))
}
