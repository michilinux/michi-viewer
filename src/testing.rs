//! Pictures with EXIF data, built in memory, for the tests.

use std::io::Cursor;

use exif::experimental::Writer;
use exif::{Field, In, Rational, Tag, Value};
use image::{ImageFormat, RgbImage};

pub fn field(tag: Tag, value: Value) -> Field {
    Field {
        tag,
        ifd_num: In::PRIMARY,
        value,
    }
}

pub fn ascii(tag: Tag, text: &str) -> Field {
    field(tag, Value::Ascii(vec![text.as_bytes().to_vec()]))
}

pub fn rational(tag: Tag, values: &[(u32, u32)]) -> Field {
    field(
        tag,
        Value::Rational(values.iter().map(|&(num, denom)| Rational { num, denom }).collect()),
    )
}

/// The EXIF block as TIFF data, what `exif::Reader::read_raw` takes.
pub fn exif_data(fields: &[Field]) -> Vec<u8> {
    let mut writer = Writer::new();
    for f in fields {
        writer.push_field(f);
    }
    let mut out = Cursor::new(Vec::new());
    writer.write(&mut out, false).unwrap();
    out.into_inner()
}

/// A JPEG of `width` by `height` with an EXIF block holding `fields`.
pub fn jpeg_with_exif(width: u32, height: u32, fields: &[Field]) -> Vec<u8> {
    let mut jpeg = Cursor::new(Vec::new());
    RgbImage::new(width, height)
        .write_to(&mut jpeg, ImageFormat::Jpeg)
        .unwrap();
    let jpeg = jpeg.into_inner();
    let tiff = exif_data(fields);
    // SOI, then an APP1 segment (its length counts itself and the "Exif" header), then the rest
    let mut out = jpeg[..2].to_vec();
    out.extend([0xFF, 0xE1]);
    out.extend(((tiff.len() + 8) as u16).to_be_bytes());
    out.extend(b"Exif\0\0");
    out.extend(tiff);
    out.extend(&jpeg[2..]);
    out
}
