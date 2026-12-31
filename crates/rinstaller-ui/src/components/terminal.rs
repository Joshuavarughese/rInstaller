use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length};

use crate::theme::{
    ACCENT_CORAL, ACCENT_MINT, ACCENT_YELLOW, BG_BASE, BG_SURFACE, BORDER_SUBTLE, FONT_LABEL,
    FONT_MONO, RADIUS_PILL, RADIUS_XL, TEXT_SECONDARY, card_bordered_style, card_style,
};

pub fn view_terminal_panel<'a, M: 'a>(
    title: &'static str,
    log_name: &'static str,
    logs: &'a [String],
) -> Element<'a, M> {
    let dots = row![
        container(Space::new(10, 10))
            .width(10)
            .height(10)
            .style(|_| card_style(ACCENT_CORAL, RADIUS_PILL)),
        container(Space::new(10, 10))
            .width(10)
            .height(10)
            .style(|_| card_style(ACCENT_YELLOW, RADIUS_PILL)),
        container(Space::new(10, 10))
            .width(10)
            .height(10)
            .style(|_| card_style(ACCENT_MINT, RADIUS_PILL)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let header_bar = container(
        row![
            row![
                dots,
                text(title).font(FONT_LABEL).size(12).color(TEXT_SECONDARY)
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            Space::with_width(Length::Fill),
            text(log_name)
                .font(FONT_MONO)
                .size(12)
                .color(TEXT_SECONDARY),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 16])
    .style(|_| card_style(BG_SURFACE, 0.0));

    let divider = container(Space::new(Length::Fill, 1))
        .width(Length::Fill)
        .height(1)
        .style(|_| card_style(BORDER_SUBTLE, 0.0));

    let mut lines = column![].spacing(4);
    for line in logs.iter().rev().take(6).rev() {
        let color = if line.contains("VERIFY") || line.contains("OK") || line.contains("[done]") {
            ACCENT_MINT
        } else if line.contains("extracting")
            || line.contains("...")
            || line.contains("Downloading")
        {
            ACCENT_YELLOW
        } else if line.contains("error") || line.contains("MISMATCH") {
            ACCENT_CORAL
        } else {
            TEXT_SECONDARY
        };
        lines = lines.push(text(line).font(FONT_MONO).size(13).color(color));
    }

    let body = container(lines).width(Length::Fill).padding(16);

    container(column![header_bar, divider, body])
        .width(Length::Fill)
        .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL))
        .into()
}
