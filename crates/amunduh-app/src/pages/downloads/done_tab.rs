//! The Done tab (spec §7): Done Downloads, newest finished first.

use freya::prelude::*;

use super::done_row::done_row;
use crate::done_list::use_done_list;
use crate::ui;

/// Shown while no Download is Done.
pub(crate) const EMPTY: &str = "Finished downloads will appear here.";

/// The Done List.
#[derive(PartialEq)]
pub(crate) struct DoneTab;

impl Component for DoneTab {
    fn render(&self) -> impl IntoElement {
        let colors = use_theme().read().colors.clone();
        let done = use_done_list();
        let list = done.rows();
        if list.is_empty() {
            return ui::empty_placeholder(&colors, EMPTY);
        }
        let mut rows: Vec<Element> = Vec::new();
        for download in &list {
            rows.push(done_row(
                download,
                done.is_missing(download.id),
                done,
                &colors,
            ));
        }
        ScrollView::new()
            .expanded()
            .spacing(8.)
            .children(rows)
            .into_element()
    }
}
