/// How a line is followed once it is found. Lengths are in pixels.
pub(crate) struct Follow {
    pub(crate) from: f32,
    pub(crate) far: f32,
    /// Rows that the line may move from one column to the next.
    pub(crate) wander: f32,
    pub(crate) seen: f32,
    /// The longest break that it goes on after.
    pub(crate) gap: f32,
}

impl Follow {
    /// How far along a line still shows, when it starts in row `v`. `thin` is
    /// how much of a thin line shows at a place along and across.
    pub(crate) fn reach(&self, mut v: f32, thin: impl Fn(f32, f32) -> f32) -> f32 {
        let (mut u, mut last) = (self.from, 0.0);
        while u < self.far {
            let best = [-self.wander, 0.0, self.wander]
                .map(|d| (thin(u, v + d), v + d))
                .into_iter()
                .max_by(|a, b| a.0.total_cmp(&b.0));
            match best {
                Some((strength, row)) if strength > self.seen => (v, last) = (row, u),
                _ if u - last > self.gap => break,
                _ => {}
            }
            u += 1.0;
        }
        last
    }
}
