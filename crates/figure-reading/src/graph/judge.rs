use super::words::{asked, option};
use super::{Graph, GraphKind, GraphProof, GraphQuestion, Measured, Panel};
use crate::question::{Language, offered};

/// The most places a panel may have to be asked about, which bounds the work.
const MOST_PLACES: usize = 60;

/// What the agreed values say about one option of a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    Right,
    Wrong,
    Unsure,
}

/// What is asked of which panel: the series by their places in it.
#[derive(Clone, Copy)]
pub(super) struct Claim<'a> {
    pub panel: &'a Panel,
    pub kind: GraphKind,
    pub series: &'a [usize],
}

/// Whether the series of a panel may be compared with each other at all.
pub(super) fn comparable(panel: &Panel) -> bool {
    !panel.gathered() && panel.places().len() <= MOST_PLACES
}

impl Claim<'_> {
    pub(super) fn value(&self, series: usize, place: usize) -> Option<Measured> {
        let series = *self.series.get(series)?;
        self.panel.series()[series].values[place]
    }

    /// An option is one place, or for [`GraphKind::Against`] the two ends of a step.
    pub(super) fn verdict(&self, option: &[usize]) -> Verdict {
        let verdict = match (self.kind, option) {
            (GraphKind::Against, &[from, to]) if self.panel.steps().contains(&(from, to)) => {
                self.joined(option)
            }
            (GraphKind::Both, _) => self.joined(option),
            (GraphKind::Furthest, &[at]) => self.furthest(at),
            (GraphKind::Turned, &[at]) => self.turned(at),
            _ => None,
        };
        verdict.unwrap_or(Verdict::Unsure)
    }

    fn joined(&self, option: &[usize]) -> Option<Verdict> {
        let halves = self.halves(option)?;
        let right = halves == [Some(true); 2];
        Some(Verdict::of(right, halves.contains(&Some(false))))
    }

    /// The two things that a claim of two halves says of an option, each true,
    /// false or too close to tell. None for a claim of one piece.
    fn halves(&self, option: &[usize]) -> Option<[Option<bool>; 2]> {
        let told = |(more, less): (Measured, Measured)| {
            let (yes, no) = (self.panel.over(more, less), self.panel.over(less, more));
            (yes || no).then_some(yes)
        };
        let pairs = match (self.kind, option) {
            (GraphKind::Against, &[from, to]) => {
                let (fell, was_falling) = (self.value(0, from)?, self.value(0, to)?);
                let (was_rising, rose) = (self.value(1, from)?, self.value(1, to)?);
                [(fell, was_falling), (rose, was_rising)]
            }
            (GraphKind::Both, &[at]) => {
                let [middle, low, high] = [0, 1, 2].map(|series| self.value(series, at));
                [(middle?, low?), (high?, middle?)]
            }
            _ => return None,
        };
        Some(pairs.map(told))
    }

    /// The half of an option that is clearly false while the other one clearly
    /// holds.
    fn lone(&self, option: &[usize]) -> Option<usize> {
        match self.halves(option)? {
            [Some(false), Some(true)] => Some(0),
            [Some(true), Some(false)] => Some(1),
            _ => None,
        }
    }

    /// The wrong options that a question of two halves cannot do without, by
    /// their places in `wrong`: for [`GraphKind::Both`] one that each half alone
    /// rules out, for [`GraphKind::Against`] one that either does. None when an
    /// option that is needed is not there.
    pub(super) fn needed(&self, wrong: &[Vec<usize>]) -> Option<Vec<usize>> {
        let lone: Vec<Option<usize>> = wrong.iter().map(|one| self.lone(one)).collect();
        match self.kind {
            GraphKind::Both => [0, 1]
                .into_iter()
                .map(|half| lone.iter().position(|&one| one == Some(half)))
                .collect(),
            GraphKind::Against => Some(vec![lone.iter().position(Option::is_some)?]),
            GraphKind::Furthest | GraphKind::Turned => Some(Vec::new()),
        }
    }

    fn pair(&self, at: usize) -> Option<[Measured; 2]> {
        Some([self.value(0, at)?, self.value(1, at)?])
    }

    fn furthest(&self, at: usize) -> Option<Verdict> {
        let here = self.pair(at)?;
        let places = 0..self.panel.places().len();
        let others: Vec<[Measured; 2]> = places
            .filter(|&other| other != at)
            .filter_map(|other| self.pair(other))
            .collect();
        let right = others.iter().all(|&other| self.panel.wider(here, other));
        let wrong = others.iter().any(|&other| self.panel.wider(other, here));
        Some(Verdict::of(right, wrong))
    }

    /// The first series is the usual upper one. It has to be clearly upper in
    /// two thirds of the places, and clearly lower in this one alone.
    fn turned(&self, at: usize) -> Option<Verdict> {
        let [top, bottom] = self.pair(at)?;
        if self.panel.over(top, bottom) {
            return Some(Verdict::Wrong);
        }
        let pairs: Vec<[Measured; 2]> = (0..self.panel.places().len())
            .filter_map(|place| self.pair(place))
            .collect();
        let usual = pairs.iter().filter(|[a, b]| self.panel.over(*a, *b));
        let usual = usual.count();
        let turned = pairs.iter().filter(|[a, b]| self.panel.over(*b, *a));
        let nearly = usual >= 3 && 3 * usual >= 2 * pairs.len();
        let right = self.panel.over(bottom, top) && turned.count() == 1 && nearly;
        Some(Verdict::of(right, false))
    }
}

