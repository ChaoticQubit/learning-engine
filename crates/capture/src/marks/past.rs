use super::baseline::TextLine;
use super::follow::Follow;
use super::ink::Ink;
use super::numbers::{past as number, track as tracking};
use super::track::Track;

/// How far a stroke under a line runs on before its start and after its end,
/// in letter heights.
pub(crate) fn past_ends(ink: &Ink, line: &TextLine, stroke: &Track) -> [f32; 2] {
    let letter = line.letter;
    let inside = (letter as usize).min(stroke.depth.len() - 1);
    let start = (-number::OUT * letter, stroke.depth[inside]);
    let out = line.length + number::OUT * letter;
    let end = (out, stroke.depth[stroke.depth.len() - 1 - inside]);
    let before = follow(ink, line, start, -1.0);
    [before, follow(ink, line, end, 1.0)]
}

fn follow(ink: &Ink, line: &TextLine, (start, depth): (f32, f32), way: f32) -> f32 {
    let letter = line.letter;
    let side = (tracking::SIDE * letter).max(tracking::NARROWEST_SIDE);
    let rule = Follow {
        from: 0.0,
        far: number::FAR * letter,
        wander: number::WANDER,
        seen: number::SEEN,
        gap: number::BREAK * letter,
    };
    let reached = rule.reach(depth, |u, v| {
        let x = start + way * u;
        let darkness = |v: f32| {
            let on = x.clamp(0.0, line.length);
            let [px, py] = line.point(on, v);
            let beyond = x - on;
            ink.at(px + beyond * line.along[0], py + beyond * line.along[1])
        };
        darkness(v) - darkness(v - side).max(darkness(v + side))
    });
    reached / letter
}
