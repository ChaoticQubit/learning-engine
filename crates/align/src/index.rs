use std::collections::HashMap;

const GRAM: usize = 8;
/// Which part of the letter runs is kept, chosen by what they hold, so that a
/// page and a reading of it keep the same ones.
const ONE_IN: u64 = 4;
const SEED: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// Which pages hold which runs of letters: one number for each run and page,
/// the run above and the page below, in order.
pub(crate) struct Index {
    postings: Vec<u64>,
    pages: u32,
}

impl Index {
    /// `bytes` is the length of all the texts, which bounds the room needed.
    pub(crate) fn new(pages: impl Iterator<Item = Vec<char>>, bytes: usize) -> Self {
        let mut postings = Vec::with_capacity(bytes / ONE_IN as usize);
        let mut count = 0;
        for (page, letters) in (0_u32..).zip(pages) {
            postings.extend(runs(&letters).map(|run| posting(run, page)));
            count = page + 1;
        }
        postings.sort_unstable();
        postings.dedup();
        postings.shrink_to_fit();
        Self {
            postings,
            pages: count,
        }
    }

    pub(crate) fn pages(&self) -> u32 {
        self.pages
    }

    /// The pages that share runs with `read`, best first. A run on few pages
    /// counts for more than one on many.
    pub(crate) fn ranked(&self, read: &[char]) -> Vec<(u32, f64)> {
        let mut wanted: Vec<u32> = runs(read).collect();
        wanted.sort_unstable();
        wanted.dedup();
        let mut scores: HashMap<u32, f64> = HashMap::new();
        for run in wanted {
            self.count(run, &mut scores);
        }
        let mut ranked: Vec<(u32, f64)> = scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked
    }

    fn count(&self, run: u32, scores: &mut HashMap<u32, f64>) {
        let start = self.postings.partition_point(|&at| at < posting(run, 0));
        let rest = &self.postings[start..];
        let held = &rest[..rest.partition_point(|&at| at <= posting(run, u32::MAX))];
        let weight = (1.0 + f64::from(self.pages) / held.len().max(1) as f64).ln();
        for &at in held {
            *scores.entry(at as u32).or_default() += weight;
        }
    }
}

fn posting(run: u32, page: u32) -> u64 {
    (u64::from(run) << 32) | u64::from(page)
}

fn runs(letters: &[char]) -> impl Iterator<Item = u32> {
    let hashes = letters.windows(GRAM).map(hash);
    let kept = hashes.filter(|hash| hash % ONE_IN == 0);
    kept.map(|hash| (hash >> 32) as u32)
}

fn hash(run: &[char]) -> u64 {
    let mixed = run.iter().fold(SEED, |hash, &letter| {
        (hash ^ u64::from(letter)).wrapping_mul(PRIME)
    });
    (mixed ^ (mixed >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9)
}
