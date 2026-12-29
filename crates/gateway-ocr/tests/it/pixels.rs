use contract::{Colour, Grey, Picture, PictureError};
use gateway_ocr::{MOST_PIXELS, MOST_SIDE, OcrError, Pixels};

fn grey(width: u32, height: u32) -> Result<Picture<Grey>, PictureError> {
    Picture::new(width, height, vec![0; (width * height) as usize])
}

#[test]
fn grey_and_colour_pictures_give_their_size() -> Result<(), PictureError> {
    let grey = grey(3, 2)?;
    let colour = Picture::<Colour>::new(4, 5, vec![0; 80])?;
    let seen = [Pixels::from(&grey), Pixels::from(&colour)];
    let sizes = seen.map(|pixels| (pixels.width(), pixels.height()));
    assert_eq!(sizes, [(3, 2), (4, 5)]);
    Ok(())
}

#[test]
fn a_picture_past_a_limit_is_too_large() -> Result<(), PictureError> {
    let tall = (MOST_PIXELS / u64::from(MOST_SIDE)) as u32 + 1;
    for (width, height) in [(MOST_SIDE + 1, 1), (1, MOST_SIDE + 1), (MOST_SIDE, tall)] {
        let picture = grey(width, height)?;
        assert_eq!(Pixels::from(&picture).check(), Err(OcrError::TooLarge));
    }
    assert_eq!(Pixels::from(&grey(MOST_SIDE, 1)?).check(), Ok(()));
    Ok(())
}
