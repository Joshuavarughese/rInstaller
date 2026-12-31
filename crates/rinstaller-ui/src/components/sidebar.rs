use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

use crate::components::controls::{icon_pill_button, pill_badge, pill_button};
use crate::gui::{GuiAppContext, ScreenTab};
use crate::icons::{Icon, app_logo};
use crate::theme::{
    ACCENT_BLUE, ACCENT_CORAL, ACCENT_MINT, ACCENT_YELLOW, BG_BASE, BG_HOVER, BG_SURFACE,
    FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD, RADIUS_PILL, RADIUS_XL, TEXT_MUTED,
    TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style, nav_item_style, pill_button_style,
};

fn control_nav_entries() -> &'static [(ScreenTab, Icon, &'static str)] {
    &[
        (ScreenTab::CurrentInstallation, Icon::PackageCheck, "CURRENT INSTALL"),
        (ScreenTab::Updates, Icon::RefreshCw, "UPDATES"),
        (ScreenTab::Integrity, Icon::ShieldCheck, "INTEGRITY & REPAIR"),
        (ScreenTab::About, Icon::Info, "ABOUT"),
    ]
}

/// Top bar used in the guided Setup Wizard flow (Welcome, Terms, Privacy, Install Setup, Progress).
pub fn view_setup_topbar<'a, M: Clone + 'a>(
    ctx: &'a GuiAppContext,
    active_tab: ScreenTab,
    ui_scale: f32,
    on_select: impl Fn(ScreenTab) -> M + 'a,
    on_switch_control: M,
    on_cycle_scale: M,
    on_close: M,
) -> Element<'a, M> {
    let mut left = row![
        container(app_logo(ctx.app_icon_bytes.as_deref(), 32.0))
            .width(36)
            .height(36)
            .center_x(36)
            .center_y(36)
            .style(|_| card_style(BG_BASE, RADIUS_PILL)),
        text("RINSTALLER").font(FONT_DISPLAY).size(22).color(TEXT_PRIMARY),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if active_tab == ScreenTab::AppDetails {
        left = left.push(pill_button(
            Some((Icon::ArrowLeft, TEXT_PRIMARY)),
            "BACK TO WELCOME",
            BG_BASE,
            TEXT_PRIMARY,
            BG_HOVER,
            Some(on_select(ScreenTab::Welcome)),
        ));
    }

    let right = row![
        pill_badge(
            Some((Icon::Lock, ACCENT_MINT)),
            ctx.key_fingerprint.as_deref().unwrap_or("SHA-256 + Ed25519"),
            BG_BASE,
            TEXT_SECONDARY,
        ),
        button(text(format!("{:.0}%", ui_scale * 100.0)).font(FONT_MONO).size(11))
            .padding([6, 12])
            .style(pill_button_style(BG_BASE, TEXT_SECONDARY, BG_HOVER))
            .on_press(on_cycle_scale),
        pill_button(
            Some((Icon::Sliders, TEXT_PRIMARY)),
            "CONTROL UTILITY",
            BG_BASE,
            TEXT_PRIMARY,
            BG_HOVER,
            Some(on_switch_control),
        ),
        icon_pill_button(Icon::X, TEXT_SECONDARY, BG_BASE, BG_HOVER, on_close),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(
        row![left, Space::with_width(Length::Fill), right]
            .width(Length::Fill)
            .align_y(Alignment::Center),
    )
    .max_width(1152.0)
    .width(Length::Fill)
    .into()
}

/// 248px sidebar used in Control Utility mode (Updates, Integrity & Repair, File Verification, About).
pub fn view_sidebar<'a, M: Clone + 'a>(
    ctx: &'a GuiAppContext,
    active_tab: ScreenTab,
    ui_scale: f32,
    on_select: impl Fn(ScreenTab) -> M + 'a,
    on_switch_setup: M,
    on_cycle_channel: M,
    on_cycle_scale: M,
) -> Element<'a, M> {
    let brand = row![
        container(app_logo(ctx.app_icon_bytes.as_deref(), 40.0))
            .width(40)
            .height(40)
            .center_x(40)
            .center_y(40)
            .style(|_| card_style(BG_BASE, RADIUS_PILL)),
        column![
            text("rINSTALLER").font(FONT_DISPLAY).size(22).color(TEXT_PRIMARY),
            text("Control Utility").font(FONT_BODY).size(12).color(TEXT_MUTED),
        ]
        .spacing(2),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let mut nav_col = column![].spacing(6);
    for &(tab, icon, label) in control_nav_entries() {
        let selected = active_tab == tab
            || (tab == ScreenTab::Updates && active_tab == ScreenTab::UpdateProgress)
            || (tab == ScreenTab::Integrity && active_tab == ScreenTab::UninstallProgress);
        let icon_color = if selected { TEXT_ON_LIGHT } else { TEXT_SECONDARY };
        let mut inner = row![
            icon.render(16.0, icon_color),
            text(label).font(FONT_LABEL).size(12),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        if tab == ScreenTab::Updates && ctx.queued_count > 0 {
            inner = inner.push(Space::with_width(Length::Fill)).push(
                container(
                    text(format!("{}", ctx.queued_count))
                        .font(FONT_MONO)
                        .size(11)
                        .color(TEXT_ON_LIGHT),
                )
                .padding([2, 8])
                .style(|_| card_style(ACCENT_CORAL, RADIUS_PILL)),
            );
        }

        let btn = button(inner)
            .width(Length::Fill)
            .padding([11, 14])
            .style(nav_item_style(selected))
            .on_press(on_select(tab));
        nav_col = nav_col.push(btn);
    }

    let setup_switch = button(
        row![
            Icon::Download.render(15.0, TEXT_SECONDARY),
            text("SETUP WIZARD").font(FONT_LABEL).size(11).color(TEXT_SECONDARY),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([9, 14])
    .style(pill_button_style(BG_SURFACE, TEXT_SECONDARY, BG_HOVER))
    .on_press(on_switch_setup);

    let crypto_badge = container(
        column![
            row![
                Icon::Lock.render(15.0, ACCENT_MINT),
                text("VERIFIED").font(FONT_LABEL).size(12).color(TEXT_PRIMARY),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text(
                ctx.key_fingerprint
                    .as_deref()
                    .unwrap_or("SHA-256 + Ed25519")
            )
            .font(FONT_MONO)
            .size(12)
            .color(TEXT_SECONDARY),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .padding(14)
    .style(|_| card_style(BG_SURFACE, RADIUS_MD));

    let channel_btn = button(text(ctx.channel.to_uppercase()).font(FONT_MONO).size(11))
        .padding([4, 10])
        .style(pill_button_style(BG_SURFACE, TEXT_SECONDARY, BG_HOVER));
    let channel_btn = if ctx.available_channels.len() > 1 {
        channel_btn.on_press(on_cycle_channel)
    } else {
        channel_btn
    };

    let footer = row![
        text(format!("v{}", env!("CARGO_PKG_VERSION")))
            .font(FONT_MONO)
            .size(12)
            .color(TEXT_MUTED),
        Space::with_width(Length::Fill),
        button(text(format!("{:.0}%", ui_scale * 100.0)).font(FONT_MONO).size(11))
            .padding([4, 8])
            .style(pill_button_style(BG_SURFACE, TEXT_SECONDARY, BG_HOVER))
            .on_press(on_cycle_scale),
        channel_btn,
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let content = column![
        column![brand, nav_col].spacing(24),
        Space::with_height(Length::Fill),
        column![setup_switch, crypto_badge, footer].spacing(10),
    ]
    .spacing(12)
    .height(Length::Fill);

    container(content)
        .width(248)
        .height(Length::Fill)
        .padding(18)
        .style(|_| card_style(BG_BASE, RADIUS_XL))
        .into()
}

/// Compact top bar for Control Utility mode when viewport width < 920px.
pub fn view_compact_topbar<'a, M: Clone + 'a>(
    active_tab: ScreenTab,
    on_select: impl Fn(ScreenTab) -> M + 'a,
    on_switch_setup: M,
) -> Element<'a, M> {
    let mut pills = row![
        container(Icon::Box.render(16.0, TEXT_PRIMARY))
            .width(32)
            .height(32)
            .center_x(32)
            .center_y(32)
            .style(|_| card_style(ACCENT_BLUE, RADIUS_PILL)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    for &(tab, icon, label) in control_nav_entries() {
        let selected = active_tab == tab;
        let ic_color = if selected { TEXT_ON_LIGHT } else { TEXT_SECONDARY };
        pills = pills.push(
            button(
                row![icon.render(14.0, ic_color), text(label).font(FONT_LABEL).size(11)]
                    .spacing(6)
                    .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .style(nav_item_style(selected))
            .on_press(on_select(tab)),
        );
    }

    pills = pills.push(
        button(text("SETUP").font(FONT_LABEL).size(11))
            .padding([8, 12])
            .style(pill_button_style(BG_SURFACE, TEXT_SECONDARY, BG_HOVER))
            .on_press(on_switch_setup),
    );

    container(scrollable(pills).direction(scrollable::Direction::Horizontal(
        scrollable::Scrollbar::new().width(0).scroller_width(0),
    )))
    .width(Length::Fill)
    .padding(10)
    .style(|_| card_style(BG_BASE, RADIUS_XL))
    .into()
}
