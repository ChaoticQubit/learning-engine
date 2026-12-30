/// A question about a figure that the program words and settles itself: of
/// `options` only the one at `right` is right, and `proof` holds what decides
/// it, so that the question can be checked again and explained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question<Kind, Proof> {
    pub kind: Kind,
    pub wording: String,
    pub options: Vec<String>,
    pub right: usize,
    pub proof: Proof,
}

/// The languages that questions are worded in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
}

impl Language {
    pub(crate) const ALL: [Self; 1] = [Self::English];
}

pub(crate) const FEWEST_OPTIONS: usize = 3;
pub(crate) const MOST_OPTIONS: usize = 4;

/// What an option reads as: two that differ in capitals alone read the same.
pub(crate) fn read_as(option: &str) -> String {
    option.to_lowercase()
}

/// Whether there are enough options and not too many, no two of which read the
/// same, and the right one is among them.
pub(crate) fn offered(options: &[String], right: usize) -> bool {
    let mut read: Vec<String> = options.iter().map(|one| read_as(one)).collect();
    read.sort_unstable();
    read.dedup();
    let count = options.len();
    (FEWEST_OPTIONS..=MOST_OPTIONS).contains(&count) && read.len() == count && right < count
}

/// The marks that set a name apart in a sentence. Questions about lines and
/// about values are stored with different ones.
#[derive(Clone, Copy)]
pub(crate) enum Marks {
    Curly,
    Straight,
}

pub(crate) fn set_apart(name: &str, marks: Marks) -> String {
    match marks {
        Marks::Curly => format!("\u{201c}{name}\u{201d}"),
        Marks::Straight => format!("\"{name}\""),
    }
}

/// Puts the options in an order that the seed, the wording and the option
/// itself fix, and says where the first one went. It takes the right one there.
pub(crate) fn arranged<T>(
    mut options: Vec<T>,
    seed: u64,
    wording: &str,
    text: impl Fn(&T) -> &str,
) -> (Vec<T>, usize) {
    let mut order: Vec<usize> = (0..options.len()).collect();
    order.sort_by_cached_key(|&at| mixed(seed, &[wording, text(&options[at])]));
    let right = order.iter().position(|&at| at == 0).unwrap_or(0);
    let mut taken: Vec<Option<T>> = options.drain(..).map(Some).collect();
    let options = order.iter().filter_map(|&at| taken[at].take()).collect();
    (options, right)
}

/// FNV-1a, which gives the same number on every machine and version.
fn mixed(seed: u64, words: &[&str]) -> u64 {
    let bytes = words
        .iter()
        .flat_map(|word| word.bytes().chain(std::iter::once(0)));
    let all = seed.to_le_bytes().into_iter().chain(bytes);
    all.fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
