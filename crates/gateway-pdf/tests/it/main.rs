use std::sync::Arc;
use std::thread;

use contract::{CharRange, PageIndex, Rect};
use gateway_pdf::{
    LongestSide, PageWords, PdfDocument, PdfError, PdfReader, Picture, ValueError, Word,
};

const PAGE: &str = "Café naïve 漢字 🧪 end";

fn word(start: u32, end: u32) -> Word {
    Word {
        range: CharRange::new(start, end).expect("a range"),
        place: Rect::new(0.1, 0.2, 0.3, 0.4).expect("a place"),
    }
}

fn page(text: &str, ranges: &[(u32, u32)]) -> Result<PageWords, ValueError> {
    let words = ranges.iter().map(|&(start, end)| word(start, end));
    PageWords::new(text.to_owned(), words.collect())
}

fn read(page: &PageWords) -> Vec<&str> {
    let words = page.words().iter();
    words.filter_map(|word| page.word_text(word)).collect()
}

#[test]
fn word_text_counts_characters_not_bytes() {
    let ranges = [(0, 4), (5, 10), (11, 13), (14, 15), (16, 19)];
    let words = page(PAGE, &ranges).expect("valid words");

    assert_eq!(words.text(), PAGE);
    assert_eq!(words.words().len(), ranges.len());
    assert_eq!(read(&words), ["Café", "naïve", "漢字", "🧪", "end"]);
    let touching = page("éé 漢", &[(0, 1), (1, 3), (3, 4)]).expect("valid words");
    assert_eq!(read(&touching), ["é", "é ", "漢"]);
}

#[test]
fn an_accent_of_its_own_counts_as_a_character() {
    let words = page("cafe\u{301} noir", &[(0, 5), (6, 10)]).expect("valid words");

    assert_eq!(read(&words), ["cafe\u{301}", "noir"]);
}

#[test]
fn errors_say_what_was_wrong() {
    let count = PdfError::NoSuchPage {
        page: PageIndex::new(7),
        count: 5,
    };
    let pixels = Picture::new(2, 3, vec![0; 5]).expect_err("too few bytes");
    let side = LongestSide::new(8_001).expect_err("too long");
    let cases = [
        (count.to_string(), vec!["index 7", "5 pages"]),
        (PdfError::Locked.to_string(), vec!["password"]),
        (pixels.to_string(), vec!["5 bytes", "2 x 3"]),
        (side.to_string(), vec!["8001", "1 to 8000"]),
    ];

    for (text, parts) in cases {
        assert!(parts.iter().all(|part| text.contains(part)), "{text}");
    }
}

#[test]
fn a_page_without_words_is_valid() {
    for text in ["", " \n "] {
        let words = page(text, &[]).expect("a scan has no words");

        assert_eq!((words.text(), words.words()), (text, &[][..]));
    }
}

#[test]
fn a_word_of_another_page_reads_nothing() {
    let words = page("one two", &[(0, 3), (4, 7)]).expect("valid words");

    for foreign in [word(0, 2), word(1, 3), word(4, 9), word(90, 99)] {
        assert_eq!(words.word_text(&foreign), None);
    }
}

#[test]
fn every_word_of_a_long_page_is_read() {
    let text = "né ".repeat(20_000);
    let ranges: Vec<_> = (0..20_000).map(|at| (at * 3, at * 3 + 2)).collect();
    let words = page(&text, &ranges).expect("valid words");

    assert_eq!(read(&words), vec!["né"; 20_000]);
}

#[test]
fn words_made_wrong_are_refused() {
    let order = |word| Err(ValueError::WordOrder { word });
    let past_end = |word| Err(ValueError::WordPastEnd { word });
    let cases = [
        (page("abcdef", &[(0, 3), (2, 5)]), order(1)),
        (page("abcdef", &[(3, 5), (0, 2)]), order(1)),
        (page("abcdef", &[(0, 3), (0, 3)]), order(1)),
        (page("éé", &[(0, 3)]), past_end(0)),
        (page("éé", &[(0, 1), (3, 4)]), past_end(1)),
        (page("", &[(0, 1)]), past_end(0)),
        (
            page("a \u{3000}\n b", &[(0, 1), (1, 4)]),
            Err(ValueError::BlankWord { word: 1 }),
        ),
    ];
    for (row, (made, refused)) in cases.into_iter().enumerate() {
        assert_eq!(made, refused, "row {row}");
    }
}

