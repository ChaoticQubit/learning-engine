use std::io;

fn main() -> io::Result<()> {
    let _alive = trial::hold_life_lock()?;
    reader_program::serve(&reader::FixedReader)
}
