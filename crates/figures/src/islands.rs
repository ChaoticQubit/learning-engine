use crate::area::Area;

/// The finest grid, in cells along the longer side of the page.
const CELLS: f32 = 400.0;
const LEAST_CELL: f32 = 4.0;

/// A grid over the page, on which areas are painted.
struct Grid {
    side: f32,
    across: usize,
    down: usize,
}

impl Grid {
    fn new((width, height): (f32, f32)) -> Self {
        let side = (width.max(height) / CELLS).max(LEAST_CELL);
        Self {
            side,
            across: (width / side).ceil() as usize + 1,
            down: (height / side).ceil() as usize + 1,
        }
    }

    fn cell(&self, at: f32, most: usize) -> usize {
        ((at / self.side).floor().max(0.0) as usize).min(most - 1)
    }

    fn first(&self, area: &Area) -> usize {
        self.cell(area.top, self.down) * self.across + self.cell(area.left, self.across)
    }

    /// Which cells some area covers.
    fn filled<'a>(&self, areas: impl Iterator<Item = &'a Area>) -> Vec<bool> {
        let row = self.across + 1;
        let mut change = vec![0_i32; row * (self.down + 1)];
        for area in areas {
            let left = self.cell(area.left, self.across);
            let right = self.cell(area.right, self.across) + 1;
            let top = self.cell(area.top, self.down);
            let bottom = self.cell(area.bottom, self.down) + 1;
            change[top * row + left] += 1;
            change[top * row + right] -= 1;
            change[bottom * row + left] -= 1;
            change[bottom * row + right] += 1;
        }
        let mut filled = vec![false; self.across * self.down];
        let mut above = vec![0_i32; row];
        for (at, cells) in filled.chunks_mut(self.across).enumerate() {
            let mut sum = 0;
            for (column, cell) in cells.iter_mut().enumerate() {
                above[column] += change[at * row + column];
                sum += above[column];
                *cell = sum > 0;
            }
        }
        filled
    }

    /// The cells around one, itself among them.
    fn around(&self, at: usize) -> impl Iterator<Item = usize> {
        let (row, column) = (at / self.across, at % self.across);
        let rows = row.saturating_sub(1)..=(row + 1).min(self.down - 1);
        let columns = column.saturating_sub(1)..=(column + 1).min(self.across - 1);
        let across = self.across;
        rows.flat_map(move |row| columns.clone().map(move |column| row * across + column))
    }

    /// Gives `number` to all filled cells that touch the one at `seed`.
    fn spread(&self, seed: usize, number: usize, filled: &[bool], name: &mut [usize]) {
        let mut open = vec![seed];
        name[seed] = number;
        while let Some(at) = open.pop() {
            open.extend(
                self.around(at)
                    .filter(|&next| filled[next] && replace_unnamed(&mut name[next], number)),
            );
        }
    }

    /// A number for each cell, the same for cells that touch.
    fn regions(&self, filled: &[bool]) -> (Vec<usize>, usize) {
        let mut name = vec![usize::MAX; filled.len()];
        let mut count = 0;
        for seed in 0..filled.len() {
            if filled[seed] && name[seed] == usize::MAX {
                self.spread(seed, count, filled, &mut name);
                count += 1;
            }
        }
        (name, count)
    }
}

fn replace_unnamed(name: &mut usize, number: usize) -> bool {
    let unnamed = *name == usize::MAX;
    if unnamed {
        *name = number;
    }
    unnamed
}

/// Marks that touch or nearly touch, as one area each. Works on a grid, so the
/// time does not grow with the square of the marks.
pub fn islands(marks: &[Area], page: (f32, f32)) -> Vec<Area> {
    let grid = Grid::new(page);
    let (name, count) = grid.regions(&grid.filled(marks.iter()));
    let mut found: Vec<Option<Area>> = vec![None; count];
    for &mark in marks {
        let at = name[grid.first(&mark)];
        found[at] = Some(found[at].map_or(mark, |all| all.union(mark)));
    }
    let mut found: Vec<Area> = found.into_iter().flatten().collect();
    found.sort_by(|a, b| a.top.total_cmp(&b.top).then(a.left.total_cmp(&b.left)));
    found
}
