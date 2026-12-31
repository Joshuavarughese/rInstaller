use iced::widget::{Space, button, column, container, progress_bar, row, scrollable, text};
use iced::{Alignment, Element, Length};

use crate::FileTransferState;
use crate::components::cards::{bento_card, metric_card, page_header, sub_panel};
use crate::components::controls::{pill_badge, pill_button};
use crate::gui::{GuiAppContext, Message, VerifyFilter};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_BLUE, ACCENT_CORAL, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW, BG_BASE, BG_ELEVATED,
    BG_SURFACE, FONT_DISPLAY, FONT_LABEL, FONT_MONO, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY,
    TEXT_SECONDARY, nav_item_style, progress_style,
};

pub fn view<'a>(
    ctx: &'a GuiAppContext,
    filter: VerifyFilter,
    progress: f32,
    speed_label: &'a str,
    compact: bool,
) -> Element<'a, Message> {
    let header = page_header(
        "FILE VERIFICATION",
        format!(
            "Real-time SHA-256 & Ed25519 audit • install-receipt.json ({} v{})",
            ctx.app_name, ctx.version
        ),
        Some(pill_button(
            Some((Icon::ShieldCheck, TEXT_PRIMARY)),
            "RUN SCAN",
            ACCENT_BLUE,
            TEXT_PRIMARY,
            ACCENT_PERIWINKLE,
            Some(Message::StartVerify),
        )),
    );

    let verified_count = ctx
        .files
        .iter()
        .filter(|f| f.state == FileTransferState::Verified)
        .count();
    let m1 = metric_card(
        "THROUGHPUT",
        Icon::HardDrive,
        ACCENT_YELLOW,
        speed_label,
        "SHA-256",
        BG_BASE,
        TEXT_PRIMARY,
        TEXT_SECONDARY,
    );
    let m2 = metric_card(
        "AUDIT COUNT",
        Icon::ShieldCheck,
        ACCENT_MINT,
        format!("{verified_count} / {}", ctx.files.len()),
        "verified",
        BG_BASE,
        TEXT_PRIMARY,
        TEXT_SECONDARY,
    );

    let metrics_row: Element<'a, Message> = if compact {
        column![m1, m2].spacing(16).into()
    } else {
        row![
            container(m1).width(Length::FillPortion(6)),
            container(m2).width(Length::FillPortion(6)),
        ]
        .spacing(16)
        .into()
    };

    let filter_pills = [
        (VerifyFilter::All, "ALL"),
        (VerifyFilter::Active, "ACTIVE"),
        (VerifyFilter::Verified, "VERIFIED"),
        (VerifyFilter::Flagged, "FLAGGED"),
    ]
    .into_iter()
    .fold(row![].spacing(8), |r, (f, label)| {
        r.push(
            button(text(label).font(FONT_LABEL).size(11))
                .padding([6, 14])
                .style(nav_item_style(filter == f))
                .on_press(Message::SetVerifyFilter(f)),
        )
    });

    let mut stream = column![].spacing(8);
    for f in &ctx.files {
        let include = match filter {
            VerifyFilter::All => true,
            VerifyFilter::Active => matches!(
                f.state,
                FileTransferState::Hashing | FileTransferState::Downloading
            ),
            VerifyFilter::Verified => f.state == FileTransferState::Verified,
            VerifyFilter::Flagged => f.state == FileTransferState::Mismatch,
        };
        if !include {
            continue;
        }
        let badge_bg = match f.state {
            FileTransferState::Verified => ACCENT_MINT,
            FileTransferState::Mismatch => ACCENT_CORAL,
            FileTransferState::Hashing | FileTransferState::Downloading => ACCENT_YELLOW,
            _ => BG_ELEVATED,
        };
        let badge_fg = match f.state {
            FileTransferState::Queued | FileTransferState::Skipped => TEXT_SECONDARY,
            _ => TEXT_ON_LIGHT,
        };
        stream = stream.push(sub_panel(
            BG_SURFACE,
            12,
            row![
                text(&f.path).font(FONT_MONO).size(13).color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(&f.sha256_short)
                    .font(FONT_MONO)
                    .size(12)
                    .color(TEXT_MUTED),
                text(&f.size_label)
                    .font(FONT_MONO)
                    .size(12)
                    .color(TEXT_SECONDARY),
                pill_badge(None, format!("{:?}", f.state), badge_bg, badge_fg),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ));
    }

    let stream_card = bento_card(
        BG_BASE,
        22,
        column![
            row![
                text("FILE VERIFICATION STREAM")
                    .font(FONT_DISPLAY)
                    .size(20)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                filter_pills,
            ]
            .align_y(Alignment::Center),
            progress_bar(0.0..=1.0, progress).style(progress_style(ACCENT_MINT)),
            scrollable(stream).height(Length::Fixed(280.0)),
        ]
        .spacing(12),
    );

    column![header, metrics_row, stream_card].spacing(16).into()
}
