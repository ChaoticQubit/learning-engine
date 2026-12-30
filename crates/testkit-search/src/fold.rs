const ACCENTED: [(char, &str); 6] = [
    ('a', "àáâãäå"),
    ('c', "ç"),
    ('e', "èéêë"),
    ('i', "ìíîï"),
    ('o', "òóôõö"),
    ('u', "ùúûü"),
];

/// The word without capitals and without the accents of Latin letters.
pub(crate) fn folded(word: &str) -> String {
    let small = word.to_lowercase();
    let kept = small
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c));
    kept.map(|letter| {
        let plain = ACCENTED.iter().find(|(_, all)| all.contains(letter));
        plain.map_or(letter, |(plain, _)| *plain)
    })
    .collect()
}
