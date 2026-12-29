use contract::{Grey, Picture, PictureError};
use gateway_ocr::{Languages, OcrError, Pixels, TextReader};
use ocr_apple::AppleReader;

#[test]
fn nothing_can_read_on_this_device() -> Result<(), PictureError> {
    let picture = Picture::<Grey>::new(1, 1, vec![0])?;
    let reader = AppleReader;
    let read = reader.read(Pixels::from(&picture), &Languages::default());
    assert_eq!(read, Err(OcrError::NoReader));
    assert_eq!(reader.warm_up(), Err(OcrError::NoReader));
    Ok(())
}