#[test]
fn a_picture_keeps_its_size_and_pixels() {
    let pixels: Vec<u8> = (0..24).collect();
    let picture = Picture::new(3, 2, pixels.clone()).expect("a picture");

    assert_eq!((picture.width(), picture.height()), (3, 2));
    assert_eq!(picture.pixels(), pixels);
}

#[test]
fn a_picture_with_a_wrong_size_is_refused() {
    let count = |width, height, bytes| ValueError::PixelCount {
        width,
        height,
        bytes,
    };
    let cases = [
        (0, 1, 0, ValueError::NoSide),
        (1, 0, 0, ValueError::NoSide),
        (3, 2, 23, count(3, 2, 23)),
        (3, 2, 25, count(3, 2, 25)),
        (1 << 30, 1, 0, count(1 << 30, 1, 0)),
        (1 << 16, 1 << 16, 0, count(1 << 16, 1 << 16, 0)),
        (u32::MAX, u32::MAX, 4, count(u32::MAX, u32::MAX, 4)),
    ];
    for (width, height, bytes, refused) in cases {
        let made = Picture::new(width, height, vec![0; bytes]);

        assert_eq!(made, Err(refused), "{width} x {height}, {bytes} bytes");
    }
}

#[test]
fn the_longest_side_is_1_to_8000() {
    for side in [1, 8_000] {
        assert_eq!(LongestSide::new(side).map(LongestSide::get), Ok(side));
    }
    for side in [0, 8_001, u32::MAX] {
        let refused = Err(ValueError::LongestSide { side });

        assert_eq!(LongestSide::new(side), refused);
    }
}

#[test]
fn debug_prints_counts_and_no_content() {
    let words = page("zyzzyva é", &[(0, 7)]).expect("valid words");
    let picture = Picture::new(2, 1, vec![171; 8]).expect("a picture");

    assert_eq!(
        format!("{words:?}"),
        "PageWords { characters: 9, words: 1 }"
    );
    assert_eq!(
        format!("{picture:?}"),
        "Picture { width: 2, height: 1, bytes: 8 }"
    );
}

struct FakeReader;

struct FakeDocument(Arc<[u8]>);

impl PdfReader for FakeReader {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        Ok(Box::new(FakeDocument(pdf)))
    }
}

impl PdfDocument for FakeDocument {
    fn page_count(&self) -> u32 {
        u32::try_from(self.0.len()).unwrap_or(u32::MAX)
    }

    fn words(&self, _: PageIndex) -> Result<PageWords, PdfError> {
        page("fake", &[(0, 4)]).map_err(|_| PdfError::Failed)
    }

    fn picture(&self, _: PageIndex, side: LongestSide) -> Result<Picture, PdfError> {
        let bytes = side.get() as usize * 4;
        Picture::new(side.get(), 1, vec![255; bytes]).map_err(|_| PdfError::Failed)
    }
}

#[test]
fn a_reader_and_its_document_work_on_another_thread() {
    let reader: Arc<dyn PdfReader> = Arc::new(FakeReader);
    let document = reader.open(Arc::from([1, 2])).expect("a document");

    let worker = thread::spawn(move || {
        let side = LongestSide::new(5).expect("a side");
        let words = document.words(PageIndex::new(1)).expect("words");
        let picture = document.picture(PageIndex::new(0), side).expect("picture");
        let pages = document.page_count();
        (pages, words.text().to_owned(), picture.width())
    });

    let seen = worker.join().expect("the thread ends");
    assert_eq!(seen, (2, "fake".to_owned(), 5));
}
