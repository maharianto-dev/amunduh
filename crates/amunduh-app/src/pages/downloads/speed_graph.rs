//! The speed graph: speed over the whole run, with each Stage as a
//! background band (spec §6).

use amunduh_core::download::now_ms;
use amunduh_core::download_run::speed::thin::thin;
use amunduh_core::download_run::speed::{SpeedSample, StageBand};
use amunduh_core::download_run::stage::Stage;
use freya::plot::plotters::coord::Shift;
use freya::plot::plotters::drawing::{DrawingArea, DrawingAreaErrorKind, IntoDrawingArea};
use freya::plot::plotters::element::Rectangle;
use freya::plot::plotters::prelude::{ChartBuilder, IntoFont, LineSeries};
use freya::plot::plotters::style::{Color as _, RGBColor};
use freya::plot::{PlotSkiaBackend, PlotSkiaBackendError};
use freya::prelude::*;

use super::speed_readout::speed_text;
use crate::active_run::ActiveRun;

/// Most points drawn, however long the run; longer runs are thinned out.
const MAX_POINTS: usize = 240;
const GRAPH_HEIGHT: f32 = 160.;
const LINE: RGBColor = RGBColor(66, 133, 244);
/// Axis and label color; readable on light and dark themes.
const MUTED: RGBColor = RGBColor(150, 150, 150);

type DrawResult = Result<(), DrawingAreaErrorKind<PlotSkiaBackendError>>;

/// The graph and its Stage legend for the running Download.
pub(super) fn speed_graph(run: &ActiveRun) -> Element {
    let now = run.elapsed_ms(now_ms());
    let points = thin(run.speed.samples(), MAX_POINTS);
    let bands = run.speed.bands(now);
    let legend = legend(&bands);
    let plot = rect()
        .width(Size::fill())
        .height(Size::px(GRAPH_HEIGHT))
        .background(RenderCallback::new(move |ctx| {
            let size = (ctx.size.width as i32, ctx.size.height as i32);
            let RenderTarget::Background {
                canvas,
                font_collection,
            } = &mut ctx.target
            else {
                tracing::error!("speed graph: expected a background render target");
                return;
            };
            let root = PlotSkiaBackend::new(canvas, font_collection, size).into_drawing_area();
            if let Err(e) = draw(&root, &points, &bands, now) {
                tracing::error!(error = %e, "could not draw the speed graph");
            }
        }));
    rect()
        .vertical()
        .spacing(4.)
        .child(plot)
        .child(legend)
        .into_element()
}

fn draw(
    root: &DrawingArea<PlotSkiaBackend<'_>, Shift>,
    points: &[SpeedSample],
    bands: &[StageBand],
    now_ms: u64,
) -> DrawResult {
    let x_end = secs(now_ms).max(10.0);
    let y_end = points.iter().map(|p| p.bps).fold(0.0, f64::max).max(1.0) * 1.2;
    let mut chart = ChartBuilder::on(root)
        .margin(8)
        .x_label_area_size(20)
        .y_label_area_size(70)
        .build_cartesian_2d(0f64..x_end, 0f64..y_end)?;
    chart
        .configure_mesh()
        .disable_x_mesh()
        .light_line_style(MUTED.mix(0.15))
        .bold_line_style(MUTED.mix(0.3))
        .axis_style(MUTED)
        .label_style(("sans-serif", 11).into_font().color(&MUTED))
        .x_labels(6)
        .y_labels(4)
        .x_label_formatter(&|s| format!("{s:.0}s"))
        .y_label_formatter(&|bps| speed_text(*bps))
        .draw()?;
    chart.draw_series(bands.iter().map(|b| {
        Rectangle::new(
            [(secs(b.start_ms), 0.0), (secs(b.end_ms), y_end)],
            band_color(b.stage).mix(0.18).filled(),
        )
    }))?;
    chart.draw_series(LineSeries::new(
        points.iter().map(|p| (secs(p.at_ms), p.bps)),
        LINE.stroke_width(2),
    ))?;
    root.present()
}

fn secs(ms: u64) -> f64 {
    ms as f64 / 1000.0
}

fn band_color(stage: Stage) -> RGBColor {
    match stage {
        Stage::DownloadingVideo => RGBColor(66, 133, 244),
        Stage::DownloadingAudio => RGBColor(52, 168, 83),
        Stage::Merging => RGBColor(251, 188, 5),
    }
}

/// Short names; the readout shows the full Stage label.
fn legend_name(stage: Stage) -> &'static str {
    match stage {
        Stage::DownloadingVideo => "Video",
        Stage::DownloadingAudio => "Audio",
        Stage::Merging => "Merging",
    }
}

/// One colored swatch per Stage seen so far, in order.
fn legend(bands: &[StageBand]) -> Element {
    let mut seen: Vec<Stage> = Vec::new();
    for band in bands {
        if !seen.contains(&band.stage) {
            seen.push(band.stage);
        }
    }
    let mut row = rect()
        .horizontal()
        .spacing(12.)
        .cross_align(Alignment::Center);
    for stage in seen {
        let RGBColor(r, g, b) = band_color(stage);
        row = row.child(
            rect()
                .horizontal()
                .spacing(4.)
                .cross_align(Alignment::Center)
                .child(
                    rect()
                        .width(Size::px(10.))
                        .height(Size::px(10.))
                        .background((r, g, b)),
                )
                .child(label().text(legend_name(stage)).font_size(11.)),
        );
    }
    row.into_element()
}
