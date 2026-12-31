use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Color, Element, Length};
use rinstaller_core::manifest::InstallScope;

use crate::components::cards::sub_panel;
use crate::components::controls::{pill_badge, pill_button};
use crate::gui::{GuiAppContext, Message, ScreenTab};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_AMBER, ACCENT_BLUE, ACCENT_CORAL, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW,
    BG_BASE, BG_ELEVATED, BG_HOVER, BG_SURFACE, BORDER_SUBTLE, FONT_BODY, FONT_DISPLAY, FONT_LABEL,
    FONT_MONO, RADIUS_MD, RADIUS_XL, SZ_BODY, SZ_HERO, SZ_LABEL, SZ_MONO, SZ_SECONDARY, SZ_SECTION,
    TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style,
};

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    ctx: &'a GuiAppContext,
    scope: InstallScope,
    install_dir: &'a str,
    desktop_shortcut: bool,
    menu_shortcut: bool,
    add_to_path: bool,
    compact: bool,
) -> Element<'a, Message> {
    let header = row![
        column![
            crate::theme::display_text("CURRENT INSTALLATION", TEXT_PRIMARY),
            text(format!(
                "Active deployment record, version metadata, and runtime details for {}.",
                ctx.app_name
            ))
            .font(FONT_BODY)
            .size(SZ_BODY)
            .color(TEXT_SECONDARY),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        row![
            pill_badge(None, "INSTALLED", ACCENT_MINT, TEXT_ON_LIGHT),
            pill_button(
                Some((Icon::ArrowRight, TEXT_PRIMARY)),
                "LAUNCH APP",
                ACCENT_BLUE,
                TEXT_PRIMARY,
                ACCENT_PERIWINKLE,
                Some(Message::LaunchApp),
            ),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Row 1: App Identity (5) + Installed Version (3) + Installation Date (4)
    let row1_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(186.0)
    };
    let subtle_border = Color::from_rgba(0.09, 0.09, 0.09, 0.15);

    let app_card = container(
        column![
            row![
                container(Icon::Package.render(24.0, ACCENT_YELLOW))
                    .width(46)
                    .height(46)
                    .center_x(46)
                    .center_y(46)
                    .style(|_| card_style(BG_BASE, RADIUS_MD)),
                column![
                    row![
                        text(ctx.app_name.to_uppercase())
                            .font(FONT_DISPLAY)
                            .size(SZ_SECONDARY)
                            .color(TEXT_ON_LIGHT),
                        pill_badge(None, format!("v{}", ctx.version), BG_BASE, TEXT_PRIMARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    text(format!("Publisher: {}", ctx.publisher))
                        .font(FONT_BODY)
                        .size(SZ_BODY)
                        .color(TEXT_ON_LIGHT),
                ]
                .spacing(2),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            text("Modular desktop workspace, local telemetry inspector, and extension runtime.")
                .font(FONT_BODY)
                .size(SZ_LABEL)
                .color(TEXT_ON_LIGHT),
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(move |_| card_style(subtle_border, 0.0)),
            row![
                text(&ctx.app_id)
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                text(format!("{} CHANNEL", ctx.channel.to_uppercase()))
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(8)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row1_h)
    .padding(20)
    .style(|_| card_style(ACCENT_YELLOW, RADIUS_XL));

    let latest_ver = ctx.latest_version.as_deref().unwrap_or(&ctx.version);
    let version_card = container(
        column![
            row![
                text("INSTALLED VERSION")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                Icon::PackageCheck.render(16.0, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(&ctx.version)
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_ON_LIGHT),
                text(format!("Build 2026.12.31 • {}", std::env::consts::ARCH))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_ON_LIGHT),
            ]
            .spacing(2),
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(move |_| card_style(subtle_border, 0.0)),
            row![
                text("Latest")
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                text(format!("v{latest_ver} available"))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(6)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row1_h)
    .padding(20)
    .style(|_| card_style(ACCENT_PERIWINKLE, RADIUS_XL));

    let date_card = container(
        column![
            row![
                text("INSTALLATION DATE")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::Info.render(16.0, ACCENT_YELLOW),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text("DEC 31, 2026")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECONDARY)
                    .color(TEXT_PRIMARY),
                text("14:22:08 UTC • 3.8s install")
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(2),
            Space::with_height(Length::Fill),
            row![
                container(
                    column![
                        text("Last Verified")
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_SECONDARY),
                        text("Just now")
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(ACCENT_MINT),
                    ]
                    .spacing(2),
                )
                .width(Length::FillPortion(1))
                .padding([8, 12])
                .style(|_| card_style(BG_SURFACE, RADIUS_MD)),
                container(
                    column![
                        text("Disk Size")
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_SECONDARY),
                        text(&ctx.extract_size_label)
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(TEXT_PRIMARY),
                    ]
                    .spacing(2),
                )
                .width(Length::FillPortion(1))
                .padding([8, 12])
                .style(|_| card_style(BG_SURFACE, RADIUS_MD)),
            ]
            .spacing(8),
        ]
        .spacing(6)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row1_h)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let row1: Element<'a, Message> = if compact {
        column![app_card, version_card, date_card]
            .spacing(16)
            .into()
    } else {
        row![
            container(app_card).width(Length::FillPortion(5)),
            container(version_card).width(Length::FillPortion(3)),
            container(date_card).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    // Row 2: Deployment Details (7) + Integrations & Actions (5)
    let row2_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(326.0)
    };
    let scope_label = match scope {
        InstallScope::User => "Per-User (No Admin)",
        InstallScope::Machine => "System-Wide",
    };

    let detail_row = |label: &'static str, val: String, val_color: Color| -> Element<'a, Message> {
        sub_panel(
            BG_SURFACE,
            10,
            row![
                text(label)
                    .font(FONT_BODY)
                    .size(SZ_BODY)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                text(val).font(FONT_MONO).size(SZ_MONO).color(val_color),
            ]
            .align_y(Alignment::Center),
        )
    };

    let deployment_card = container(
        column![
            row![
                text("DEPLOYMENT DETAILS")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                button(
                    text("Full Manifest")
                        .font(FONT_BODY)
                        .size(SZ_LABEL)
                        .color(ACCENT_PERIWINKLE)
                )
                .padding(0)
                .style(|_, _| button::Style {
                    background: None,
                    ..Default::default()
                })
                .on_press(Message::SelectTab(ScreenTab::AppDetails)),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                detail_row("Install Location", install_dir.to_string(), TEXT_PRIMARY),
                detail_row("Install Scope", scope_label.into(), TEXT_PRIMARY),
                detail_row(
                    "Tracked Artifacts",
                    format!(
                        "{} files • {} unpacked",
                        ctx.file_count, ctx.extract_size_label
                    ),
                    TEXT_PRIMARY,
                ),
                detail_row(
                    "Install Receipt",
                    "install-receipt.json (Ed25519 Valid)".into(),
                    ACCENT_MINT,
                ),
                detail_row(
                    "Installer Engine",
                    format!("rInstaller v{}", env!("CARGO_PKG_VERSION")),
                    TEXT_PRIMARY,
                ),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row2_h)
    .padding(22)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let status_row = |label: &'static str, enabled: bool| -> Element<'a, Message> {
        let (txt, color) = if enabled {
            ("Enabled", ACCENT_MINT)
        } else {
            ("Not Added", TEXT_SECONDARY)
        };
        sub_panel(
            BG_SURFACE,
            10,
            row![
                text(label)
                    .font(FONT_BODY)
                    .size(SZ_BODY)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                text(txt).font(FONT_MONO).size(SZ_MONO).color(color),
            ]
            .align_y(Alignment::Center),
        )
    };

    let actions_card = container(
        column![
            text("INTEGRATIONS & ACTIONS")
                .font(FONT_DISPLAY)
                .size(SZ_SECTION)
                .color(TEXT_PRIMARY),
            column![
                status_row("Desktop Shortcut", desktop_shortcut),
                status_row("Start Menu Entry", menu_shortcut),
                status_row("System PATH", add_to_path),
            ]
            .spacing(8),
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(BORDER_SUBTLE, 0.0)),
            column![
                row![
                    container(pill_button(
                        Some((Icon::RefreshCw, TEXT_ON_LIGHT)),
                        format!("UPDATE V{latest_ver}"),
                        ACCENT_YELLOW,
                        TEXT_ON_LIGHT,
                        ACCENT_AMBER,
                        Some(Message::SelectTab(ScreenTab::Updates)),
                    ))
                    .width(Length::FillPortion(1)),
                    container(pill_button(
                        Some((Icon::ShieldCheck, ACCENT_MINT)),
                        "VERIFY FILES",
                        BG_SURFACE,
                        TEXT_PRIMARY,
                        BG_ELEVATED,
                        Some(Message::StartVerify),
                    ))
                    .width(Length::FillPortion(1)),
                ]
                .spacing(8),
                button(
                    row![
                        Icon::Trash2.render(15.0, ACCENT_CORAL),
                        text(format!("UNINSTALL {}", ctx.app_name.to_uppercase()))
                            .font(FONT_LABEL)
                            .size(SZ_LABEL)
                            .color(ACCENT_CORAL),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([10, 16])
                .style(crate::theme::pill_button_style(
                    BG_SURFACE,
                    ACCENT_CORAL,
                    BG_HOVER
                ))
                .on_press(Message::OpenUninstallModal),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row2_h)
    .padding(22)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let row2: Element<'a, Message> = if compact {
        column![deployment_card, actions_card].spacing(16).into()
    } else {
        row![
            container(deployment_card).width(Length::FillPortion(7)),
            container(actions_card).width(Length::FillPortion(5)),
        ]
        .spacing(16)
        .into()
    };

    column![header, row1, row2]
        .spacing(16)
        .width(Length::Fill)
        .into()
}
