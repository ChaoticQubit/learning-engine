/// Numbers that look random and are the same on every run.
pub(crate) struct Seeded(u64);

impl Seeded {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub(crate) fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    pub(crate) fn happens(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn letter(&mut self) -> char {
        char::from(b'a' + self.below(26) as u8)
    }

    fn word(&mut self) -> String {
        let length = 2 + self.below(8);
        (0..length).map(|_| self.letter()).collect()
    }
}

const COMMON: [&str; 10] = [
    "the", "of", "and", "to", "in", "that", "it", "is", "was", "for",
];
pub(crate) const LINES: usize = 30;
const WORDS_IN_A_LINE: usize = 9;

fn line(words: &[String], seeded: &mut Seeded) -> String {
    let picked = (0..WORDS_IN_A_LINE).map(|at| {
        if at % 3 == 1 {
            COMMON[seeded.below(COMMON.len())].to_owned()
        } else {
            words[seeded.below(words.len())].clone()
        }
    });
    picked.collect::<Vec<_>>().join(" ")
}

/// Pages of one book: a running head, the printed page number and lines made
/// from one stock of words.
pub(crate) fn book(pages: usize) -> Vec<String> {
    let mut seeded = Seeded::new(7);
    let words: Vec<String> = (0..600).map(|_| seeded.word()).collect();
    (0..pages)
        .map(|page| {
            let lines = (0..LINES).map(|_| line(&words, &mut seeded));
            let body = lines.collect::<Vec<_>>().join("\n");
            format!("THE PRINCIPLES OF PSYCHOLOGY {page}\n{body}")
        })
        .collect()
}

fn garbled(word: &str, percent: usize, seeded: &mut Seeded) -> String {
    let letters = word.chars().map(|letter| {
        if !seeded.happens(percent) {
            return letter.to_string();
        }
        match letter {
            'm' => "rn".to_owned(),
            'l' => "1".to_owned(),
            _ => seeded.letter().to_string(),
        }
    });
    letters.collect()
}

/// A word as it was read, with the first and the last word of the page that it
/// comes from, counted between spaces.
pub(crate) struct Traced {
    pub(crate) text: String,
    pub(crate) first: usize,
    pub(crate) last: usize,
}

fn numbered_lines(text: &str) -> Vec<(usize, &str)> {
    let mut before = 0;
    let lines = text.lines().map(|line| {
        let first = before;
        before += line.split_whitespace().count();
        (first, line)
    });
    lines.collect()
}

fn split_or_joined(words: &mut Vec<Traced>, text: String, at: usize, seeded: &mut Seeded) {
    let whole = |text: String| Traced {
        text,
        first: at,
        last: at,
    };
    if seeded.happens(3) && text.len() > 3 {
        let (head, tail) = text.split_at(text.len() / 2);
        words.extend([whole(format!("{head}-")), whole(tail.to_owned())]);
    } else if let Some(last) = words.last_mut().filter(|_| seeded.happens(3)) {
        last.text.push_str(&text);
        last.first = last.first.min(at);
        last.last = last.last.max(at);
    } else {
        words.push(whole(text));
    }
}

/// What a machine reads from a picture of the text: wrong letters, words split
/// and joined, a lost line and a line read twice.
pub(crate) fn traced(text: &str, percent: usize, seed: u64) -> Vec<Traced> {
    let mut seeded = Seeded::new(seed);
    let mut lines = numbered_lines(text);
    let lost = 1 + seeded.below(lines.len() - 2);
    lines.remove(lost);
    let doubled = seeded.below(lines.len());
    lines.insert(doubled, lines[doubled]);
    let mut words = Vec::new();
    for (first, line) in lines {
        for (at, word) in (first..).zip(line.split_whitespace()) {
            let text = garbled(word, percent, &mut seeded);
            split_or_joined(&mut words, text, at, &mut seeded);
        }
    }
    words
}

pub(crate) fn reading(text: &str, percent: usize, seed: u64) -> Vec<String> {
    let words = traced(text, percent, seed).into_iter();
    words.map(|word| word.text).collect()
}

pub(crate) fn as_strs(words: &[String]) -> Vec<&str> {
    words.iter().map(String::as_str).collect()
}
