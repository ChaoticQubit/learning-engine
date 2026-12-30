use gateway_pdf::{Mark, MarkKind};

use crate::area::Area;
use crate::lines::Line;
use crate::rows::Rows;
use crate::work::Work;

const MOST_RULES: usize = 2_000;
const LOOKED_BACK: usize = 40;

/// Tables that have only lines across: lines that start and end at the same
/// places, with no caption between them.
pub fn tables(rules: &[Area], captions: &[Area], lines: &[Line], work: &Work) -> Vec<Area> {
    let text = Rows::new(lines.iter().map(|line| line.area));
    let mut order = rules.to_vec();
    order.sort_by(|a, b| a.top.total_cmp(&b.top).then(a.left.total_cmp(&b.left)));
    let mut chains: Vec<(Area, Area, usize)> = Vec::new();
    for rule in order.into_iter().take(MOST_RULES) {
        let mut home = None;
        for chain in chains.iter_mut().rev().take(LOOKED_BACK) {
            if goes_on(&chain.1, &rule, captions, &text, work) {
                home = Some(chain);
                break;
            }
        }
        match home {
            Some(chain) => *chain = (chain.0.union(rule), rule, chain.2 + 1),
            None => chains.push((rule, rule, 1)),
        }
    }
    let long = chains.into_iter().filter(|chain| chain.2 >= 2);
    long.map(|chain| chain.0).collect()
}

fn goes_on(last: &Area, rule: &Area, captions: &[Area], text: &Rows, work: &Work) -> bool {
    if (last.left - rule.left).abs() >= 4.0 || (last.right - rule.right).abs() >= 4.0 {
        return false;
    }
    let between = Area::new(rule.left, last.top, rule.right, rule.bottom);
    let parted = captions.iter().any(|caption| {
        let middle = caption.middle().1;
        middle > between.top && middle < between.bottom && caption.shared(&between) > 0.0
    });
    if parted {
        return false;
    }
    let near = rule.top - last.bottom < 6.0;
    let lines = text.within(between.top, between.bottom, work);
    near || lines.iter().any(|(line, _)| between.holds(line.middle()))
}

/// The marks without the lines that underline a few words or more.
pub fn without_underlines(mut marks: Vec<Mark>, lines: &[Line], work: &Work) -> Vec<Mark> {
    let worded = lines.iter().filter(|line| line.words >= 4);
    let text = Rows::new(worded.map(|line| line.area));
    marks.retain(|mark| {
        let area = Area::of(&mark.frame);
        let thin = mark.kind != MarkKind::Picture && area.height() < 2.0;
        !thin || !underlines(&area, &text, work)
    });
    marks
}

fn underlines(mark: &Area, text: &Rows, work: &Work) -> bool {
    let lines = text.within(mark.top - 3.0, mark.top, work);
    lines.iter().any(|(line, _)| {
        mark.left >= line.left - 3.0
            && mark.right <= line.right + 3.0
            && mark.top >= line.middle().1
            && mark.bottom <= line.bottom + 3.0
    })
}
