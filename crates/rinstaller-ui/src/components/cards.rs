use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Color, Element, Length};

use crate::icons::Icon;
use crate::theme::{
    FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD, RADIUS_XL, TEXT_PRIMARY,
    TEXT_SECONDARY, card_style,
};

pub fn bento_card<'a, M: 'a>(
    bg: Color,
    padding: u16,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    container(content)
        .width(Length::Fill)
        .padding(padding)
        .style(move |_| card_style(bg, RADIUS_XL))
        .into()
}

pub fn sub_panel<'a, M: 'a>(
    bg: Color,
    padding: u16,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    container(content)
        .width(Length::Fill)
        .padding(padding)
        .style(move |_| card_style(bg, RADIUS_MD))
        .into()
}

pub fn page_header<'a, M: 'a>(
    title: &'a str,
    subtitle: impl Into<String>,
    right_widget: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let left = column![
        text(title).font(FONT_DISPLAY).size(32).color(TEXT_PRIMARY),
        text(subtitle.into())
            .font(FONT_BODY)
            .size(15)
            .color(TEXT_SECONDARY),
    ]
    .spacing(4);

    let mut r = row![left, Space::with_width(Length::Fill)].align_y(Alignment::Center);
    if let Some(w) = right_widget {
        r = r.push(w);
    }
    r.width(Length::Fill).into()
}

#[allow(clippy::too_many_arguments)]
pub fn metric_card<'a, M: 'a>(
    label: &'a str,
    icon: Icon,
    icon_color: Color,
    metric: impl Into<String>,
    sub: impl Into<String>,
    bg: Color,
    fg: Color,
    sub_fg: Color,
) -> Element<'a, M> {
    bento_card(
        bg,
        22,
        column![
            row![
                text(label).font(FONT_LABEL).size(12).color(sub_fg),
                Space::with_width(Length::Fill),
                icon.render(18.0, icon_color),
            ]
            .align_y(Alignment::Center),
            row![
                text(metric.into()).font(FONT_DISPLAY).size(34).color(fg),
                text(sub.into()).font(FONT_MONO).size(12).color(sub_fg),
            ]
            .spacing(8)
            .align_y(Alignment::End),
        ]
        .spacing(12),
    )
}
