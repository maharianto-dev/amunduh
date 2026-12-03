//! Settings: Appearance (Theme) and Troubleshooting (Log level).
use amunduh_core::settings::{LogLevel, Theme as AppTheme};
use freya::prelude::*;

use crate::settings_state::use_settings;
use crate::ui;
use crate::use_toasts;

const THEMES: [(AppTheme, &str); 3] = [
    (AppTheme::System, "System"),
    (AppTheme::Dark, "Dark"),
    (AppTheme::Light, "Light"),
];

const LOG_LEVELS: [(LogLevel, &str); 2] = [(LogLevel::Info, "Info"), (LogLevel::Debug, "Debug")];

/// The Appearance (Theme) and Troubleshooting (Log level) sections.
#[derive(PartialEq)]
pub(crate) struct AppearanceSection;

impl Component for AppearanceSection {
    fn render(&self) -> impl IntoElement {
        let settings = use_settings();
        let toasts = use_toasts();
        let colors = use_theme().read().colors.clone();
        let current = settings.current();

        let themes: Vec<Element> = THEMES
            .into_iter()
            .map(|(theme, text)| {
                ButtonSegment::new()
                    .selected(current.theme == theme)
                    .on_press(move |_| {
                        if let Err(message) = settings.set_theme(theme) {
                            toasts.push_error(message);
                        }
                    })
                    .child(text)
                    .into_element()
            })
            .collect();
        let levels: Vec<Element> = LOG_LEVELS
            .into_iter()
            .map(|(level, text)| {
                ButtonSegment::new()
                    .selected(current.log_level == level)
                    .on_press(move |_| {
                        if let Err(message) = settings.set_log_level(level) {
                            toasts.push_error(message);
                        }
                    })
                    .child(text)
                    .into_element()
            })
            .collect();

        let card_a = ui::section_card(
            &colors,
            "Appearance",
            vec![
                rect()
                    .vertical()
                    .spacing(6.)
                    .children([
                        ui::sub_heading(&colors, "Theme"),
                        ui::muted(
                            &colors,
                            "System follows your operating system's light or dark setting.",
                        ),
                        SegmentedButton::new().children(themes).into_element(),
                    ])
                    .into_element(),
            ],
        );
        let card_b = ui::section_card(
            &colors,
            "Troubleshooting",
            vec![
                rect()
                    .vertical()
                    .spacing(6.)
                    .children([
                        ui::sub_heading(&colors, "Log level"),
                        ui::muted(
                            &colors,
                            "Debug writes more detail to the log files, for troubleshooting.",
                        ),
                        SegmentedButton::new().children(levels).into_element(),
                    ])
                    .into_element(),
            ],
        );

        rect()
            .vertical()
            .width(Size::fill())
            .spacing(ui::PAGE_GAP)
            .children([card_a, card_b])
            .into_element()
    }
}
