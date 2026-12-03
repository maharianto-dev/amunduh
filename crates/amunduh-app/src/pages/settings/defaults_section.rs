//! Settings: the Defaults applied to new Downloads (Format Choice, Download Directory and Filename Template).
use amunduh_core::default_format::DefaultFormat;
use amunduh_core::filename_template::PreviewData;
use freya::prelude::*;

use crate::settings_state::use_settings;
use crate::template_builder::TemplateBuilder;
use crate::ui;
use crate::use_toasts;

/// Default Format Choice, Download Directory and Filename Template.
#[derive(PartialEq)]
pub(crate) struct DefaultsSection;

impl Component for DefaultsSection {
    fn render(&self) -> impl IntoElement {
        let settings = use_settings();
        let toasts = use_toasts();
        let colors = use_theme().read().colors.clone();
        let current = settings.current();
        let selected = DefaultFormat::from_choice(&current.format);

        // Empty only when startup found neither a Downloads nor a home folder.
        let dir_text = if current.download_dir.as_os_str().is_empty() {
            "Not chosen yet".to_string()
        } else {
            current.download_dir.display().to_string()
        };

        let segments: Vec<Element> = DefaultFormat::ALL
            .into_iter()
            .map(|format| {
                ButtonSegment::new()
                    .selected(selected == Some(format))
                    .on_press(move |_| {
                        if let Err(message) = settings.set_format(format) {
                            toasts.push_error(message);
                        }
                    })
                    .child(format.label())
                    .into_element()
            })
            .collect();

        let filename_builder = TemplateBuilder {
            initial: current.filename_template.clone(),
            preview: PreviewData::sample(),
            on_change: EventHandler::new(move |template| {
                if let Err(message) = settings.set_filename_template(template) {
                    toasts.push_error(message);
                }
            }),
        }
        .into_element();

        ui::section_card(
            &colors,
            "Defaults",
            vec![
                ui::muted(
                    &colors,
                    "New downloads use these unless you change them for that download.",
                ),
                rect()
                    .vertical()
                    .spacing(6.)
                    .children([
                        ui::sub_heading(&colors, "Format"),
                        SegmentedButton::new().children(segments).into_element(),
                    ])
                    .into_element(),
                rect()
                    .vertical()
                    .spacing(6.)
                    .children([
                        ui::sub_heading(&colors, "Download Directory"),
                        rect()
                            .horizontal()
                            .content(Content::Flex)
                            .cross_align(Alignment::Center)
                            .spacing(8.)
                            .children([
                                label().text(dir_text).width(Size::flex(1.)).into_element(),
                                Button::new()
                                    .on_press(move |_| {
                                        if let Err(message) = settings.browse_download_dir() {
                                            toasts.push_error(message);
                                        }
                                    })
                                    .child("Browse…")
                                    .into_element(),
                            ])
                            .into_element(),
                    ])
                    .into_element(),
                rect()
                    .vertical()
                    .spacing(6.)
                    .children([ui::sub_heading(&colors, "Filename"), filename_builder])
                    .into_element(),
            ],
        )
    }
}
