//! Opens the supported formats (PNG, JPEG, WebP, GIF, BMP and SVG) and turns them into something to draw.

use std::io::Cursor;
use std::path::Path;
use std::time::Duration;

use ::image::codecs::{gif::GifDecoder, webp::WebPDecoder};
use ::image::{AnimationDecoder, ImageFormat};
use iced::widget::{image, svg};

pub enum Picture {
    /// One frame, or the frames of an animated GIF or WebP.
    Raster(Vec<Frame>),
    Svg(svg::Handle),
}

pub struct Frame {
    pub handle: image::Handle,
    pub delay: Duration,
}

/// Browsers show a GIF that asks for no delay, or a very short one, at 100 ms; so does this.
const MIN_DELAY: Duration = Duration::from_millis(20);
const DEFAULT_DELAY: Duration = Duration::from_millis(100);

pub fn open(path: &Path) -> Result<Picture, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let is_svg = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    decode(bytes, is_svg)
}

fn decode(bytes: Vec<u8>, is_svg: bool) -> Result<Picture, String> {
    if is_svg {
        return Ok(Picture::Svg(svg::Handle::from_memory(bytes)));
    }
    let err = |e: ::image::ImageError| e.to_string();
    let frames = match ::image::guess_format(&bytes).map_err(err)? {
        ImageFormat::Gif => animated(GifDecoder::new(Cursor::new(&bytes)).map_err(err)?)?,
        ImageFormat::WebP => {
            let decoder = WebPDecoder::new(Cursor::new(&bytes)).map_err(err)?;
            if decoder.has_animation() {
                animated(decoder)?
            } else {
                still(&bytes)?
            }
        }
        _ => still(&bytes)?,
    };
    Ok(Picture::Raster(frames))
}

fn still(bytes: &[u8]) -> Result<Vec<Frame>, String> {
    let rgba = ::image::load_from_memory(bytes)
        .map_err(|e| e.to_string())?
        .into_rgba8();
    Ok(vec![Frame {
        handle: handle(rgba),
        delay: Duration::ZERO,
    }])
}

fn animated<'a>(decoder: impl AnimationDecoder<'a>) -> Result<Vec<Frame>, String> {
    decoder
        .into_frames()
        .map(|frame| {
            let frame = frame.map_err(|e| e.to_string())?;
            let delay = Duration::from(frame.delay());
            let delay = if delay < MIN_DELAY { DEFAULT_DELAY } else { delay };
            Ok(Frame {
                handle: handle(frame.into_buffer()),
                delay,
            })
        })
        .collect()
}

fn handle(rgba: ::image::RgbaImage) -> image::Handle {
    image::Handle::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::image::codecs::gif::GifEncoder;
    use ::image::{Frame as GifFrame, ImageFormat, RgbaImage};

    #[test]
    fn a_png_is_one_frame() {
        let mut png = Cursor::new(Vec::new());
        RgbaImage::new(3, 2).write_to(&mut png, ImageFormat::Png).unwrap();
        let Ok(Picture::Raster(frames)) = decode(png.into_inner(), false) else {
            panic!("not a raster")
        };
        assert_eq!(frames.len(), 1);
    }

    #[test]
    fn a_gif_keeps_its_frames_and_a_zero_delay_becomes_100_ms() {
        let mut gif = Vec::new();
        let mut encoder = GifEncoder::new(&mut gif);
        for _ in 0..2 {
            encoder.encode_frame(GifFrame::new(RgbaImage::new(2, 2))).unwrap();
        }
        drop(encoder);
        let Ok(Picture::Raster(frames)) = decode(gif, false) else {
            panic!("not a raster")
        };
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].delay, DEFAULT_DELAY);
    }

    #[test]
    fn garbage_is_an_error() {
        assert!(decode(b"not an image".to_vec(), false).is_err());
    }
}
