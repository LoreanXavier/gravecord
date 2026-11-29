use image::{ImageFormat, ImageResult, RgbaImage, imageops};
use std::io::Cursor;

/// Fit the artwork into the Dock icon's transparent margin.
pub(super) fn padded_png(source: &[u8]) -> ImageResult<Vec<u8>> {
    const CANVAS: u32 = 256;
    const ARTWORK: u32 = 210;

    let scaled = image::load_from_memory(source)?.resize(ARTWORK, ARTWORK, imageops::Lanczos3);
    let (width, height) = (scaled.width(), scaled.height());
    let mut canvas = RgbaImage::new(CANVAS, CANVAS);
    imageops::replace(
        &mut canvas,
        &scaled.into_rgba8(),
        i64::from((CANVAS - width) / 2),
        i64::from((CANVAS - height) / 2),
    );
    let mut png = Cursor::new(Vec::new());
    canvas.write_to(&mut png, ImageFormat::Png)?;
    Ok(png.into_inner())
}
