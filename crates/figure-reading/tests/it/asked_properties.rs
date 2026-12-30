use figure_reading::{Drawing, DrawingReading, Language, LineKind, LineQuestion, Way};

use crate::{Line, asked::listed, properties::Numbers};

const ROUNDS: u64 = 3000;
const NAMES: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];

/// Mostly arrows, few plain lines, few boxes and few names that stand twice.
fn made(numbers: &mut Numbers) -> (Vec<(&'static str, &'static str)>, Vec<Line<'static>>) {
    let mut parts: Vec<_> = NAMES.iter().map(|&name| (name, "")).collect();
    for _ in 0..numbers.below(3) {
        let at = numbers.below(NAMES.len());
        parts[at].1 = numbers.pick(&NAMES);
    }
    for _ in 0..numbers.below(3) {
        parts.push((numbers.pick(&NAMES), ""));
    }
    let bare = numbers.below(5) == 0;
    let mut plain = 0;
    let lines = (0..5 + numbers.below(8))
        .map(|_| {
            let heads = match numbers.below(8) {
                _ if bare => "none",
                0 if plain < 3 => "none",
                1 => "both",
                _ => "to",
            };
            plain += usize::from(heads == "none");
            (numbers.pick(&NAMES), numbers.pick(&NAMES), heads)
        })
        .collect();
    (parts, lines)
}

fn drawn(parts: &[(&str, &str)], lines: &[Line]) -> Option<Drawing> {
    read_as(parts, [lines, lines])
}

fn read_as(parts: &[(&str, &str)], lines: [&[Line]; 2]) -> Option<Drawing> {
    let [first, second] = lines.map(|own| DrawingReading::read(&listed(parts, own)).ok());
    Drawing::agreed(first?, second?).ok()
}

