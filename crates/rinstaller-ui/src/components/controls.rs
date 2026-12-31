use iced::widget::{Space, button, container, row, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::icons::Icon;
use crate::theme::{
    ACCENT_BLUE, BG_ELEVATED, BG_HOVER, BG_SURFACE, FONT_BODY, FONT_LABEL, FONT_MONO, RADIUS_MD,
    RADIUS_PILL, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style,
    checkbox_pill_style, pill_button_style,
};

pub fn pill_badge<'a, M: 'a>(
    icon: Option<(Icon, Color)>,
    label: impl Into<String>,
    bg: Color,
    fg: Color,
) -> Element<'a, M> {
    let mut r = row![].spacing(6).align_y(Alignment::Center);
    if let Some((ic, ic_color)) = icon {
        r = r.push(ic.render(14.0, ic_color));
    }
    r = r.push(text(label.into()).font(FONT_LABEL).size(11).color(fg));

    container(r)
        .padding([6, 12])
        .style(move |_| card_style(bg, RADIUS_PILL))
        .into()
}

pub fn pill_button<'a, M: Clone + 'a>(
    icon: Option<(Icon, Color)>,
    label: impl Into<String>,
    bg: Color,
    fg: Color,
    hover_bg: Color,
    on_press: Option<M>,
) -> Element<'a, M> {
    let mut r = row![].spacing(8).align_y(Alignment::Center);
    if let Some((ic, ic_color)) = icon {
        r = r.push(ic.render(16.0, ic_color));
    }
    r = r.push(text(label.into()).font(FONT_LABEL).size(12));

    let mut btn = button(r)
        .padding([11, 20])
        .style(pill_button_style(bg, fg, hover_bg));
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

pub fn icon_pill_button<'a, M: Clone + 'a>(
    icon: Icon,
    icon_color: Color,
    bg: Color,
    hover_bg: Color,
    on_press: M,
) -> Element<'a, M> {
    button(
        container(icon.render(16.0, icon_color))
            .width(20)
            .height(20)
            .center_x(20)
            .center_y(20),
    )
    .padding(8)
    .style(pill_button_style(bg, icon_color, hover_bg))
    .on_press(on_press)
    .into()
}

pub fn custom_checkbox<'a, M: Clone + 'a>(
    label: impl Into<String>,
    subtitle: Option<String>,
    checked: bool,
    on_toggle: M,
) -> Element<'a, M> {
    let box_bg = if checked { ACCENT_BLUE } else { BG_ELEVATED };
    let check_box: Element<'a, M> = if checked {
        container(Icon::Check.render(13.0, TEXT_PRIMARY))
            .width(20)
            .height(20)
            .center_x(20)
            .center_y(20)
            .style(move |_| card_style(box_bg, 6.0))
            .into()
    } else {
        container(Space::new(20, 20))
            .width(20)
            .height(20)
            .style(move |_| card_style(box_bg, 6.0))
            .into()
    };

    let text_col = if let Some(sub) = subtitle {
        iced::widget::column![
            text(label.into())
                .font(FONT_LABEL)
                .size(13)
                .color(TEXT_PRIMARY),
            text(sub).font(FONT_BODY).size(12).color(TEXT_MUTED),
        ]
        .spacing(2)
    } else {
        iced::widget::column![
            text(label.into())
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_PRIMARY)
        ]
    };

    button(
        row![check_box, text_col]
            .spacing(12)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([12, 14])
    .style(checkbox_pill_style(checked))
    .on_press(on_toggle)
    .into()
}

pub fn mono_input<'a, M: Clone + 'a>(
    placeholder: &str,
    value: &str,
    on_input: impl Fn(String) -> M + 'a,
) -> Element<'a, M> {
    text_input(placeholder, value)
        .on_input(on_input)
        .font(FONT_MONO)
        .size(13)
        .padding([12, 14])
        .style(crate::theme::text_input_style())
        .width(Length::Fill)
        .into()
}

pub fn scope_option<'a, M: Clone + 'a>(
    title: &'a str,
    subtitle: &'a str,
    selected: bool,
    on_press: M,
) -> Element<'a, M> {
    let fg = if selected {
        TEXT_ON_LIGHT
    } else {
        TEXT_PRIMARY
    };
    let sub_fg = if selected {
        TEXT_ON_LIGHT
    } else {
        TEXT_SECONDARY
    };
    let bg = if selected { ACCENT_BLUE } else { BG_SURFACE };
    let text_fg = if selected { TEXT_PRIMARY } else { fg };
    let sub_color = if selected { TEXT_PRIMARY } else { sub_fg };

    button(
        iced::widget::column![
            text(title).font(FONT_LABEL).size(12).color(text_fg),
            text(subtitle).font(FONT_BODY).size(12).color(sub_color),
        ]
        .spacing(3),
    )
    .width(Length::FillPortion(1))
    .padding([14, 16])
    .style(move |_, status| {
        let active_bg = match status {
            iced::widget::button::Status::Hovered if !selected => BG_HOVER,
            _ => bg,
        };
        iced::widget::button::Style {
            background: Some(iced::Background::Color(active_bg)),
            text_color: text_fg,
            border: iced::Border {
                radius: RADIUS_MD.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    })
    .on_press(on_press)
    .into()
}
