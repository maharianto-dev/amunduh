//! Settings: the Defaults applied to new Downloads (Format Choice, Download Directory and Filename Template).
use amunduh_core::default_format::DefaultFormat;
use amunduh_core::filename_template::PreviewData;
use freya::prelude::*;

use crate::settings_state::use_settings;
use crate::template_builder::TemplateBuilder;
use crate::use_toasts;

/// Default Format Choice, Download Directory and Filename Template.
#[derive(PartialEq)]
pub(crate) struct DefaultsSection;

impl Component for DefaultsSection {
    fn render(&self) -> impl IntoElement {
        let settings = use_settings();
        let toasts = use_toasts();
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

        let children: Vec<Element> = vec![
            label().text("Defaults").font_size(18.).into_element(),
            label()
                .text("New downloads use these unless you change them for that download.")
                .into_element(),
            label().text("Format").font_size(16.).into_element(),
            SegmentedButton::new().children(segments).into_element(),
            label()
                .text("Download Directory")
                .font_size(16.)
                .into_element(),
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
            label().text("Filename").font_size(16.).into_element(),
            filename_builder,
        ];
        rect()
            .vertical()
            .spacing(8.)
            .children(children)
            .into_element()
    }
}
