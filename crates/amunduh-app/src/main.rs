use freya::prelude::*;

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(amunduh_app::app)
                .with_title("Amunduh")
                .with_size(1100., 720.)
                .with_min_size(960., 640.),
        ),
    )
}
