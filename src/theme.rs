//! Michi Carbonfox, dark and light, as the Michi Linux palette defines them.

use iced::theme::{self, Palette};
use iced::{Color, Font, Theme};

/// The tokens of one variant. The viewer follows the system's colour scheme.
#[derive(Debug, Clone, Copy)]
pub struct Colors {
    pub background: Color,
    pub surface: Color,
    /// The 1px borders: the elevated surface on dark, the palette's border on light.
    pub border: Color,
    pub text: Color,
    pub secondary: Color,
    pub faint: Color,
    pub error: Color,
    /// The neutral selection: hover fills.
    pub hover: Color,
    /// The elevated surface: a secondary button's fill.
    pub elevated: Color,
    /// The identity orange as text and icons (darker on light), and as a fill.
    pub orange_text: Color,
    pub orange: Color,
    success: Color,
    warning: Color,
}

impl Colors {
    pub fn of(mode: theme::Mode) -> Colors {
        match mode {
            theme::Mode::Light => Colors {
                background: Color::from_rgb8(0xF4, 0xF4, 0xF2),
                surface: Color::from_rgb8(0xFF, 0xFF, 0xFF),
                border: Color::from_rgb8(0xC9, 0xC9, 0xC5),
                text: Color::from_rgb8(0x24, 0x24, 0x24),
                secondary: Color::from_rgb8(0x62, 0x62, 0x62),
                faint: Color::from_rgb8(0x8A, 0x8A, 0x86),
                error: Color::from_rgb8(0xB9, 0x1C, 0x1C),
                success: Color::from_rgb8(0x16, 0x86, 0x4A),
                warning: Color::from_rgb8(0xA6, 0x6A, 0x08),
                hover: Color::from_rgb8(0xE5, 0xE5, 0xE2),
                elevated: Color::from_rgb8(0xEA, 0xEA, 0xE8),
                orange_text: Color::from_rgb8(0xA8, 0x54, 0x00),
                orange: Color::from_rgb8(0xFF, 0x9F, 0x43),
            },
            _ => Colors {
                background: Color::from_rgb8(0x16, 0x16, 0x16),
                surface: Color::from_rgb8(0x28, 0x28, 0x28),
                border: Color::from_rgb8(0x48, 0x48, 0x48),
                text: Color::from_rgb8(0xF2, 0xF4, 0xF8),
                secondary: Color::from_rgb8(0xDF, 0xDF, 0xE0),
                faint: Color::from_rgb8(0x8C, 0x8C, 0x8C),
                error: Color::from_rgb8(0xF8, 0x71, 0x71),
                success: Color::from_rgb8(0x25, 0xBE, 0x6A),
                warning: Color::from_rgb8(0xE5, 0xC0, 0x7B),
                hover: Color::from_rgb8(0x2A, 0x2A, 0x2A),
                elevated: Color::from_rgb8(0x48, 0x48, 0x48),
                orange_text: Color::from_rgb8(0xFF, 0x9F, 0x43),
                orange: Color::from_rgb8(0xFF, 0x9F, 0x43),
            },
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::custom(
            "Michi Carbonfox",
            Palette {
                background: self.background,
                text: self.text,
                primary: self.orange,
                success: self.success,
                warning: self.warning,
                danger: self.error,
            },
        )
    }
}

/// Ubuntu for the interface. If it is not installed, the renderer falls back to another font.
pub const UI_FONT: Font = Font::with_name("Ubuntu");

/// Fira Code for technical data: sizes, dimensions, dates, the zoom. It is monospace, so digits do not jitter.
pub const DATA_FONT: Font = Font::with_name("Fira Code");

/// A line icon (`currentColor` SVG) tinted `color`.
pub fn icon<'a>(bytes: &'static [u8], size: f32, color: Color) -> iced::widget::Svg<'a> {
    iced::widget::Svg::new(iced::widget::svg::Handle::from_memory(bytes))
        .width(size)
        .height(size)
        .style(move |_, _| iced::widget::svg::Style { color: Some(color) })
}
