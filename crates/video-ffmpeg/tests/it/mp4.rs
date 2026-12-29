//! An mp4 file written byte by byte. Each of its tracks says it holds `frames`
//! frames of one byte, and holds none of them.

fn numbers(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_be_bytes())
        .collect()
}

fn boxed(kind: &[u8; 4], parts: &[&[u8]]) -> Vec<u8> {
    let content = parts.concat();
    let size = u32::try_from(content.len() + 8).expect("a small box");
    [&size.to_be_bytes()[..], kind, &content].concat()
}

/// A box that starts with a version and flags of zero.
fn full(kind: &[u8; 4], content: &[u8]) -> Vec<u8> {
    boxed(kind, &[&[0; 4], content])
}

fn matrix() -> Vec<u8> {
    numbers(&[0x1_0000, 0, 0, 0, 0x1_0000, 0, 0, 0, 0x4000_0000])
}

fn picture_entry() -> Vec<u8> {
    let mut content = [&[0; 6][..], &[0, 1], &[0; 16]].concat();
    content.extend([0, 64, 0, 64]);
    content.extend(numbers(&[0x48_0000, 0x48_0000, 0]));
    content.extend([0, 1]);
    content.extend([0; 32]);
    content.extend([0, 24, 0xff, 0xff]);
    boxed(b"avc1", &[&content])
}

fn samples(frames: u32) -> Vec<u8> {
    let entry = picture_entry();
    let described = full(b"stsd", &[&numbers(&[1])[..], &entry].concat());
    let times = full(b"stts", &numbers(&[1, frames, 1]));
    let chunks = full(b"stsc", &numbers(&[1, 1, frames, 1]));
    let sizes = full(b"stsz", &numbers(&[1, frames]));
    let places = full(b"stco", &numbers(&[1, 40]));
    boxed(b"stbl", &[&described, &times, &chunks, &sizes, &places])
}

fn track(number: u32, frames: u32) -> Vec<u8> {
    let head = [
        numbers(&[0, 0, number, 0, 1000, 0, 0, 0, 0]),
        matrix(),
        numbers(&[64 << 16, 64 << 16]),
    ];
    let timed = full(b"mdhd", &numbers(&[0, 0, frames, frames, 0]));
    let kind = [&numbers(&[0])[..], b"vide", &numbers(&[0, 0, 0]), &[0]].concat();
    let handler = full(b"hdlr", &kind);
    let seen = full(b"vmhd", &numbers(&[0, 0]));
    let held = boxed(b"minf", &[&seen, &samples(frames)]);
    let media = boxed(b"mdia", &[&timed, &handler, &held]);
    boxed(b"trak", &[&full(b"tkhd", &head.concat()), &media])
}

/// Less than a kilobyte for each track.
pub(crate) fn many_frames(tracks: u32, frames: u32) -> Vec<u8> {
    let mut head = numbers(&[0, 0, 1000, 1000, 0x1_0000]);
    head.extend([1, 0]);
    head.extend([0; 10]);
    head.extend(matrix());
    head.extend([0; 24]);
    head.extend(numbers(&[tracks + 1]));
    let mut content = full(b"mvhd", &head);
    content.extend((1..=tracks).flat_map(|number| track(number, frames)));
    let kind = boxed(b"ftyp", &[b"isom", &numbers(&[0]), b"isom"]);
    let data = boxed(b"mdat", &[&[0; 64]]);
    [kind, data, boxed(b"moov", &[&content])].concat()
}
