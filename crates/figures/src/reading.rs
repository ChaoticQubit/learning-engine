use crate::area::Area;
use crate::blocks::blocks;
use crate::book::Book;
use crate::sheet::Sheet;

/// The share of a line inside a caption from which it is part of it.
const CAPTIONED: f32 = 0.8;

/// The text of a page, one block after the other, without captions, running
/// heads and page numbers. Words parted at the end of a line are whole again.
pub(crate) fn text_of(sheet: &Sheet, book: &Book, captions: &[Area]) -> String {
    let blocks = blocks(&sheet.lines);
    let lines = blocks.iter().flat_map(|block| &block.lines);
    let lines = lines.map(|&at| &sheet.lines[at]).filter(|line| {
        let captioned = captions
            .iter()
            .any(|one| line.area.share_in(one) > CAPTIONED);
        !captioned && !book.is_furniture(line, sheet.size)
    });
    let mut text = String::new();
    for line in lines {
        let parted = text.ends_with('-') && line.text.starts_with(char::is_lowercase);
        if parted {
            text.pop();
        } else if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&line.text);
    }
    text
}
