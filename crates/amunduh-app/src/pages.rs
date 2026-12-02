use freya::prelude::*;

mod downloads;
mod settings;

use crate::page::Page;

/// View for the given page.
pub(crate) fn page_view(page: Page) -> Element {
    match page {
        Page::Downloads => downloads::downloads_page(),
        Page::Settings => settings::settings_page(),
    }
}
