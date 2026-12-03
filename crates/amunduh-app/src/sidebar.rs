use freya::prelude::*;

use crate::page::Page;

/// App logo shown above the navigation, 128x128 PNG exported from the source artwork.
static LOGO: &[u8] = include_bytes!("../assets/logo-128.png");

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
                logo(),
                nav_button(page, Page::Downloads, "Downloads").into_element(),
                nav_button(page, Page::Settings, "Settings").into_element(),
            ])
    }
}

/// Builds the app logo, centered above the navigation buttons.
fn logo() -> Element {
    rect()
        .width(Size::fill())
        .center()
        .margin((8., 0., 12., 0.))
        .child(
            ImageViewer::new(ImageSource::from(("amunduh-logo", LOGO)))
                .width(Size::px(128.))
                .height(Size::px(128.))
                .a11y_alt("Amunduh"),
        )
        .into_element()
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
