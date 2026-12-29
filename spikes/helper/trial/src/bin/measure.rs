use std::error::Error;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gate::{PageReader, Word};
use host::{Folder, Remote};
use reader::FixedReader;

const RUNS: usize = 10;
const HUNDRED_MB: usize = 100_000_000;

/// A scratch folder with an installed program, a page and the answer it must give.
struct Bed {
    dir: tempfile::TempDir,
    page: PathBuf,
    expected: Vec<Word>,
}

impl Bed {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = tempfile::tempdir()?;
        let page = dir.path().join("page.txt");
        std::fs::write(&page, "one two\nthree\n")?;
        let expected = FixedReader.read(&page)?;
        Ok(Self {
            dir,
            page,
            expected,
        })
    }

    fn install(&self, name: &str, program: &Path) -> Result<Folder, Box<dyn Error>> {
        let key = trial::signing_key(7);
        let source = self.dir.path().join(format!("{name} source"));
        trial::publish(&source, program, "1.0.0", &key)?;
        let folder = Folder::new(self.dir.path().join(name));
        host::install(&folder, &key.verifying_key(), &source)?;
        Ok(folder)
    }

    fn ask(&self, reader: &dyn PageReader) -> Result<Duration, Box<dyn Error>> {
        let began = Instant::now();
        let words = reader.read(black_box(&self.page))?;
        let took = began.elapsed();
        assert_eq!(words, self.expected, "a wrong answer was timed");
        Ok(took)
    }
}

fn remote(folder: &Folder) -> Remote {
    Remote::new(
        folder.clone(),
        trial::signing_key(7).verifying_key(),
        Duration::from_secs(60),
    )
}

fn show(
    what: &str,
    mut run: impl FnMut(usize) -> Result<Duration, Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    let mut times = (0..RUNS).map(&mut run).collect::<Result<Vec<_>, _>>()?;
    times.sort();
    let median = (times[RUNS / 2 - 1] + times[RUNS / 2]) / 2;
    println!(
        "{what} | {median:?} | {:?} | {:?}",
        times[RUNS - 1],
        times[0]
    );
    Ok(())
}

fn check_time(folder: &Folder) -> Result<Duration, Box<dyn Error>> {
    let began = Instant::now();
    black_box(host::check(folder, &trial::signing_key(7).verifying_key())?);
    Ok(began.elapsed())
}

fn calls(bed: &Bed, program: &Path) -> Result<(), Box<dyn Error>> {
    let folder = bed.install("small", program)?;
    show("first start after install, until the first answer", |run| {
        let fresh = bed.install(&format!("fresh {run}"), program)?;
        bed.ask(&remote(&fresh))
    })?;
    bed.ask(&remote(&folder))?;
    show("later start, until the first answer", |_| {
        bed.ask(&remote(&folder))
    })?;
    show("of which the check before the start", |_| {
        check_time(&folder)
    })?;
    let running = remote(&folder);
    bed.ask(&running)?;
    show("one call, program running", |_| bed.ask(&running))?;
    show("one call, linked in", |_| bed.ask(&FixedReader))
}

fn large(bed: &Bed) -> Result<(), Box<dyn Error>> {
    let file = bed.dir.path().join("large file");
    let mut state = 1_u32;
    let noise = std::iter::repeat_with(|| {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 16) as u8
    });
    std::fs::write(&file, noise.take(HUNDRED_MB).collect::<Vec<u8>>())?;
    let folder = bed.install("large", &file)?;
    show("check before the start, program of 100 MB", |_| {
        check_time(&folder)
    })
}

fn keep_every_core_busy() -> Result<(), Box<dyn Error>> {
    for _ in 0..std::thread::available_parallelism()?.get() {
        std::thread::spawn(|| {
            loop {
                black_box(0_u64);
            }
        });
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let program = words
        .first()
        .ok_or("give the path of reader-program, then `busy` if wanted")?;
    if words.get(1).is_some_and(|word| word == "busy") {
        keep_every_core_busy()?;
        std::thread::sleep(Duration::from_secs(3));
    }
    let bed = Bed::new()?;
    println!(
        "size of the program: {} bytes",
        std::fs::metadata(program)?.len()
    );
    println!("what | median | worst | best");
    calls(&bed, Path::new(program))?;
    large(&bed)
}
