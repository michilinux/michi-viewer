//! The basic data of an image file, and the side panel that shows it.

use std::path::Path;

use ::image::ImageReader;
use iced::widget::{column, container, text};
use iced::{Element, Length, border};

use crate::theme;

pub struct Info {
    name: String,
    format: String,
    /// `None` for SVG, which has no pixel size, and for files that are not images.
    dimensions: Option<(u32, u32)>,
    bytes: Option<u64>,
    modified: Option<String>,
}

/// Reads the file's header and metadata, not the whole picture.
pub fn read(path: &Path) -> Info {
    let meta = std::fs::metadata(path).ok();
    let svg = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    let (format, dimensions) = if svg {
        ("SVG".to_string(), None)
    } else {
        match ImageReader::open(path).and_then(|reader| reader.with_guessed_format()) {
            Ok(reader) => (
                reader
                    .format()
                    .map_or("Unknown".into(), |f| format!("{f:?}").to_uppercase()),
                reader.into_dimensions().ok(),
            ),
            Err(_) => ("Unknown".into(), None),
        }
    };
    Info {
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        format,
        dimensions,
        bytes: meta.as_ref().map(|m| m.len()),
        modified: meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| jiff::Timestamp::try_from(t).ok())
            .map(|t| {
                t.to_zoned(jiff::tz::TimeZone::system())
                    .strftime("%Y-%m-%d %H:%M")
                    .to_string()
            }),
    }
}

fn human(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

impl Info {
    pub fn panel<'a, Message: 'a>(&'a self) -> Element<'a, Message> {
        let dimensions = match self.dimensions {
            Some((w, h)) => format!("{w} × {h} px"),
            None if self.format == "SVG" => "Vector".to_string(),
            None => "—".to_string(),
        };
        let rows = [
            ("Name", self.name.clone()),
            ("Format", self.format.clone()),
            ("Dimensions", dimensions),
            ("Size", self.bytes.map_or("—".into(), human)),
            ("Modified", self.modified.clone().unwrap_or("—".into())),
        ];
        let mut list = column![].spacing(14);
        for (label, value) in rows {
            list = list.push(
                column![
                    text(label).size(12).color(theme::TEXT_SECONDARY),
                    text(value).size(13).font(theme::DATA_FONT),
                ]
                .spacing(2),
            );
        }
        container(list)
            .width(Length::Fixed(260.0))
            .height(Length::Fill)
            .padding(16)
            .style(|_| container::Style {
                background: Some(theme::SURFACE.into()),
                border: border::width(0),
                ..Default::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_in_binary_units() {
        assert_eq!(human(512), "512 B");
        assert_eq!(human(1536), "1.5 KiB");
        assert_eq!(human(5 * 1024 * 1024), "5.0 MiB");
    }

    #[test]
    fn the_header_gives_format_and_dimensions() {
        let path = std::env::temp_dir().join(format!("michi-viewer-test-{}.png", std::process::id()));
        ::image::RgbaImage::new(7, 3).save(&path).unwrap();
        let info = read(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!((info.format.as_str(), info.dimensions), ("PNG", Some((7, 3))));
        assert!(info.bytes.is_some_and(|b| b > 0) && info.modified.is_some());
    }

    #[test]
    fn a_file_that_is_not_an_image_is_unknown() {
        let info = read(Path::new("Cargo.toml"));
        assert_eq!((info.format.as_str(), info.dimensions), ("Unknown", None));
    }
}
