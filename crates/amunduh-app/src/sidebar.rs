use freya::prelude::*;

use crate::page::Page;

/// Left navigation sidebar with one button per page.
#[derive(PartialEq)]
pub(crate) struct Sidebar {
    /// The currently selected page.
    pub(crate) page: State<Page>,
}

impl Component for Sidebar {
    fn render(&self) -> impl IntoElement {
        let page = self.page;
        rect()
            .expanded()
            .vertical()
            .padding(8.)
            .spacing(4.)
            .theme_background()
            .children([
                nav_button(page, Page::Downloads, "Downloads"),
                nav_button(page, Page::Settings, "Settings"),
            ])
    }
}

/// Builds a sidebar navigation button for `target`, styled filled when it is the current page.
fn nav_button(mut page: State<Page>, target: Page, text: &'static str) -> Button {
    let selected = *page.read() == target;
    let button = if selected {
        Button::new().filled()
    } else {
        Button::new().flat()
    };
    button
        .expanded()
        .on_press(move |_| page.set(target))
        .child(text)
}
