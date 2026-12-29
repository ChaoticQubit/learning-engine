use gateway_ocr::Pixels;

const FILE_HEADER: u32 = 14;
const INFO_HEADER: u32 = 40;

/// The pixels as an uncompressed BMP, which Vision opens without a copy of the
/// picture being made in any other library. The alpha of colour is left out.
pub(super) fn bmp(pixels: Pixels<'_>) -> Vec<u8> {
    let (width, height) = (pixels.width(), pixels.height());
    let (bits, shades) = match pixels {
        Pixels::Grey(_) => (8, 256),
        Pixels::Colour(_) => (24, 0),
    };
    let row = (width * bits / 8).next_multiple_of(4);
    let start = FILE_HEADER + INFO_HEADER + shades * 4;
    let length = start + row * height;
    let mut out = Vec::with_capacity(length as usize);
    out.extend_from_slice(b"BM");
    for field in [length, 0, start, INFO_HEADER, width, height.wrapping_neg()] {
        out.extend_from_slice(&field.to_le_bytes());
    }
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&(bits as u16).to_le_bytes());
    for field in [0, row * height, 0, 0, shades, 0] {
        out.extend_from_slice(&field.to_le_bytes());
    }
    for shade in 0..shades {
        out.extend_from_slice(&[shade as u8, shade as u8, shade as u8, 0]);
    }
    rows(&mut out, pixels, row as usize);
    debug_assert_eq!(out.len(), length as usize, "a BMP of the wrong length");
    out
}

/// Adds the rows from the top, each filled with zeros to `row` bytes.
fn rows(out: &mut Vec<u8>, pixels: Pixels<'_>, row: usize) {
    let width = pixels.width() as usize;
    match pixels {
        Pixels::Grey(picture) => {
            for line in picture.pixels().chunks_exact(width) {
                out.extend_from_slice(line);
                out.resize(out.len() + row - width, 0);
            }
        }
        Pixels::Colour(picture) => {
            for line in picture.pixels().chunks_exact(width * 4) {
                let (dots, _) = line.as_chunks::<4>();
                out.extend(dots.iter().flat_map(|&[r, g, b, _]| [b, g, r]));
                out.resize(out.len() + row - width * 3, 0);
            }
        }
    }
}
