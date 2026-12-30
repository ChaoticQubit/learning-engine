//! What holds for any page, on pages put together by chance.

use figures::{Found, LEAST_SIDE};
use gateway_pdf::{Frame, Letter, Mark, MarkKind, Marked};

use crate::frames::book;
use crate::grows::paragraph;
use crate::hand::{PAGE, frame, page, written, written_up};

const ROUNDS: u64 = 300;

/// The same numbers on every run for one seed.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, most: u16) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        f32::from(u16::try_from(self.0 >> 48).unwrap_or(0) % most)
    }

    fn mark(&mut self) -> Mark {
        let kinds = [MarkKind::Picture, MarkKind::Stroke, MarkKind::Fill];
        let (left, top) = (self.below(500), self.below(700));
        let right = (left + self.below(250)).min(PAGE.width);
        let bottom = (top + self.below(150)).min(PAGE.height);
        Mark {
            kind: kinds[self.below(3) as usize],
            frame: frame(left, top, right, bottom),
        }
    }

    fn line(&mut self) -> Vec<Letter> {
        let (left, base) = (self.below(200) + 20.0, self.below(720) + 40.0);
        let number = self.below(9);
        match self.below(6) as u8 {
            0 => written(&format!("Figure {number}. Pumps"), left, base, 9.0),
            1 => written(&format!("Table {number}. Tanks"), left, base, 9.0),
            2 => written_up(
                &format!("Figure {number}. Sinks"),
                left + 100.0,
                base.max(100.0),
                9.0,
            ),
            3 => paragraph(base.min(600.0), 3),
            _ => written("valve", left + self.below(200), base, 8.0),
        }
    }
}

fn pages(seed: u64) -> Vec<Marked> {
    let mut numbers = Numbers(seed);
    (0..3)
        .map(|_| {
            let letters = (0..numbers.below(12) as u8)
                .map(|_| numbers.line())
                .collect();
            let marks = (0..numbers.below(30) as u8)
                .map(|_| numbers.mark())
                .collect();
            page(letters, marks)
        })
        .collect()
}

fn shuffled(pages: &[Marked], seed: u64) -> Vec<Marked> {
    let mut numbers = Numbers(seed);
    let shuffle = |marked: &Marked| {
        let mut marks = marked.marks().to_vec();
        for at in (1..marks.len()).rev() {
            let most = u16::try_from(at + 1).expect("few marks");
            marks.swap(at, numbers.below(most) as usize);
        }
        page(vec![marked.letters().to_vec()], marks)
    };
    pages.iter().map(shuffle).collect()
}

fn overlap(one: Frame, other: Frame) -> f32 {
    let wide = one.right().min(other.right()) - one.left().max(other.left());
    let high = one.bottom().min(other.bottom()) - one.top().max(other.top());
    let size = |frame: Frame| (frame.right() - frame.left()) * (frame.bottom() - frame.top());
    wide.max(0.0) * high.max(0.0) / size(one).min(size(other))
}

fn check(found: &Found, seed: u64) {
    for figure in &found.figures {
        let frame = figure.frame;
        assert!(
            frame.right() <= PAGE.width && frame.bottom() <= PAGE.height,
            "{seed}"
        );
        assert!(frame.right() - frame.left() >= LEAST_SIDE, "{seed}");
        assert!(frame.bottom() - frame.top() >= LEAST_SIDE, "{seed}");
    }
    for (at, one) in found.figures.iter().enumerate() {
        let others = found.figures[at + 1..]
            .iter()
            .filter(|other| other.page == one.page);
        for other in others {
            let shared = overlap(one.frame, other.frame);
            assert!(
                shared <= 0.1,
                "seed {seed}: {one:?} and {other:?} share {shared}"
            );
        }
    }
}

#[test]
fn any_pages_give_the_same_answer_with_frames_on_the_page_and_apart() {
    let mut framed = 0;
    for seed in 0..ROUNDS {
        let pages = pages(seed);
        let found = book(&pages);
        check(&found, seed);
        assert_eq!(book(&pages), found, "seed {seed} again");
        assert_eq!(
            book(&shuffled(&pages, seed + 1)),
            found,
            "seed {seed} shuffled"
        );
        framed += found.figures.len();
    }
    assert!(framed > 200, "only {framed} figures were tried");
}
