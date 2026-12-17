//! The "About" dialog, a Surface card over a dimmed scrim.

use iced::font::Weight;
use iced::widget::svg::{self, Svg};
use iced::widget::{Space, button, column, container, mouse_area, opaque, row, stack, text};
use iced::{Alignment, Border, Element, Font, Length};

use crate::Message;
use crate::theme::{self, Colors};

const WIDTH: f32 = 400.0;

pub fn view<'a>(c: &Colors) -> Element<'a, Message> {
    let c = *c;
    let badge = container(
        text(format!("v{}", env!("CARGO_PKG_VERSION")))
            .size(11)
            .color(c.orange_text),
    )
    .padding([2, 8])
    .style(move |_| container::Style {
        background: Some(iced::Color { a: 0.14, ..c.orange }.into()),
        border: iced::border::rounded(999),
        ..Default::default()
    });
    let title = row![
        text("michi-viewer")
            .size(16)
            .font(Font {
                weight: Weight::Bold,
                ..theme::UI_FONT
            })
            .color(c.text),
        badge
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let link = row![
        theme::icon(include_bytes!("../assets/ui/link.svg"), 13.0, c.faint),
        text("github.com/michilinux/michi-viewer").size(12).color(c.faint),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    let close = button(text("Close").size(13).color(c.text))
        .padding([6, 16])
        .on_press(Message::ToggleAbout)
        .style(move |_, status| button::Style {
            background: Some(
                if status == button::Status::Active {
                    c.elevated
                } else {
                    c.hover
                }
                .into(),
            ),
            text_color: c.text,
            border: Border {
                color: c.border,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        });
    let card = container(
        column![
            Svg::new(svg::Handle::from_memory(
                include_bytes!("../assets/logo.svg").as_slice()
            ))
            .width(44)
            .height(44),
            title,
            text("An image viewer that draws on the CPU and needs no GPU drivers.")
                .size(13)
                .color(c.text),
            text("PNG, JPEG, WebP, GIF, BMP and SVG.").size(12).color(c.secondary),
            text("MIT license").size(12).color(c.secondary),
            link,
            Space::new().height(8.0),
            row![Space::new().width(Length::Fill), close],
        ]
        .spacing(6),
    )
    .width(WIDTH)
    .padding(20)
    .style(move |_| container::Style {
        background: Some(c.surface.into()),
        border: Border {
            color: c.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    });
    let scrim = container(Space::new().width(Length::Fill).height(Length::Fill)).style(|_| container::Style {
        background: Some(iced::Color::from_rgba8(0, 0, 0, 0.45).into()),
        ..Default::default()
    });
    stack![
        opaque(mouse_area(scrim).on_press(Message::ToggleAbout)),
        container(opaque(halo(card))).center(Length::Fill)
    ]
    .into()
}

/// A soft dark halo around the card: stacked rounded layers, because the renderer's blurred shadow paints over the content.
fn halo<'a>(card: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let layer = |content: Element<'a, Message>, alpha: f32| -> Element<'a, Message> {
        container(content)
            .padding(4)
            .style(move |_| container::Style {
                background: Some(iced::Color::from_rgba8(0, 0, 0, alpha).into()),
                border: iced::border::rounded(18),
                ..Default::default()
            })
            .into()
    };
    layer(layer(layer(card.into(), 0.10), 0.08), 0.06)
}
