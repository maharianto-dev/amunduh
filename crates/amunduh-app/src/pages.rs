use freya::prelude::*;

mod downloads;
mod settings;

use crate::page::Page;

/// View for the given page.
pub(crate) fn page_view(page: State<Page>) -> Element {
    match *page.read() {
        Page::Downloads => downloads::DownloadsPage { page }.into_element(),
        Page::Settings => settings::SettingsPage.into_element(),
    }
}