impl Verdict {
    fn of(right: bool, wrong: bool) -> Self {
        match (right, wrong) {
            (true, false) => Self::Right,
            (false, true) => Self::Wrong,
            _ => Self::Unsure,
        }
    }
}

pub(super) const fn arity(kind: GraphKind) -> usize {
    match kind {
        GraphKind::Against | GraphKind::Furthest | GraphKind::Turned => 2,
        GraphKind::Both => 3,
    }
}

/// The title under which a question names its panel.
pub(super) fn named<'a>(graph: &Graph, panel: &'a Panel) -> &'a str {
    if graph.panels().len() > 1 {
        panel.title()
    } else {
        ""
    }
}

impl Graph {
    /// Whether a question, maybe stored long ago, still follows from this
    /// graph: its names are found in one panel, its right option alone is true
    /// by the agreed values, every other one is clearly false, and it is worded
    /// as the program words it, with the panel only among several.
    pub fn check(&self, question: &GraphQuestion) -> bool {
        let mut panels = self.panels().iter().filter(|panel| comparable(panel));
        panels.any(|panel| follows(question, self, panel))
    }

    /// Panics when [`Graph::check`] says no.
    pub fn must_follow(&self, question: &GraphQuestion) {
        assert!(
            self.check(question),
            "a question does not follow from the graph: {question:?}"
        );
    }
}

fn follows(question: &GraphQuestion, graph: &Graph, panel: &Panel) -> bool {
    let GraphProof { series, places, .. } = &question.proof;
    let by_name = |name: &String| panel.series().iter().position(|one| &one.name == name);
    let found: Option<Vec<usize>> = series.iter().map(by_name).collect();
    let Some(found) = found.filter(|found| sound(question, found)) else {
        return false;
    };
    let claim = Claim {
        panel,
        kind: question.kind,
        series: &found,
    };
    let names: Vec<&str> = series.iter().map(String::as_str).collect();
    let title = named(graph, panel);
    Language::ALL.iter().any(|&language| {
        question.wording == asked(language, question.kind, &names, title)
            && answered(question, &claim, places, language)
    })
}

/// Options that may be offered, about as many different series as the kind of
/// question takes.
fn sound(question: &GraphQuestion, series: &[usize]) -> bool {
    let mut apart = series.to_vec();
    apart.sort_unstable();
    apart.dedup();
    offered(&question.options, question.right)
        && series.len() == arity(question.kind)
        && apart.len() == series.len()
}

fn answered(
    question: &GraphQuestion,
    claim: &Claim,
    places: &[Vec<String>],
    language: Language,
) -> bool {
    let at = |place: &String| claim.panel.places().iter().position(|one| one == place);
    let found: Option<Vec<Vec<usize>>> = places
        .iter()
        .map(|places| places.iter().map(at).collect())
        .collect();
    let Some(mut found) = found.filter(|found| found.len() == question.options.len()) else {
        return false;
    };
    let options = question.options.iter().zip(places).zip(&found).enumerate();
    let decided = options
        .into_iter()
        .all(|(number, ((text, places), found))| {
            let words: Vec<&str> = places.iter().map(String::as_str).collect();
            let wanted = if number == question.right {
                Verdict::Right
            } else {
                Verdict::Wrong
            };
            text == &option(language, &words) && claim.verdict(found) == wanted
        });
    decided && {
        found.remove(question.right);
        claim.needed(&found).is_some()
    }
}
