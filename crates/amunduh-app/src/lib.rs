use freya::prelude::*;

mod footer;
mod page;
mod pages;
mod sidebar;
mod toasts;

pub use toasts::{ToastStack, Toasts, use_init_toasts, use_toasts};

use crate::footer::footer;
use crate::page::Page;
use crate::pages::page_view;
use crate::sidebar::Sidebar;

/// Root element of the Amunduh app window.
pub fn app() -> impl IntoElement {
    let page = use_state(|| Page::Downloads);
    let toasts = use_init_toasts();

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
                        .child(page_view(page()))
                        .into_element(),
                ])
                .into_element(),
            footer(),
        ])
        .child(ToastStack { toasts })
}
