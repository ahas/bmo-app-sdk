use std::io::Cursor;

use bmo_app_picture::{decode, inside, is_transparent, jpeg, on_white, raster_type};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

fn encoded(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    picture
        .write_to(&mut out, format)
        .expect("the picture encodes");
    out.into_inner()
}

fn half_clear() -> DynamicImage {
    DynamicImage::ImageRgba8(RgbaImage::from_fn(16, 8, |x, _| {
        Rgba([0, 0, 0, if x < 8 { 0 } else { 255 }])
    }))
}

#[test]
fn a_picture_is_known_by_its_first_bytes() {
    assert_eq!(raster_type(&[0xff, 0xd8, 0xff, 0]), Some("image/jpeg"));
    assert_eq!(raster_type(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
    assert_eq!(raster_type(b"\0\0\0\x1cftypavif"), Some("image/avif"));
    assert_eq!(raster_type(b"hello"), None);
}

#[test]
fn transparency_is_any_pixel_less_than_opaque() {
    let opaque = DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 255])));

    assert!(is_transparent(&encoded(&half_clear(), ImageFormat::Png)).expect("a picture"));
    assert!(!is_transparent(&encoded(&opaque, ImageFormat::Png)).expect("a picture"));
    assert!(is_transparent(b"no picture").is_err());
}

#[test]
fn a_picture_is_laid_on_white_and_kept_inside_its_largest_side() {
    let redrawn = jpeg(&on_white(&half_clear()), 90).expect("it encodes");
    let read = decode(&redrawn, true).expect("a picture").to_rgb8();

    assert!(read.get_pixel(0, 0).0.iter().all(|channel| *channel > 240));
    assert!(read.get_pixel(15, 0).0.iter().all(|channel| *channel < 15));
    assert_eq!(inside(3000, 2000, 1568), (1568, 1045));
    assert_eq!(inside(30, 20, 1568), (30, 20));
}

#[test]
fn an_avif_and_an_svg_are_read_at_their_own_size() {
    let avif = encoded(&half_clear(), ImageFormat::Avif);
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="8"/>"#;

    let read = decode(&avif, false).expect("an AVIF");
    assert_eq!((read.width(), read.height()), (16, 8));
    let read = decode(svg, false).expect("an SVG");
    assert_eq!((read.width(), read.height()), (12, 8));
}
