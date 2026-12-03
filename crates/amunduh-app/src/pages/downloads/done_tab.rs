//! The Done tab (spec §7): Done Downloads, newest finished first.

use freya::prelude::*;

use super::done_row::done_row;
use crate::done_list::use_done_list;

/// Shown while no Download is Done.
pub(crate) const EMPTY: &str = "Finished downloads will appear here.";

/// The Done List.
#[derive(PartialEq)]
pub(crate) struct DoneTab;

impl Component for DoneTab {
    fn render(&self) -> impl IntoElement {
        let done = use_done_list();
        let list = done.rows();
        let mut column = rect().vertical().spacing(8.);
        if list.is_empty() {
            column = column.child(label().text(EMPTY));
        }
        for download in &list {
            column = column.child(done_row(download, done.is_missing(download.id), done));
        }
        column.into_element()
    }
}
