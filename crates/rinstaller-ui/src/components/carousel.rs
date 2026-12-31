use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length};
use rinstaller_core::manifest::HighlightCard;

use crate::components::controls::{icon_pill_button, pill_badge};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_TEAL, ACCENT_YELLOW, BG_BASE, BG_HOVER, BG_SURFACE,
    FONT_BODY, FONT_DISPLAY, FONT_MONO, RADIUS_XL, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY,
    TEXT_SECONDARY, card_style,
};

pub fn view_highlight_carousel<'a, M: Clone + 'a>(
    highlights: &'a [HighlightCard],
    idx: usize,
    on_prev: M,
    on_next: M,
) -> Element<'a, M> {
    let content: Element<'a, M> = if let Some(card) = highlights.get(idx) {
        let cat_bg = match card.category.to_ascii_lowercase().as_str() {
            "performance" => ACCENT_YELLOW,
            "security" => ACCENT_MINT,
            "workflow" => ACCENT_PERIWINKLE,
            _ => ACCENT_TEAL,
        };
        let count_str = format!("{:02} / {:02}", idx + 1, highlights.len());

        column![
            row![
                pill_badge(
                    Some((Icon::Sparkles, TEXT_ON_LIGHT)),
                    &card.category,
                    cat_bg,
                    TEXT_ON_LIGHT
                ),
                Space::with_width(Length::Fill),
                text(count_str).font(FONT_MONO).size(12).color(TEXT_MUTED),
                icon_pill_button(
                    Icon::ChevronLeft,
                    TEXT_PRIMARY,
                    BG_SURFACE,
                    BG_HOVER,
                    on_prev
                ),
                icon_pill_button(
                    Icon::ChevronRight,
                    TEXT_PRIMARY,
                    BG_SURFACE,
                    BG_HOVER,
                    on_next
                ),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text(&card.title)
                .font(FONT_DISPLAY)
                .size(22)
                .color(TEXT_PRIMARY),
            text(&card.description)
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(10)
        .into()
    } else {
        column![
            pill_badge(Some((Icon::Layers, TEXT_ON_LIGHT)), "WHAT'S INCLUDED", ACCENT_TEAL, TEXT_ON_LIGHT),
            text("Zero-Admin User Installs & Delta Updates")
                .font(FONT_DISPLAY)
                .size(22)
                .color(TEXT_PRIMARY),
            text("Incremental HTTP Range downloads skip unchanged files with SHA-256 + Ed25519 receipt verification.")
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(10)
        .into()
    };

    container(content)
        .width(Length::Fill)
        .padding(22)
        .style(|_| card_style(BG_BASE, RADIUS_XL))
        .into()
}
