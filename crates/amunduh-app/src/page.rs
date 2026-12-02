/// The page currently shown in the main content area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Page {
    /// Downloads list page.
    Downloads,
    /// App settings page.
    Settings,
}
