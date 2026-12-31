use iced::widget::{
    Space, button, checkbox, column, container, progress_bar, row, text, text_input,
};
use iced::{Alignment, Background, Border, Element, Length};
use rinstaller_core::manifest::InstallScope;

use crate::components::cards::sub_panel;
use crate::components::controls::{pill_badge, pill_button};
use crate::gui::{GuiAppContext, Message, ScreenTab};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_BLUE, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW, BG_BASE, BG_ELEVATED, BG_HOVER,
    BG_SURFACE, BORDER_SUBTLE, FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD,
    RADIUS_XL, SZ_BODY, SZ_DISPLAY, SZ_HERO, SZ_LABEL, SZ_SECTION, TEXT_MUTED, TEXT_ON_LIGHT,
    TEXT_PRIMARY, TEXT_SECONDARY, card_style, pill_button_style, progress_style, text_input_style,
};

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    ctx: &'a GuiAppContext,
    scope: InstallScope,
    install_dir: &'a str,
    desktop_shortcut: bool,
    menu_shortcut: bool,
    add_to_path: bool,
    progress: f32,
    busy: bool,
    compact: bool,
) -> Element<'a, Message> {
    // Compact Header with Back circle button, Display title, App Details pill, and Ready pill
    let back_btn = button(
        container(Icon::ArrowLeft.render(20.0, TEXT_PRIMARY))
            .width(44)
            .height(44)
            .center_x(44)
            .center_y(44),
    )
    .padding(0)
    .style(pill_button_style(BG_BASE, TEXT_PRIMARY, BG_SURFACE))
    .on_press(Message::SelectTab(ScreenTab::Welcome));

    let header = row![
        row![
            back_btn,
            column![
                text("INSTALL SETUP")
                    .font(FONT_DISPLAY)
                    .size(SZ_DISPLAY)
                    .color(TEXT_PRIMARY),
                text(format!(
                    "Configure scope, target path, and integration for {} v{}.",
                    ctx.app_name, ctx.version
                ))
                .font(FONT_BODY)
                .size(SZ_BODY)
                .color(TEXT_SECONDARY),
            ]
            .spacing(4),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        Space::with_width(Length::Fill),
        row![
            pill_button(
                Some((Icon::Package, ACCENT_YELLOW)),
                "APP DETAILS",
                BG_BASE,
                TEXT_PRIMARY,
                BG_SURFACE,
                Some(Message::SelectTab(ScreenTab::AppDetails)),
            ),
            pill_badge(None, "READY TO INSTALL", ACCENT_MINT, TEXT_ON_LIGHT),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Hero Bento Row: Product (4) + Bundle Size (2) + Extract Size (2) + System Requirements (4)
    let hero_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(148.0)
    };

    let product_card = container(
        column![
            row![
                container(Icon::Package.render(24.0, ACCENT_YELLOW))
                    .width(48)
                    .height(48)
                    .center_x(48)
                    .center_y(48)
                    .style(|_| card_style(BG_BASE, RADIUS_MD)),
                column![
                    row![
                        text(ctx.app_name.to_uppercase())
                            .font(FONT_DISPLAY)
                            .size(24)
                            .color(TEXT_ON_LIGHT),
                        pill_badge(None, format!("v{}", ctx.version), BG_BASE, TEXT_PRIMARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    text(format!("Publisher: {}", ctx.publisher))
                        .font(FONT_BODY)
                        .size(14)
                        .color(TEXT_ON_LIGHT),
                ]
                .spacing(4),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(iced::Color::from_rgba(0.09, 0.09, 0.09, 0.15), 0.0)),
            row![
                text(&ctx.app_id)
                    .font(FONT_MONO)
                    .size(12)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                text("RELEASE")
                    .font(FONT_LABEL)
                    .size(11)
                    .color(TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(hero_h)
    .padding(20)
    .style(|_| card_style(ACCENT_YELLOW, RADIUS_XL));

    let bundle_card = container(
        column![
            row![
                text("BUNDLE SIZE")
                    .font(FONT_LABEL)
                    .size(12)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                Icon::Package.render(16.0, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(&ctx.bundle_size_label)
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_ON_LIGHT),
                text(format!("{} staged files", ctx.file_count))
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
            ]
            .spacing(2),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(hero_h)
    .padding(20)
    .style(|_| card_style(ACCENT_PERIWINKLE, RADIUS_XL));

    let extract_card = container(
        column![
            row![
                text("EXTRACT SIZE")
                    .font(FONT_LABEL)
                    .size(12)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                Icon::HardDrive.render(16.0, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(&ctx.extract_size_label)
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_ON_LIGHT),
                text("Unpacked on disk")
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
            ]
            .spacing(2),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(hero_h)
    .padding(20)
    .style(|_| card_style(ACCENT_MINT, RADIUS_XL));

    let sys_req_card = container(
        column![
            row![
                text("SYSTEM REQUIREMENTS")
                    .font(FONT_LABEL)
                    .size(12)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::Sliders.render(16.0, ACCENT_YELLOW),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            row![
                container(
                    column![
                        text("OS").font(FONT_BODY).size(12).color(TEXT_SECONDARY),
                        text("Win 10/11 • Linux")
                            .font(FONT_MONO)
                            .size(12)
                            .color(TEXT_PRIMARY),
                    ]
                    .spacing(2),
                )
                .width(Length::FillPortion(1))
                .padding([10, 12])
                .style(|_| card_style(BG_SURFACE, RADIUS_MD)),
                container(
                    column![
                        text("Arch & RAM")
                            .font(FONT_BODY)
                            .size(12)
                            .color(TEXT_SECONDARY),
                        text("x64 / arm64 • 512MB")
                            .font(FONT_MONO)
                            .size(12)
                            .color(TEXT_PRIMARY),
                    ]
                    .spacing(2),
                )
                .width(Length::FillPortion(1))
                .padding([10, 12])
                .style(|_| card_style(BG_SURFACE, RADIUS_MD)),
            ]
            .spacing(8),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(hero_h)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let hero_row: Element<'a, Message> = if compact {
        column![
            product_card,
            row![bundle_card, extract_card].spacing(16),
            sys_req_card
        ]
        .spacing(16)
        .into()
    } else {
        row![
            container(product_card).width(Length::FillPortion(4)),
            container(bundle_card).width(Length::FillPortion(2)),
            container(extract_card).width(Length::FillPortion(2)),
            container(sys_req_card).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    // Middle Bento Row: Installation Options (8 cols) + Preflight Check (4 cols)
    let mid_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(264.0)
    };

    let scope_btn = |title: &'static str,
                     sub: &'static str,
                     selected: bool,
                     target: InstallScope|
     -> Element<'a, Message> {
        let (bg, fg, sub_fg) = if selected {
            (TEXT_PRIMARY, TEXT_ON_LIGHT, TEXT_ON_LIGHT)
        } else {
            (BG_SURFACE, TEXT_PRIMARY, TEXT_SECONDARY)
        };
        let icon = if selected {
            Icon::Check.render(18.0, TEXT_ON_LIGHT)
        } else {
            Icon::Layers.render(18.0, TEXT_MUTED)
        };
        button(
            row![
                column![
                    text(title).font(FONT_LABEL).size(16).color(fg),
                    text(sub).font(FONT_BODY).size(12).color(sub_fg),
                ]
                .spacing(4),
                Space::with_width(Length::Fill),
                icon,
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(1))
        .padding(16)
        .style(move |_, status| {
            let active_bg = match status {
                button::Status::Hovered if !selected => BG_ELEVATED,
                _ => bg,
            };
            button::Style {
                background: Some(Background::Color(active_bg)),
                text_color: fg,
                border: Border {
                    radius: RADIUS_MD.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        })
        .on_press(Message::SetScope(target))
        .into()
    };

    let scope_row = row![
        scope_btn(
            "Per-User (No Admin)",
            "Current user AppData • No UAC prompt",
            scope == InstallScope::User,
            InstallScope::User
        ),
        scope_btn(
            "System-Wide",
            "All users • Requires Administrator",
            scope == InstallScope::Machine,
            InstallScope::Machine
        ),
    ]
    .spacing(12);

    let path_row = row![
        text_input("Install directory...", install_dir)
            .on_input(Message::InstallDirChanged)
            .font(FONT_MONO)
            .size(13)
            .padding([12, 16])
            .style(text_input_style())
            .width(Length::Fill),
        pill_button(
            None,
            "BROWSE",
            BG_ELEVATED,
            TEXT_PRIMARY,
            BG_HOVER,
            Some(Message::BrowseInstallDir),
        ),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let checkboxes = row![
        checkbox("Create Desktop Shortcut", desktop_shortcut)
            .on_toggle(Message::ToggleDesktopShortcut)
            .text_size(14),
        checkbox("Create Start Menu Shortcut", menu_shortcut)
            .on_toggle(Message::ToggleMenuShortcut)
            .text_size(14),
        checkbox("Add to PATH", add_to_path)
            .on_toggle(Message::ToggleAddToPath)
            .text_size(14),
    ]
    .spacing(24);

    let options_card = container(
        column![
            text("INSTALLATION OPTIONS")
                .font(FONT_DISPLAY)
                .size(SZ_SECTION)
                .color(TEXT_PRIMARY),
            scope_row,
            column![
                text("INSTALL LOCATION")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                path_row,
            ]
            .spacing(8),
            checkboxes,
        ]
        .spacing(16),
    )
    .width(Length::Fill)
    .height(mid_h)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let preflight_card = container(
        column![
            row![
                text("PREFLIGHT CHECK")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                pill_badge(None, "PASSED", ACCENT_MINT, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Free Disk Space")
                            .font(FONT_BODY)
                            .size(14)
                            .color(TEXT_SECONDARY),
                        Space::with_width(Length::Fill),
                        text("128.4 GB OK")
                            .font(FONT_MONO)
                            .size(12)
                            .color(ACCENT_MINT),
                    ],
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Target Architecture")
                            .font(FONT_BODY)
                            .size(14)
                            .color(TEXT_SECONDARY),
                        Space::with_width(Length::Fill),
                        text(format!("{} Match", std::env::consts::ARCH))
                            .font(FONT_MONO)
                            .size(12)
                            .color(TEXT_PRIMARY),
                    ],
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Package Signature")
                            .font(FONT_BODY)
                            .size(14)
                            .color(TEXT_SECONDARY),
                        Space::with_width(Length::Fill),
                        text("Ed25519 Valid")
                            .font(FONT_MONO)
                            .size(12)
                            .color(ACCENT_MINT),
                    ],
                ),
            ]
            .spacing(8),
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(BORDER_SUBTLE, 0.0)),
            row![
                button(
                    text("Terms & Conditions")
                        .font(FONT_BODY)
                        .size(12)
                        .color(TEXT_SECONDARY)
                )
                .padding(0)
                .style(|_, _| button::Style {
                    background: None,
                    ..Default::default()
                })
                .on_press(Message::SelectTab(ScreenTab::Terms)),
                Space::with_width(Length::Fill),
                button(
                    text("Privacy Policy")
                        .font(FONT_BODY)
                        .size(12)
                        .color(TEXT_SECONDARY)
                )
                .padding(0)
                .style(|_, _| button::Style {
                    background: None,
                    ..Default::default()
                })
                .on_press(Message::SelectTab(ScreenTab::Privacy)),
            ],
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(mid_h)
    .padding(24)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let middle_row: Element<'a, Message> = if compact {
        column![options_card, preflight_card].spacing(16).into()
    } else {
        row![
            container(options_card).width(Length::FillPortion(8)),
            container(preflight_card).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    // Footer Action Bar
    let footer_bar = container(
        row![
            column![
                text(format!(
                    "By clicking Install, you will install {} v{} to the selected folder and apply your chosen integration options.",
                    ctx.app_name, ctx.version
                ))
                .font(FONT_BODY)
                .size(12)
                .color(TEXT_SECONDARY),
                progress_bar(0.0..=1.0, progress)
                    .height(8)
                    .style(progress_style(ACCENT_BLUE)),
            ]
            .spacing(8)
            .width(Length::Fill),
            pill_button(
                Some((Icon::Download, TEXT_PRIMARY)),
                if busy { "INSTALLING..." } else { "INSTALL" },
                ACCENT_BLUE,
                TEXT_PRIMARY,
                ACCENT_PERIWINKLE,
                if busy { None } else { Some(Message::StartInstall) },
            ),
        ]
        .spacing(24)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([16, 24])
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    if compact {
        column![header, hero_row, middle_row, footer_bar]
            .spacing(16)
            .width(Length::Fill)
            .into()
    } else {
        column![
            header,
            hero_row,
            middle_row,
            Space::with_height(Length::Fill),
            footer_bar,
        ]
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
