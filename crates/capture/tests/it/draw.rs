use contract::{Grey, Picture};

pub(crate) const WIDTH: u32 = 270;
pub(crate) const HEIGHT: u32 = 480;

const PAPER: u8 = 215;
const INK: u8 = 40;
const SKIN: u8 = 120;

/// How one frame shows what is in front of the camera.
#[derive(Clone, Copy)]
pub(crate) struct View {
    pub(crate) shift: (i32, i32),
    pub(crate) light: i32,
    pub(crate) noise: i32,
    pub(crate) blur: i32,
    /// The left edge of a hand that covers the lower part of the page.
    pub(crate) hand: Option<i32>,
    /// The next page, and from which column on it already shows.
    pub(crate) turned: Option<(u32, i32)>,
    /// The next page shows with no hand at its edge.
    pub(crate) bare: bool,
    /// A patterned table that leaves only the middle of the picture to the page.
    pub(crate) table: bool,
}

impl View {
    pub(crate) const PLAIN: Self = Self {
        shift: (0, 0),
        light: 0,
        noise: 0,
        blur: 0,
        hand: None,
        turned: None,
        bare: false,
        table: false,
    };
}

fn mixed(parts: [i32; 3]) -> u32 {
    parts.iter().fold(0x811c_9dc5, |sum, &part| {
        let sum = (sum ^ part.cast_unsigned()).wrapping_mul(0x0100_0193);
        sum ^ (sum >> 13)
    })
}

/// A page from here on holds one line and is blank else.
pub(crate) const NEARLY_BLANK: u32 = 90;

/// Pages share margins, lines and line count. Only the words differ.
fn ink(page: u32, x: i32, y: i32) -> bool {
    let (left, top) = (x - 24, y - 36);
    if !(0..222).contains(&left) || !(0..408).contains(&top) || top % 12 >= 7 {
        return false;
    }
    if page >= NEARLY_BLANK && top / 12 != 16 {
        return false;
    }
    let line = mixed([page.cast_signed(), top / 12, -1]);
    let letter = left / 6;
    let space = mixed([page.cast_signed(), top / 12, letter]) % 5 == 0;
    let ends = letter > 20 + i32::try_from(line % 17).unwrap_or(0);
    let dot = mixed([page.cast_signed(), x / 2 + 512 * (y / 2), 7]) % 2 == 0;
    !space && !ends && left % 6 < 5 && dot
}

fn surface(page: u32, view: View, x: i32, y: i32) -> i32 {
    let hand = view
        .hand
        .is_some_and(|edge| (edge..edge + 150).contains(&x) && y > 190);
    if hand {
        return i32::from(SKIN) + (x + y) / 40;
    }
    if view.table && !(182..298).contains(&y) {
        let wood = mixed([x / 3, y / 3, 11]) % 90;
        return i32::try_from(wood).unwrap_or(0) + 60;
    }
    let shown = match view.turned {
        Some((next, edge)) if x >= edge => next,
        Some((_, edge)) if !view.bare && x >= edge - 24 => return i32::from(SKIN),
        _ => page,
    };
    let (dx, dy) = view.shift;
    i32::from(if ink(shown, x - dx, y - dy) {
        INK
    } else {
        PAPER
    })
}

fn pixel(page: u32, view: View, frame: i32, x: i32, y: i32) -> u8 {
    let reach = view.blur;
    let sum: i32 = (-reach..=reach)
        .map(|step| surface(page, view, x + step, y + step))
        .sum();
    let jitter = match view.noise {
        0 => 0,
        most => {
            let span = u32::try_from(2 * most + 1).unwrap_or(1);
            i32::try_from(mixed([frame, x, y]) % span).unwrap_or(0) - most
        }
    };
    let value = sum / (2 * reach + 1) + view.light + jitter;
    u8::try_from(value.clamp(0, 255)).unwrap_or(0)
}

pub(crate) fn picture(page: u32, view: View, frame: i32) -> Picture<Grey> {
    let pixels = (0..HEIGHT.cast_signed())
        .flat_map(|y| (0..WIDTH.cast_signed()).map(move |x| (x, y)))
        .map(|(x, y)| pixel(page, view, frame, x, y))
        .collect();
    Picture::new(WIDTH, HEIGHT, pixels).expect("a drawn frame")
}
