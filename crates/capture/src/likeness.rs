use crate::Thresholds;
use crate::print::Print;

/// How far one picture lies from another, right and down.
pub(crate) type Shift = (isize, isize);

/// What two prints of one size have in common.
pub(crate) struct Likeness {
    /// The share of the tiles that hold something and match.
    pub(crate) share: f32,
    /// How many of the tiles that hold something do not match.
    differing: u16,
    /// The middle shift of the tiles that match.
    pub(crate) shift: Shift,
}

impl Likeness {
    /// The share alone does not tell pages apart: a table around the book
    /// matches whatever page lies on it. So few tiles may differ as well.
    pub(crate) fn one_page(&self, limits: &Thresholds) -> bool {
        self.share >= limits.same_page_share && self.differing <= limits.most_differing_tiles
    }
}

#[derive(Clone, Copy)]
struct Tile {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

struct Pair<'a> {
    first: &'a Print,
    then: &'a Print,
    around: Shift,
    limits: &'a Thresholds,
}

enum Verdict {
    Empty,
    Differs,
    Matches(Shift),
}

/// Each tile of `first` is looked for in `then`, near `around`.
pub(crate) fn likeness(
    first: &Print,
    then: &Print,
    around: Shift,
    limits: &Thresholds,
) -> Likeness {
    let pair = Pair {
        first,
        then,
        around,
        limits,
    };
    let mut counted = 0_u16;
    let mut shifts = Vec::new();
    for tile in tiles(first, limits) {
        match pair.judge(tile) {
            Verdict::Empty => {}
            Verdict::Differs => counted += 1,
            Verdict::Matches(shift) => {
                counted += 1;
                shifts.push(shift);
            }
        }
    }
    let share = match counted {
        0 => 1.0,
        _ => shifts.len() as f32 / f32::from(counted),
    };
    Likeness {
        share,
        differing: counted - u16::try_from(shifts.len()).unwrap_or(counted),
        shift: middle(&shifts).unwrap_or(around),
    }
}

fn tiles(print: &Print, limits: &Thresholds) -> impl Iterator<Item = Tile> {
    let (columns, rows) = limits.tiles;
    let margin = limits.reach;
    let width = print.width.saturating_sub(2 * margin) / columns.max(1);
    let height = print.height.saturating_sub(2 * margin) / rows.max(1);
    let count = if width * height == 0 {
        0
    } else {
        columns * rows
    };
    (0..count).map(move |index| Tile {
        x: margin + index % columns * width,
        y: margin + index / columns * height,
        width,
        height,
    })
}

impl Pair<'_> {
    fn judge(&self, tile: Tile) -> Verdict {
        let area = (tile.width * tile.height) as f32;
        let least = self.limits.tile_detail * self.limits.tile_detail * area;
        let own = energy(self.first, tile, (0, 0)).unwrap_or(0.0);
        if own < least {
            let other = energy(self.then, tile, self.around).unwrap_or(0.0);
            return if other < least {
                Verdict::Empty
            } else {
                Verdict::Differs
            };
        }
        match self.best(tile, own) {
            Some((correlation, shift)) if correlation >= self.limits.tile_match => {
                Verdict::Matches(shift)
            }
            _ if lines(self.then, tile, self.around).is_none() => Verdict::Empty,
            _ => Verdict::Differs,
        }
    }

    fn best(&self, tile: Tile, own: f32) -> Option<(f32, Shift)> {
        let reach = self.limits.reach.cast_signed();
        let (right, down) = self.around;
        (down - reach..=down + reach)
            .flat_map(|y| (right - reach..=right + reach).map(move |x| (x, y)))
            .filter_map(|shift| {
                let other = energy(self.then, tile, shift).filter(|&other| other > 0.0)?;
                let product = self.product(tile, shift);
                Some((product / (own * other).sqrt(), shift))
            })
            .max_by(|one, two| {
                let nearer = self.away(two.1).cmp(&self.away(one.1));
                one.0.total_cmp(&two.0).then(nearer)
            })
    }

    fn away(&self, shift: Shift) -> usize {
        shift.0.abs_diff(self.around.0) + shift.1.abs_diff(self.around.1)
    }

    /// The sum of the products of the pixels that lie on each other.
    fn product(&self, tile: Tile, shift: Shift) -> f32 {
        lines(self.first, tile, (0, 0))
            .into_iter()
            .flatten()
            .zip(lines(self.then, tile, shift).into_iter().flatten())
            .map(|(one, two)| one.iter().zip(two).map(|(a, b)| a * b).sum::<f32>())
            .sum()
    }
}

/// The lines of a tile moved by `shift`, unless it then leaves the print.
fn lines(print: &Print, tile: Tile, shift: Shift) -> Option<impl Iterator<Item = &[f32]>> {
    let x = tile.x.checked_add_signed(shift.0)?;
    let y = tile.y.checked_add_signed(shift.1)?;
    if x + tile.width > print.width || y + tile.height > print.height {
        return None;
    }
    let wide = print.width;
    Some((y..y + tile.height).map(move |row| {
        let start = row * wide + x;
        &print.values[start..start + tile.width]
    }))
}

fn energy(print: &Print, tile: Tile, shift: Shift) -> Option<f32> {
    let sum = lines(print, tile, shift)?
        .map(|line| line.iter().map(|value| value * value).sum::<f32>())
        .sum();
    Some(sum)
}

fn middle(shifts: &[Shift]) -> Option<Shift> {
    let of = |part: fn(&Shift) -> isize| {
        let mut all: Vec<isize> = shifts.iter().map(part).collect();
        all.sort_unstable();
        all.get(all.len() / 2).copied()
    };
    Some((of(|shift| shift.0)?, of(|shift| shift.1)?))
}
