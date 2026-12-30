use crate::reading::column::Position;

/// Where a book was left: the page that was read, and the place at the top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    pub at: u32,
    pub spot: Position,
}

impl Kept {
    pub fn written(self) -> String {
        format!("{}:{}:{}", self.at, self.spot.page, self.spot.down)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split(':');
        let at = parts.next()?.parse().ok()?;
        let page = parts.next()?.parse().ok()?;
        let down: f64 = parts.next()?.parse().ok()?;
        let whole = parts.next().is_none() && (0.0..=1.0).contains(&down);
        let spot = Position { page, down };
        whole.then_some(Self { at, spot })
    }
}

/// Where to open a book of `count` pages whose address names the page `asked`.
/// One that names none goes on where the reader stopped.
pub fn opening(asked: Option<u32>, kept: Option<Kept>, count: u32) -> Position {
    let last = count.saturating_sub(1);
    let kept = kept.filter(|kept| asked.is_none_or(|asked| asked == kept.at));
    match kept.filter(|kept| kept.spot.page <= last) {
        Some(kept) => kept.spot,
        None => Position {
            page: asked.unwrap_or(0).min(last),
            down: 0.0,
        },
    }
}
