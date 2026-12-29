use std::io::{self, BufRead};

/// What one bounded read of a line found.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    Full(Vec<u8>),
    Partial,
    TooLong,
    End,
}

/// Reads up to the next line end and never holds more than `max` bytes.
pub fn read_line(from: &mut impl BufRead, max: usize) -> io::Result<Line> {
    let mut held = Vec::new();
    loop {
        let block = match from.fill_buf() {
            Err(why) if why.kind() == io::ErrorKind::Interrupted => continue,
            block => block?,
        };
        if block.is_empty() {
            return Ok(if held.is_empty() {
                Line::End
            } else {
                Line::Partial
            });
        }
        let end = block.iter().position(|byte| *byte == b'\n');
        let part = &block[..end.unwrap_or(block.len())];
        if held.len() + part.len() > max {
            return Ok(Line::TooLong);
        }
        held.extend_from_slice(part);
        let used = part.len() + usize::from(end.is_some());
        from.consume(used);
        if end.is_some() {
            return Ok(Line::Full(held));
        }
    }
}
