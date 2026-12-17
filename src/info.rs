//! The basic data of an image file, and the side panel that shows it.

use std::path::Path;

use ::image::ImageReader;
use iced::font::Weight;
use iced::widget::{column, container, row, text};
use iced::{Alignment, Border, Element, Font, Length};

use crate::theme::{self, Colors};

pub struct Info {
    name: String,
    format: String,
    /// `None` for SVG, which has no pixel size, and for files that are not images.
    dimensions: Option<(u32, u32)>,
    bytes: Option<u64>,
    modified: Option<String>,
    /// The EXIF data the image has, as label and value; empty when it has none.
    exif: Vec<(&'static str, String)>,
}

/// Reads the file's header and metadata, not the whole picture.
pub fn read(path: &Path) -> Info {
    let meta = std::fs::metadata(path).ok();
    let svg = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    let exif = if svg { None } else { read_exif(path) };
    let (format, dimensions) = if svg {
        ("SVG".to_string(), None)
    } else {
        match ImageReader::open(path).and_then(|reader| reader.with_guessed_format()) {
            Ok(reader) => (
                reader
                    .format()
                    .map_or("Unknown".into(), |f| format!("{f:?}").to_uppercase()),
                // the picture is shown turned, so a quarter turn swaps its sides
                reader
                    .into_dimensions()
                    .ok()
                    .map(|(w, h)| match exif.as_ref().and_then(orientation) {
                        Some(5..=8) => (h, w),
                        _ => (w, h),
                    }),
            ),
            Err(_) => ("Unknown".into(), None),
        }
    };
    Info {
        exif: exif.as_ref().map(exif_rows).unwrap_or_default(),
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

fn read_exif(path: &Path) -> Option<exif::Exif> {
    let file = std::fs::File::open(path).ok()?;
    exif::Reader::new()
        .read_from_container(&mut std::io::BufReader::new(file))
        .ok()
}

fn orientation(exif: &exif::Exif) -> Option<u32> {
    exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY)?
        .value
        .get_uint(0)
}

fn ascii(exif: &exif::Exif, tag: exif::Tag) -> Option<String> {
    match &exif.get_field(tag, exif::In::PRIMARY)?.value {
        exif::Value::Ascii(parts) => {
            let text = String::from_utf8_lossy(parts.first()?)
                .trim_matches(['\0', ' '])
                .to_string();
            (!text.is_empty()).then_some(text)
        }
        _ => None,
    }
}

/// What a field shows, with its unit, such as `1/250 s`, `f/2.8` or `35 mm`.
fn shown(exif: &exif::Exif, tag: exif::Tag) -> Option<String> {
    Some(
        exif.get_field(tag, exif::In::PRIMARY)?
            .display_value()
            .with_unit(exif)
            .to_string(),
    )
}

/// Degrees, minutes and seconds as decimal degrees, and the side (N, S, E or W) they are on.
fn coordinate(exif: &exif::Exif, value: exif::Tag, reference: exif::Tag) -> Option<(f64, char)> {
    let exif::Value::Rational(parts) = &exif.get_field(value, exif::In::PRIMARY)?.value else {
        return None;
    };
    let [degrees, minutes, seconds] = parts.as_slice() else {
        return None;
    };
    let decimal = degrees.to_f64() + minutes.to_f64() / 60.0 + seconds.to_f64() / 3600.0;
    let side = ascii(exif, reference)?.chars().next()?.to_ascii_uppercase();
    Some((decimal, side))
}

/// The rows to show, only for what the image has.
fn exif_rows(exif: &exif::Exif) -> Vec<(&'static str, String)> {
    use exif::Tag;
    let found = [
        ("Make", ascii(exif, Tag::Make)),
        ("Model", ascii(exif, Tag::Model)),
        ("Lens", ascii(exif, Tag::LensModel)),
        // EXIF writes dates as 2024:03:05 14:22:11
        (
            "Captured",
            ascii(exif, Tag::DateTimeOriginal).map(|d| d.replacen(':', "-", 2)),
        ),
        ("Exposure", shown(exif, Tag::ExposureTime)),
        ("Aperture", shown(exif, Tag::FNumber)),
        ("ISO", shown(exif, Tag::PhotographicSensitivity)),
        ("Focal length", shown(exif, Tag::FocalLength)),
    ];
    let mut rows: Vec<_> = found
        .into_iter()
        .filter_map(|(label, value)| Some((label, value?)))
        .collect();
    if let (Some((lat, ns)), Some((lon, ew))) = (
        coordinate(exif, Tag::GPSLatitude, Tag::GPSLatitudeRef),
        coordinate(exif, Tag::GPSLongitude, Tag::GPSLongitudeRef),
    ) {
        rows.push(("Location", format!("{lat:.5}° {ns}, {lon:.5}° {ew}")));
    }
    rows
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

/// The icon of a row, by its label.
fn glyph(label: &str) -> &'static [u8] {
    match label {
        "Name" => include_bytes!("../assets/ui/document.svg"),
        "Format" => include_bytes!("../assets/ui/image.svg"),
        "Dimensions" => include_bytes!("../assets/ui/dimensions.svg"),
        "Size" => include_bytes!("../assets/ui/disk.svg"),
        "Modified" => include_bytes!("../assets/ui/history.svg"),
        "Make" | "Model" => include_bytes!("../assets/ui/camera.svg"),
        "Lens" => include_bytes!("../assets/ui/lens.svg"),
        "Captured" => include_bytes!("../assets/ui/calendar.svg"),
        "Exposure" => include_bytes!("../assets/ui/exposure.svg"),
        "Aperture" => include_bytes!("../assets/ui/aperture.svg"),
        "ISO" => include_bytes!("../assets/ui/iso.svg"),
        "Focal length" => include_bytes!("../assets/ui/focal-length.svg"),
        _ => include_bytes!("../assets/ui/pin.svg"),
    }
}

/// A micro label (11px, medium, faint, uppercase) with its icon, over its value.
fn entry<'a, Message: 'a>(label: &'static str, value: String, c: &Colors) -> Element<'a, Message> {
    column![
        row![
            theme::icon(glyph(label), 14.0, c.faint),
            text(label.to_uppercase())
                .size(11)
                .font(Font {
                    weight: Weight::Medium,
                    ..theme::UI_FONT
                })
                .color(c.faint),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        text(value).size(13).font(theme::DATA_FONT).color(c.text),
    ]
    .spacing(3)
    .into()
}

impl Info {
    pub fn panel<'a, Message: 'a>(&'a self, c: &Colors) -> Element<'a, Message> {
        let c = *c;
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
        list = rows
            .into_iter()
            .fold(list, |list, (label, value)| list.push(entry(label, value, &c)));
        if !self.exif.is_empty() {
            let rule = container(column![])
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(move |_| container::Style {
                    background: Some(c.border.into()),
                    ..Default::default()
                });
            list = list.push(rule);
            list = self
                .exif
                .iter()
                .fold(list, |list, (label, value)| list.push(entry(label, value.clone(), &c)));
        }
        // A floating card: Surface, 10px corners, a 1px border, inset from the window's edge.
        let card = container(list)
            .width(Length::Fixed(260.0))
            .height(Length::Fill)
            .padding(16)
            .style(move |_| container::Style {
                background: Some(c.surface.into()),
                border: Border {
                    color: c.border,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                ..Default::default()
            });
        container(card).height(Length::Fill).padding(12).into()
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

    fn rows_of(fields: &[exif::Field]) -> Vec<(&'static str, String)> {
        exif_rows(&exif::Reader::new().read_raw(crate::testing::exif_data(fields)).unwrap())
    }

    #[test]
    fn exif_rows_show_what_the_image_has() {
        use crate::testing::{ascii, field, rational};
        use exif::{Tag, Value};
        let rows = rows_of(&[
            ascii(Tag::Make, "Canon"),
            ascii(Tag::Model, "Canon EOS 5D"),
            ascii(Tag::DateTimeOriginal, "2024:03:05 14:22:11"),
            rational(Tag::ExposureTime, &[(1, 250)]),
            rational(Tag::FNumber, &[(28, 10)]),
            field(Tag::PhotographicSensitivity, Value::Short(vec![200])),
            rational(Tag::FocalLength, &[(35, 1)]),
            rational(Tag::GPSLatitude, &[(40, 1), (26, 1), (46, 1)]),
            ascii(Tag::GPSLatitudeRef, "N"),
            rational(Tag::GPSLongitude, &[(79, 1), (59, 1), (56, 1)]),
            ascii(Tag::GPSLongitudeRef, "W"),
        ]);
        assert_eq!(
            rows,
            [
                ("Make", "Canon".to_string()),
                ("Model", "Canon EOS 5D".to_string()),
                ("Captured", "2024-03-05 14:22:11".to_string()),
                ("Exposure", "1/250 s".to_string()),
                ("Aperture", "f/2.8".to_string()),
                ("ISO", "200".to_string()),
                ("Focal length", "35 mm".to_string()),
                ("Location", "40.44611° N, 79.99889° W".to_string()),
            ]
        );
    }

    #[test]
    fn exif_rows_leave_out_what_it_has_not() {
        assert!(rows_of(&[crate::testing::ascii(exif::Tag::Software, "x")]).is_empty());
    }

    #[test]
    fn the_dimensions_are_those_of_the_turned_picture() {
        let tag = crate::testing::field(exif::Tag::Orientation, exif::Value::Short(vec![6]));
        let path = std::env::temp_dir().join(format!("michi-viewer-test-{}.jpg", std::process::id()));
        std::fs::write(&path, crate::testing::jpeg_with_exif(40, 20, &[tag])).unwrap();
        let info = read(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(info.dimensions, Some((20, 40)));
    }

    #[test]
    fn a_file_that_is_not_an_image_is_unknown() {
        let info = read(Path::new("Cargo.toml"));
        assert_eq!((info.format.as_str(), info.dimensions), ("Unknown", None));
    }
}
