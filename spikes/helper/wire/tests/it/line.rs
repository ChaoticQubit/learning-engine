use std::io::{BufReader, Read};

use wire::{Line, read_line};

#[test]
fn lines_come_one_at_a_time_and_an_open_line_is_partial() {
    let mut input: &[u8] = b"one\ntwo\nthr";

    assert_eq!(
        read_line(&mut input, 8).expect("read"),
        Line::Full(b"one".to_vec())
    );
    assert_eq!(
        read_line(&mut input, 8).expect("read"),
        Line::Full(b"two".to_vec())
    );
    assert_eq!(read_line(&mut input, 8).expect("read"), Line::Partial);
    assert_eq!(read_line(&mut input, 8).expect("read"), Line::End);
}

#[test]
fn a_line_of_exactly_the_limit_fits() {
    let mut input: &[u8] = b"1234\n";

    assert_eq!(
        read_line(&mut input, 4).expect("read"),
        Line::Full(b"1234".to_vec())
    );
}

#[test]
fn a_long_line_is_given_up_after_little_more_than_the_limit() {
    let mut source = std::io::repeat(b'x').take(1 << 30);
    let mut input = BufReader::with_capacity(1024, &mut source);

    assert_eq!(read_line(&mut input, 4096).expect("read"), Line::TooLong);
    assert!((1 << 30) - source.limit() <= 4096 + 1024);
}
