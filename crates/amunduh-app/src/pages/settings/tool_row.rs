//! One Tool in Settings: where it is, which version, how it was found, and a way to choose another binary.
use freya::prelude::*;

use crate::tools_state::use_tools;
use crate::ui;
use amunduh_core::tools::{Tool, ToolSource, ToolStatus};

/// One row per Tool showing its path, version, source, a Choose… button, and — when the user set the path — a Use Auto-Detect button.
#[derive(PartialEq)]
pub(crate) struct ToolRow {
    pub(crate) tool: Tool,
}

fn source_text(source: ToolSource) -> &'static str {
    match source {
        ToolSource::AutoDetect => "Found automatically",
        ToolSource::UserSet => "Set by you",
    }
}

impl Component for ToolRow {
    fn render(&self) -> impl IntoElement {
        let tools = use_tools();
        let colors = use_theme().read().colors.clone();
        let mut error = use_state(|| None::<(String, u64)>);
        let tool = self.tool;

        let generation = tools.generation();
        let status = tools.status(tool);
        let mut children: Vec<Element> = Vec::new();
        let mut header: Vec<Element> = vec![
            label()
                .text(tool.to_string())
                .font_size(15.)
                .font_weight(FontWeight::SEMI_BOLD)
                .width(Size::flex(1.))
                .into_element(),
        ];
        if matches!(
            status,
            ToolStatus::Ready {
                source: ToolSource::UserSet,
                ..
            } | ToolStatus::Invalid {
                source: ToolSource::UserSet,
                ..
            }
        ) {
            header.push(
                Button::new()
                    .on_press(move |_| match tools.forget_user_path(tool) {
                        Ok(()) => error.set(None),
                        Err(message) => error.set(Some((message, tools.generation()))),
                    })
                    .child("Use Auto-Detect")
                    .into_element(),
            );
        }
        header.push(
            Button::new()
                .on_press(move |_| {
                    if let Some(path) = tools.pick(tool) {
                        match tools.choose(tool, &path) {
                            Ok(()) => error.set(None),
                            Err(message) => error.set(Some((message, tools.generation()))),
                        }
                    }
                })
                .child("Choose…")
                .into_element(),
        );
        children.push(
            rect()
                .horizontal()
                .content(Content::Flex)
                .cross_align(Alignment::Center)
                .spacing(8.)
                .children(header)
                .into_element(),
        );

        match &status {
            ToolStatus::Ready {
                path,
                version,
                source,
            } => {
                children.push(
                    label()
                        .text(path.display().to_string())
                        .color(colors.text_secondary)
                        .into_element(),
                );
                children.push(
                    label()
                        .text(format!("{version} · {}", source_text(*source)))
                        .color(colors.text_secondary)
                        .into_element(),
                );
            }
            ToolStatus::Missing => {
                children.push(
                    label()
                        .text("Not found on this computer.")
                        .color(colors.text_secondary)
                        .into_element(),
                );
            }
            ToolStatus::Invalid {
                path,
                source,
                error: message,
            } => {
                children.push(
                    label()
                        .text(path.display().to_string())
                        .color(colors.text_secondary)
                        .into_element(),
                );
                children.push(
                    label()
                        .text(format!(
                            "Doesn't work ({}): {message}",
                            source_text(*source)
                        ))
                        .color(colors.error)
                        .into_element(),
                );
            }
            ToolStatus::DetectionFailed { error: message } => {
                children.push(
                    label()
                        .text(format!("Couldn't check {tool}: {message}"))
                        .color(colors.error)
                        .into_element(),
                );
            }
        }

        if let Some((message, generation_at_error)) = &*error.read()
            && *generation_at_error == generation
        {
            children.push(
                label()
                    .text(message.clone())
                    .color(colors.error)
                    .into_element(),
            );
        }

        rect()
            .vertical()
            .width(Size::fill())
            .padding(12.)
            .corner_radius(ui::CARD_RADIUS)
            .border(Border::new().fill(colors.border).width(1.))
            .spacing(4.)
            .children(children)
            .into_element()
    }
}
