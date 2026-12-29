use gateway_pdf::Picture;

use crate::EngineError;

/// The pixels as a PNG file.
pub(crate) fn png(picture: &Picture) -> Result<Vec<u8>, EngineError> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, picture.width(), picture.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let written = encoder.write_header().and_then(|mut writer| {
        writer.write_image_data(picture.pixels())?;
        writer.finish()
    });
    written.map_err(|_| EngineError::internal())?;
    Ok(file)
}
