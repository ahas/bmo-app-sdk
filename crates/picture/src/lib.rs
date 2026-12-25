//! A picture read and redrawn, as the repository's `docs/picture.md` states it.

mod avif;
#[cfg(feature = "svg")]
mod svg;

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbImage};

/// Why bytes are no picture this library reads.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct NotAPicture(pub String);

fn failed(why: impl std::fmt::Display) -> NotAPicture {
    NotAPicture(why.to_string())
}

/// The white a picture is laid on wherever its transparency would be lost.
const GROUND: u8 = 255;

/// The type a picture's own first bytes say it is, of those a page serves.
pub fn raster_type(bytes: &[u8]) -> Option<&'static str> {
    let starts = |values: &[u8]| bytes.starts_with(values);
    let text = |offset: usize, value: &str| {
        bytes.get(offset..offset + value.len()) == Some(value.as_bytes())
    };

    if starts(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if starts(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("image/png")
    } else if text(0, "GIF87a") || text(0, "GIF89a") {
        Some("image/gif")
    } else if text(0, "RIFF") && text(8, "WEBP") {
        Some("image/webp")
    } else if text(4, "ftyp") && (text(8, "avif") || text(8, "avis")) {
        Some("image/avif")
    } else if starts(&[0x00, 0x00, 0x01, 0x00]) && bytes.len() > 6 {
        Some("image/x-icon")
    } else {
        None
    }
}

/// The picture bytes hold, turned to stand upright where `upright` asks.
pub fn decode(bytes: &[u8], upright: bool) -> Result<DynamicImage, NotAPicture> {
    match image::guess_format(bytes) {
        Ok(
            format @ (ImageFormat::Jpeg
            | ImageFormat::Png
            | ImageFormat::Gif
            | ImageFormat::WebP
            | ImageFormat::Tiff),
        ) => {
            let mut decoder = ImageReader::with_format(Cursor::new(bytes), format)
                .into_decoder()
                .map_err(failed)?;
            let orientation = decoder.orientation().map_err(failed)?;
            let mut picture = DynamicImage::from_decoder(decoder).map_err(failed)?;
            if upright {
                picture.apply_orientation(orientation);
            }
            Ok(picture)
        }
        _ if bytes.get(4..8) == Some(b"ftyp") => avif::decode(bytes),
        #[cfg(feature = "svg")]
        _ if svg::is_svg(bytes) => svg::decode(bytes),
        _ => Err(failed("unsupported image format")),
    }
}

/// Whether any pixel of the picture is less than opaque; a picture with no alpha channel is opaque.
pub fn is_transparent(bytes: &[u8]) -> Result<bool, NotAPicture> {
    let picture = decode(bytes, false)?;
    Ok(picture.color().has_alpha()
        && picture
            .to_rgba16()
            .pixels()
            .any(|pixel| pixel.0[3] < u16::MAX))
}

/// The picture laid on white: each pixel's colour weighed by its own alpha against the ground, so an
/// anti-aliased edge keeps its softness against the white.
pub fn on_white(picture: &DynamicImage) -> RgbImage {
    let rgba = picture.to_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [red, green, blue, alpha] = rgba.get_pixel(x, y).0;
        let laid = |channel: u8| {
            ((u32::from(channel) * u32::from(alpha)
                + u32::from(GROUND) * (255 - u32::from(alpha))
                + 127)
                / 255) as u8
        };
        image::Rgb([laid(red), laid(green), laid(blue)])
    })
}

/// The picture as JPEG at a quality on the encoder's scale of 1 to 100.
pub fn jpeg(picture: &RgbImage, quality: u8) -> Result<Vec<u8>, NotAPicture> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality)
        .encode_image(picture)
        .map_err(failed)?;
    Ok(out)
}

/// The size a picture is brought inside a square of `limit` pixels at, never larger than it stands.
pub fn inside(width: u32, height: u32, limit: u32) -> (u32, u32) {
    if width <= limit && height <= limit {
        return (width, height);
    }
    let scale = f64::from(limit) / f64::from(width.max(height));
    let scaled = |side: u32| ((f64::from(side) * scale).round() as u32).clamp(1, limit);
    (scaled(width), scaled(height))
}
