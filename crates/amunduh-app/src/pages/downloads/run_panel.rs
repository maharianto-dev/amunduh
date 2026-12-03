//! The running Download's speed panel (spec §6).

use std::time::Duration;

use freya::prelude::*;

use super::speed_graph::speed_graph;
use super::speed_readout::speed_readout;
use crate::active_run::ActiveRun;
use crate::download_runner::use_download_runner;

/// Shown while no Download has run yet.
pub(crate) const PLACEHOLDER: &str = "Your downloads will appear here.";
/// Shown once a Download has ended and nothing is running.
pub(crate) const IDLE: &str = "Nothing is downloading right now.";

/// The run panel under the Download form.
#[derive(PartialEq)]
pub(crate) struct RunPanel;

impl Component for RunPanel {
    fn render(&self) -> impl IntoElement {
        let runner = use_download_runner();
        let _tick = use_second_tick();
        if let Some(run) = runner.active() {
            return running(&run, move || runner.cancel());
        }
        match runner.last_finished() {
            Some(_) => label().text(IDLE).into_element(),
            None => label().text(PLACEHOLDER).into_element(),
        }
    }
}

/// Re-renders the caller about once a second, so the speed graph's time axis
/// and last Stage band keep growing while yt-dlp prints nothing.
fn use_second_tick() -> u64 {
    let mut tick = use_state(|| 0u64);
    use_hook(move || {
        spawn(async move {
            loop {
                timer(Duration::from_secs(1)).await;
                *tick.write() += 1;
            }
        })
    });
    *tick.read()
}

fn running(run: &ActiveRun, cancel: impl Fn() + 'static) -> Element {
    let header = rect()
        .horizontal()
        .spacing(12.)
        .cross_align(Alignment::Center)
        .child(label().text(format!("Downloading: {}", run.download.title)))
        .child(Button::new().on_press(move |_| cancel()).child("Cancel"));
    rect()
        .vertical()
        .spacing(8.)
        .child(header)
        .child(speed_readout(run))
        .child(speed_graph(run))
        .into_element()
}
