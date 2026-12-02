use freya::prelude::*;

fn main() {
    let (window, _log_guard) = amunduh_app::main_window::main_window(amunduh_app::startup::start());
    launch(LaunchConfig::new().with_window(window));
}
