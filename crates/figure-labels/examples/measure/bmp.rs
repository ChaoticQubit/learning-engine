//! A picture as a BMP file, to look at.

use contract::Picture;

const HEADERS: u32 = 14 + 40;

pub(crate) fn write(path: &str, picture: &Picture) {
    let (wide, high) = (picture.width(), picture.height());
    let size = HEADERS + wide * high * 4;
    let mut bytes = Vec::with_capacity(size as usize);
    bytes.extend(b"BM");
    bytes.extend(
        [size, 0, HEADERS, 40]
            .iter()
            .flat_map(|one| one.to_le_bytes()),
    );
    bytes.extend(wide.to_le_bytes());
    bytes.extend((-(high as i32)).to_le_bytes());
    bytes.extend([1_u16, 32].iter().flat_map(|one| one.to_le_bytes()));
    bytes.extend([0_u8; 24]);
    for pixel in picture.pixels().as_chunks::<4>().0 {
        let &[red, green, blue, alpha] = pixel;
        bytes.extend([blue, green, red, alpha]);
    }
    std::fs::write(path, bytes).expect("a file");
}
