use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Color, Element, Length};
use rinstaller_core::manifest::LegalSection;

use crate::components::controls::pill_button;
use crate::gui::{GuiAppContext, Message, ScreenTab};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_AMBER, ACCENT_MINT, ACCENT_TEAL, ACCENT_YELLOW, BG_BASE, BG_HOVER, BG_SURFACE,
    BORDER_SUBTLE, FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_PILL, RADIUS_XL,
    TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style, pill_button_style, scrollable_style,
};

pub fn view_terms<'a>(ctx: &'a GuiAppContext) -> Element<'a, Message> {
    view_legal_doc(
        ctx,
        "TERMS & CONDITIONS",
        ctx.terms_effective_date
            .as_deref()
            .unwrap_or("Effective December 31, 2026"),
        "LEGAL AGREEMENT",
        ACCENT_YELLOW,
        ACCENT_AMBER,
        ScreenTab::Welcome,
        &ctx.terms_sections,
    )
}

pub fn view_privacy<'a>(ctx: &'a GuiAppContext) -> Element<'a, Message> {
    view_legal_doc(
        ctx,
        "PRIVACY POLICY",
        ctx.privacy_updated_date
            .as_deref()
            .unwrap_or("Last Updated December 31, 2026"),
        "LOCAL FIRST",
        ACCENT_MINT,
        ACCENT_TEAL,
        ScreenTab::Terms,
        &ctx.privacy_sections,
    )
}

#[allow(clippy::too_many_arguments)]
fn view_legal_doc<'a>(
    ctx: &'a GuiAppContext,
    title: &'a str,
    date_label: &'a str,
    badge: &'a str,
    accent: Color,
    accent_hover: Color,
    back_tab: ScreenTab,
    sections: &'a [LegalSection],
) -> Element<'a, Message> {
    let back_btn = button(
        container(Icon::ArrowLeft.render(20.0, TEXT_PRIMARY))
            .width(44)
            .height(44)
            .center_x(44)
            .center_y(44),
    )
    .padding(0)
    .style(pill_button_style(BG_BASE, TEXT_PRIMARY, BG_SURFACE))
    .on_press(Message::SelectTab(back_tab));

    let header = row![
        row![
            back_btn,
            column![
                text(title).font(FONT_DISPLAY).size(32).color(TEXT_PRIMARY),
                text(format!(
                    "{} v{} • {} • {}",
                    ctx.app_name, ctx.version, ctx.publisher, date_label
                ))
                .font(FONT_MONO)
                .size(13)
                .color(TEXT_SECONDARY),
            ]
            .spacing(4),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        Space::with_width(Length::Fill),
        container(text(badge).font(FONT_LABEL).size(12).color(TEXT_ON_LIGHT))
            .padding([8, 16])
            .style(move |_| card_style(accent, RADIUS_PILL)),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let mut doc_col = column![].spacing(18).padding(iced::Padding {
        right: 16.0,
        ..Default::default()
    });
    if sections.is_empty() {
        doc_col = doc_col.push(
            text("No custom document provided. Standard MIT / local-first defaults apply.")
                .font(FONT_BODY)
                .size(15)
                .color(TEXT_SECONDARY),
        );
    } else {
        for (idx, sec) in sections.iter().enumerate() {
            if idx > 0 {
                doc_col = doc_col.push(
                    container(Space::new(Length::Fill, 1))
                        .width(Length::Fill)
                        .height(1)
                        .style(|_| card_style(BORDER_SUBTLE, 0.0)),
                );
            }
            doc_col = doc_col.push(
                column![
                    text(sec.title.to_uppercase())
                        .font(FONT_DISPLAY)
                        .size(16)
                        .color(TEXT_PRIMARY),
                    text(&sec.body)
                        .font(FONT_BODY)
                        .size(13)
                        .color(TEXT_SECONDARY),
                ]
                .spacing(8),
            );
        }
    }

    let body_card = container(
        scrollable(doc_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(scrollable_style()),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let footer = row![
        Space::with_width(Length::Fill),
        pill_button(
            None,
            "DECLINE",
            BG_BASE,
            TEXT_PRIMARY,
            BG_HOVER,
            Some(Message::DeclineTerms),
        ),
        pill_button(
            None,
            "ACCEPT",
            accent,
            TEXT_ON_LIGHT,
            accent_hover,
            Some(Message::AcceptTerms),
        ),
    ]
    .spacing(12)
    .width(Length::Fill);

    column![header, body_card, footer]
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
