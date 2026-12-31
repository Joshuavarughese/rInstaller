use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length};
use rinstaller_core::manifest::InstallScope;

use crate::components::cards::{bento_card, sub_panel};
use crate::components::controls::{pill_badge, pill_button};
use crate::gui::{GuiAppContext, Message};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_CORAL, ACCENT_MINT, ACCENT_RED, BG_BASE, BG_ELEVATED, BG_SURFACE, FONT_BODY,
    FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_XL, SZ_BODY, SZ_HERO, SZ_LABEL, SZ_MONO,
    SZ_SECTION, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style, display_text,
};

pub fn view<'a>(
    ctx: &'a GuiAppContext,
    scope: InstallScope,
    install_dir: &'a str,
    compact: bool,
) -> Element<'a, Message> {
    let header = column![
        display_text("INTEGRITY & MAINTENANCE", TEXT_PRIMARY),
        text("Audit installed checksums against install-receipt.json or repair assets.")
            .font(FONT_BODY)
            .size(SZ_BODY)
            .color(TEXT_SECONDARY),
    ]
    .spacing(4);

    // Row 1: Healthy Mint Card (4) + Receipt Audit Card (8)
    let row1_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(180.0)
    };

    let healthy_card = container(
        column![
            row![
                pill_badge(None, "HEALTHY", BG_BASE, TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                Icon::ShieldCheck.render(20.0, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(format!("{} / {}", ctx.file_count, ctx.file_count))
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_ON_LIGHT),
                text("Files verified")
                    .font(FONT_BODY)
                    .size(SZ_BODY)
                    .color(TEXT_ON_LIGHT),
            ]
            .spacing(2),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row1_h)
    .padding(22)
    .style(|_| card_style(ACCENT_MINT, RADIUS_XL));

    let audit_card = container(
        column![
            column![
                text("RECEIPT AUDIT")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                text(format!(
                    "{} of {} files verified against install-receipt.json",
                    ctx.file_count, ctx.file_count
                ))
                .font(FONT_BODY)
                .size(SZ_BODY)
                .color(TEXT_SECONDARY),
                text(format!("Last verified: {}", ctx.last_verified_label))
                    .font(FONT_MONO)
                    .size(SZ_LABEL)
                    .color(TEXT_MUTED),
            ]
            .spacing(4),
            Space::with_height(Length::Fill),
            row![
                pill_button(
                    Some((Icon::HardDrive, TEXT_ON_LIGHT)),
                    "VERIFY FILES",
                    TEXT_PRIMARY,
                    TEXT_ON_LIGHT,
                    ACCENT_MINT,
                    Some(Message::StartVerify),
                ),
                pill_button(
                    Some((Icon::RefreshCw, TEXT_PRIMARY)),
                    "REPAIR CORRUPTED FILES",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_ELEVATED,
                    Some(Message::StartRepair),
                ),
            ]
            .spacing(12),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row1_h)
    .padding(22)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let row1: Element<'a, Message> = if compact {
        column![healthy_card, audit_card].spacing(16).into()
    } else {
        row![
            container(healthy_card).width(Length::FillPortion(4)),
            container(audit_card).width(Length::FillPortion(8)),
        ]
        .spacing(16)
        .into()
    };

    // Row 2: Application Details (2x2 grid)
    let scope_label = match scope {
        InstallScope::User => "Per-User (No Admin)",
        InstallScope::Machine => "System-Wide",
    };

    let meta_cell = |label: &'static str, val: &'a str, mono: bool| -> Element<'a, Message> {
        sub_panel(
            BG_SURFACE,
            16,
            column![
                text(label)
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                text(val)
                    .font(if mono { FONT_MONO } else { FONT_BODY })
                    .size(if mono { SZ_MONO } else { SZ_BODY })
                    .color(TEXT_PRIMARY),
            ]
            .spacing(4),
        )
    };

    let details_grid: Element<'a, Message> = if compact {
        column![
            meta_cell("APP ID", &ctx.app_id, true),
            meta_cell("SCOPE", scope_label, false),
            meta_cell("INSTALL PATH", install_dir, true),
            meta_cell("ENTRYPOINT", &ctx.entrypoint, true),
        ]
        .spacing(12)
        .into()
    } else {
        column![
            row![
                container(meta_cell("APP ID", &ctx.app_id, true)).width(Length::FillPortion(1)),
                container(meta_cell("SCOPE", scope_label, false)).width(Length::FillPortion(1)),
            ]
            .spacing(12),
            row![
                container(meta_cell("INSTALL PATH", install_dir, true))
                    .width(Length::FillPortion(1)),
                container(meta_cell("ENTRYPOINT", &ctx.entrypoint, true))
                    .width(Length::FillPortion(1)),
            ]
            .spacing(12),
        ]
        .spacing(12)
        .into()
    };

    let details_card = bento_card(
        BG_BASE,
        22,
        column![
            text("APPLICATION DETAILS")
                .font(FONT_DISPLAY)
                .size(SZ_SECTION)
                .color(TEXT_PRIMARY),
            details_grid,
        ]
        .spacing(14),
    );

    // Row 3: Uninstall Application Card
    let uninstall_card = bento_card(
        BG_BASE,
        22,
        row![
            column![
                text("UNINSTALL APPLICATION")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(ACCENT_CORAL),
                text(format!(
                    "Removes all {} installed program files, shortcuts, and receipt records. Personal configuration data in AppData is preserved.",
                    ctx.file_count
                ))
                .font(FONT_BODY)
                .size(SZ_BODY)
                .color(TEXT_SECONDARY),
            ]
            .spacing(4)
            .width(Length::Fill),
            pill_button(
                Some((Icon::Trash2, TEXT_ON_LIGHT)),
                "UNINSTALL",
                ACCENT_CORAL,
                TEXT_ON_LIGHT,
                ACCENT_RED,
                Some(Message::OpenUninstallModal),
            ),
        ]
        .spacing(20)
        .align_y(Alignment::Center),
    );

    column![header, row1, details_card, uninstall_card]
        .spacing(16)
        .width(Length::Fill)
        .into()
}
