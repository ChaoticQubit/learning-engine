use std::cell::Cell;

/// How many comparisons the finder may make for one page.
pub const MOST_WORK: u64 = 2_000_000;

/// What is left of the work for one page. A page that needs more has no
/// figures, so no page takes long, whatever stands on it.
#[derive(Debug)]
pub struct Work {
    left: Cell<u64>,
    ran_out: Cell<bool>,
}

impl Work {
    pub fn new() -> Self {
        Self {
            left: Cell::new(MOST_WORK),
            ran_out: Cell::new(false),
        }
    }

    /// `false` once the work of the page is used up, and from then on.
    pub fn spend(&self, amount: usize) -> bool {
        let left = self.left.get().checked_sub(amount as u64);
        self.left.set(left.unwrap_or(0));
        self.ran_out.set(self.ran_out.get() || left.is_none());
        !self.ran_out.get()
    }

    pub fn ran_out(&self) -> bool {
        self.ran_out.get()
    }

    pub fn used(&self) -> u64 {
        MOST_WORK - self.left.get()
    }
}

impl Default for Work {
    fn default() -> Self {
        Self::new()
    }
}
