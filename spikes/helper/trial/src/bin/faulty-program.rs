use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use gate::{PageReader, ReadError, Word};

/// Misbehaves according to the name of the page it is asked to read.
struct Faulty;

impl PageReader for Faulty {
    fn read(&self, path: &Path) -> Result<Vec<Word>, ReadError> {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        match name.split('.').next().unwrap_or_default() {
            "crash" => std::process::exit(3),
            "hang" => sleep_for_ever(),
            "half-then-end" => end_after(b"{\"version\":1,"),
            "half-then-hang" => hang_after(b"{\"version\":1,"),
            "endless" => pour(io::stdout().lock(), 100),
            "noisy" => pour(io::stderr().lock(), 100),
            "flood" => loop {
                pour_block(&mut io::stderr().lock());
            },
            "wrong-id" => hang_after(b"{\"version\":1,\"id\":999,\"reply\":{\"words\":[]}}\n"),
            "wrong-version" => hang_after(b"{\"version\":9,\"id\":1,\"reply\":{\"words\":[]}}\n"),
            "not-json" => hang_after(b"hello\n"),
            _ => {}
        }
        reader::FixedReader.read(path)
    }
}

fn sleep_for_ever() -> ! {
    loop {
        std::thread::sleep(Duration::from_secs(60));
    }
}

fn write_raw(bytes: &[u8]) {
    let mut out = io::stdout().lock();
    if out.write_all(bytes).and_then(|()| out.flush()).is_err() {
        std::process::exit(4);
    }
}

fn end_after(bytes: &[u8]) -> ! {
    write_raw(bytes);
    std::process::exit(0)
}

fn hang_after(bytes: &[u8]) -> ! {
    write_raw(bytes);
    sleep_for_ever()
}

fn pour_block(into: &mut impl Write) {
    if into.write_all(&[b'x'; 64 * 1024]).is_err() {
        std::process::exit(5);
    }
}

fn pour(mut into: impl Write, mebibytes: usize) {
    for _ in 0..mebibytes * 16 {
        pour_block(&mut into);
    }
}

fn main() -> io::Result<()> {
    let _alive = trial::hold_life_lock()?;
    reader_program::serve(&Faulty)
}
