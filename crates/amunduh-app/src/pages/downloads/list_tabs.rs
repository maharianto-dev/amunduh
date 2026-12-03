//! The Queue | Done tabs under the run panel (spec §2).

use freya::prelude::*;

use super::done_tab::DoneTab;
use super::queue_tab::QueueTab;
use crate::ui;

/// Which list is showing.
#[derive(Clone, Copy, PartialEq)]
enum ListTab {
    Queue,
    Done,
}

/// The tab buttons, then the chosen tab.
#[derive(PartialEq)]
pub(crate) struct ListTabs {
    /// Height of the whole card in pixels.
    pub(crate) height: f32,
}

impl Component for ListTabs {
    fn render(&self) -> impl IntoElement {
        let colors = use_theme().read().colors.clone();
        let tab = use_state(|| ListTab::Queue);
        let current = *tab.read();
        let bar = rect()
            .horizontal()
            .spacing(8.)
            .child(tab_button("Queue", ListTab::Queue, current, tab))
            .child(tab_button("Done", ListTab::Done, current, tab));
        let body = match current {
            ListTab::Queue => QueueTab.into_element(),
            ListTab::Done => DoneTab.into_element(),
        };
        ui::card(&colors)
            .height(Size::px(self.height))
            .content(Content::Flex)
            .child(bar)
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .child(body),
            )
            .into_element()
    }
}

/// A filled button for the showing tab, a flat one for the other.
fn tab_button(
    text: &'static str,
    this: ListTab,
    current: ListTab,
    mut tab: State<ListTab>,
) -> Element {
    let button = Button::new().on_press(move |_| tab.set(this)).child(text);
    if this == current {
        button.filled().into_element()
    } else {
        button.flat().into_element()
    }
}
