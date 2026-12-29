use contract::{Colour, Grey, LongestSide, Picture, PictureError};

#[test]
fn a_picture_keeps_its_size_and_pixels() {
    let pixels: Vec<u8> = (0..24).collect();
    let colour = <Picture>::new(3, 2, pixels.clone()).expect("a picture");
    let grey = Picture::<Grey>::new(6, 4, pixels.clone()).expect("a picture");

    assert_eq!((colour.width(), colour.height()), (3, 2));
    assert_eq!(colour.pixels(), pixels);
    assert_eq!((grey.width(), grey.height()), (6, 4));
    assert_eq!(grey.pixels(), pixels);
}

fn assert_refused_sizes<K: contract::PixelKind + std::fmt::Debug + PartialEq>(bytes_each: u64) {
    let count = |width, height, bytes| PictureError::PixelCount {
        width,
        height,
        bytes,
    };
    let right = usize::try_from(6 * bytes_each).expect("a small number");
    let cases = [
        (0, 1, 0, PictureError::NoSide),
        (1, 0, 0, PictureError::NoSide),
        (3, 2, right - 1, count(3, 2, right - 1)),
        (3, 2, right + 1, count(3, 2, right + 1)),
        (1 << 30, 1, 0, count(1 << 30, 1, 0)),
        (1 << 16, 1 << 16, 0, count(1 << 16, 1 << 16, 0)),
        (u32::MAX, u32::MAX, 4, count(u32::MAX, u32::MAX, 4)),
    ];
    for (width, height, bytes, refused) in cases {
        let made = Picture::<K>::new(width, height, vec![0; bytes]);

        assert_eq!(made, Err(refused), "{width} x {height}, {bytes} bytes");
    }
}

#[test]
fn a_picture_with_a_wrong_size_is_refused() {
    assert_refused_sizes::<Colour>(4);
    assert_refused_sizes::<Grey>(1);
}

#[test]
fn the_longest_side_is_1_to_8000() {
    for side in [1, 8_000] {
        assert_eq!(LongestSide::new(side).map(LongestSide::get), Ok(side));
    }
    for side in [0, 8_001, u32::MAX] {
        let refused = Err(PictureError::LongestSide { side });

        assert_eq!(LongestSide::new(side), refused);
    }
}

#[test]
fn debug_prints_counts_and_no_pixels() {
    let colour = <Picture>::new(2, 1, vec![171; 8]).expect("a picture");
    let grey = Picture::<Grey>::new(2, 1, vec![171; 2]).expect("a picture");

    assert_eq!(
        format!("{colour:?}"),
        "Picture { width: 2, height: 1, bytes: 8 }"
    );
    assert_eq!(
        format!("{grey:?}"),
        "Picture { width: 2, height: 1, bytes: 2 }"
    );
}

#[test]
fn every_refusal_says_why() {
    let cases = [
        (PictureError::NoSide, "a side of the picture is 0"),
        (
            PictureError::PixelCount {
                width: 2,
                height: 3,
                bytes: 5,
            },
            "5 bytes do not fill a picture of 2 x 3 pixels",
        ),
        (
            PictureError::LongestSide { side: 9_000 },
            "longest side 9000 is not 1 to 8000 pixels",
        ),
    ];
    for (error, said) in cases {
        assert_eq!(error.to_string(), said);
    }
}