/// The same lines, but for up to three that only one reading sees, or sees
/// with other heads.
fn doubted(numbers: &mut Numbers, lines: &[Line<'static>]) -> Vec<Line<'static>> {
    let mut lines = lines.to_vec();
    for _ in 0..1 + numbers.below(3) {
        let at = numbers.below(lines.len());
        let (from, to, heads) = lines[at];
        match numbers.below(3) {
            0 => lines[at] = (to, from, heads),
            1 => drop(lines.remove(at)),
            _ => lines.push((numbers.pick(&NAMES), numbers.pick(&NAMES), "to")),
        }
    }
    lines
}

/// One way the drawing could be meant: which lines lead where, and through
/// which of the parts a way leads at all.
struct World {
    edges: Vec<(usize, usize)>,
    closed: Vec<usize>,
}

impl World {
    fn reaches(&self, at: usize, to: usize, gone: &mut Vec<usize>) -> bool {
        if at == to {
            return true;
        }
        if self.closed.contains(&at) {
            return false;
        }
        gone.push(at);
        let found = self.edges.iter().any(|&(from, next)| {
            from == at && !gone.contains(&next) && self.reaches(next, to, gone)
        });
        gone.pop();
        found
    }

    fn way(&self, from: usize, to: usize, cut: Option<usize>) -> bool {
        let mut world = Self {
            edges: self.edges.clone(),
            closed: self.closed.clone(),
        };
        world
            .edges
            .retain(|&(a, b)| Some(a) != cut && Some(b) != cut);
        world.reaches(from, to, &mut Vec::new())
    }
}

/// Every choice for what the drawing leaves open, with any of the possible
/// lines there, leading either way or both.
fn worlds(drawing: &Drawing) -> Vec<World> {
    let lines = drawing.lines();
    let arrows = drawing.arrows();
    let mut worlds = vec![World {
        edges: Vec::new(),
        closed: Vec::new(),
    }];
    for line in lines {
        let (there, back) = ((line.from, line.to), (line.to, line.from));
        let choices = match line.way {
            Way::One => vec![vec![there]],
            Way::Unmarked if arrows => vec![vec![there], vec![back], vec![there, back]],
            Way::Unmarked | Way::Both => vec![vec![there, back]],
        };
        worlds = split(worlds, &choices, |world, edges| world.edges.extend(edges));
    }
    for held in drawing.inside() {
        let (inner, outer) = (held.inner, held.outer);
        let choices = [vec![], vec![(inner, outer), (outer, inner)]];
        worlds = split(worlds, &choices, |world, edges| world.edges.extend(edges));
    }
    for line in drawing.possible() {
        let [from, to] = line.ends.map(|end| end.number(drawing.parts().len()));
        let (there, back) = ((from, to), (to, from));
        let choices = [vec![], vec![there], vec![back], vec![there, back]];
        worlds = split(worlds, &choices, |world, edges| world.edges.extend(edges));
    }
    for (at, part) in drawing.parts().iter().enumerate() {
        if part.twice {
            let choices = [vec![], vec![at]];
            worlds = split(worlds, &choices, |world, closed| {
                world.closed.extend(closed)
            });
        }
    }
    worlds
}

fn split<T: Clone>(
    worlds: Vec<World>,
    choices: &[Vec<T>],
    take: impl Fn(&mut World, Vec<T>),
) -> Vec<World> {
    let mut made = Vec::new();
    for world in &worlds {
        for choice in choices {
            let mut next = World {
                edges: world.edges.clone(),
                closed: world.closed.clone(),
            };
            take(&mut next, choice.clone());
            made.push(next);
        }
    }
    made
}

fn answers(world: &World, question: &LineQuestion, places: [usize; 2], option: usize) -> bool {
    let [from, other] = places;
    let lost = |cut, part| world.way(from, part, None) && !world.way(from, part, Some(cut));
    match question.kind {
        LineKind::Fails => lost(other, option),
        LineKind::Still => world.way(from, option, Some(other)),
        LineKind::Way => lost(option, other),
    }
}

pub(crate) fn holds_in_every_world(drawing: &Drawing, question: &LineQuestion) {
    let place = |name: &str| {
        let found = drawing.parts().iter().position(|part| part.name == name);
        found.unwrap_or(usize::MAX)
    };
    let places = [place(&question.proof.from), place(&question.proof.other)];
    for world in worlds(drawing) {
        for (at, option) in question.options.iter().enumerate() {
            let said = answers(&world, question, places, place(option));
            assert_eq!(said, at == question.right, "{option} of {question:?}");
        }
    }
}

fn names_no_part_that_stands_twice(drawing: &Drawing, question: &LineQuestion) {
    let proof = [&question.proof.from, &question.proof.other];
    let twice = drawing.parts().iter().filter(|part| part.twice);
    for part in twice {
        let mut named = question.options.iter().chain(proof);
        assert!(named.all(|name| *name != part.name), "{question:?}");
    }
}

#[test]
fn has_exactly_one_right_option_however_the_drawing_is_meant() {
    let mut numbers = Numbers(11);
    let mut kinds = [0_usize; 3];
    for _ in 0..ROUNDS {
        let (parts, lines) = made(&mut numbers);
        let Some(drawing) = drawn(&parts, &lines) else {
            continue;
        };
        let questions = drawing.questions(Language::English, numbers.0);
        assert!(questions.len() <= 3);
        for question in &questions {
            kinds[question.kind as usize] += 1;
            names_no_part_that_stands_twice(&drawing, question);
            assert!(drawing.check(question));
            holds_in_every_world(&drawing, question);
        }
    }
    assert!(kinds.iter().all(|&count| count > 100), "{kinds:?}");
}

#[test]
fn no_possible_line_changes_a_right_answer_or_makes_a_second_one() {
    let mut numbers = Numbers(41);
    let mut unsure = [0_usize; 3];
    for _ in 0..ROUNDS {
        let (parts, lines) = made(&mut numbers);
        let other = doubted(&mut numbers, &lines);
        let Some(drawing) = read_as(&parts, [&lines, &other]) else {
            continue;
        };
        for question in drawing.questions(Language::English, numbers.0) {
            unsure[question.kind as usize] += usize::from(!drawing.possible().is_empty());
            names_no_part_that_stands_twice(&drawing, &question);
            holds_in_every_world(&drawing, &question);
        }
    }
    assert!(unsure.iter().all(|&count| count > 20), "{unsure:?}");
}

#[test]
fn asks_the_same_however_the_parts_and_lines_are_ordered() {
    let mut numbers = Numbers(23);
    for _ in 0..ROUNDS {
        let (mut parts, mut lines) = made(&mut numbers);
        let first = drawn(&parts, &lines).map(|one| one.questions(Language::English, 5));
        parts.reverse();
        let turn = numbers.below(lines.len());
        lines.rotate_left(turn);
        let second = drawn(&parts, &lines).map(|one| one.questions(Language::English, 5));
        assert_eq!(first, second);
    }
}
