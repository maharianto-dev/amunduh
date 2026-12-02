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
        let mut page = self.page;
        rect()
            .expanded()
            .vertical()
            .padding(8.)
            .spacing(4.)
            .theme_background()
            .children([
                Button::new()
                    .flat()
                    .expanded()
                    .on_press(move |_| page.set(Page::Downloads))
                    .child("Downloads"),
                Button::new()
                    .flat()
                    .expanded()
                    .on_press(move |_| page.set(Page::Settings))
                    .child("Settings"),
            ])
    }
}
