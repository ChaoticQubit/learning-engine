/// The most of one letter a numeral starts with, past which it is cut anyway.
const MOST_REPEATED: u64 = gateway_pdf::LONGEST_LABEL as u64;

const ROMAN: [(u64, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

/// `number`, which is 1 or more, in the style a label range names: `D`, `R`,
/// `r`, `A` or `a`. Empty for any other. A huge number is cut short.
pub(crate) fn numeral(style: &[u8], number: u64) -> String {
    match style {
        b"D" => number.to_string(),
        b"R" => roman(number),
        b"r" => roman(number).to_ascii_lowercase(),
        b"A" => letters('A', number),
        b"a" => letters('a', number),
        _ => String::new(),
    }
}

fn roman(number: u64) -> String {
    let thousands = (number / 1000).min(MOST_REPEATED);
    let mut written = "M".repeat(usize::try_from(thousands).unwrap_or_default());
    let mut left = number % 1000;
    for (value, sign) in ROMAN {
        while left >= value {
            written.push_str(sign);
            left -= value;
        }
    }
    written
}

/// `A` to `Z`, then `AA` to `ZZ`, and so on.
fn letters(first: char, number: u64) -> String {
    let place = number.saturating_sub(1);
    let letter = u8::try_from(place % 26).map_or(first, |at| char::from(first as u8 + at));
    let times = (place / 26 + 1).min(MOST_REPEATED);
    String::from(letter).repeat(usize::try_from(times).unwrap_or_default())
}
