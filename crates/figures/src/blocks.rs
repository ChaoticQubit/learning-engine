use crate::area::Area;
use crate::lines::Line;

/// Lines under each other with the same size and the usual distance. `lines`
/// are places in the list the blocks were made from.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub lines: Vec<usize>,
    pub area: Area,
    pub size: f32,
}

const LOOKED_BACK: usize = 60;

/// Lines that are not written from left to right are in no block.
pub fn blocks(lines: &[Line]) -> Vec<Block> {
    let mut order: Vec<usize> = (0..lines.len())
        .filter(|&at| lines[at].along.0 > 0.95)
        .collect();
    order.sort_by(|&a, &b| lines[a].area.top.total_cmp(&lines[b].area.top));
    let mut blocks: Vec<Block> = Vec::new();
    for at in order {
        let line = &lines[at];
        let mut before = blocks.iter_mut().rev().take(LOOKED_BACK);
        match before.find(|block| goes_on(block, lines, line)) {
            Some(block) => {
                block.lines.push(at);
                block.area = block.area.union(line.area);
            }
            None => blocks.push(Block {
                lines: vec![at],
                area: line.area,
                size: line.size,
            }),
        }
    }
    blocks
}

fn goes_on(block: &Block, lines: &[Line], line: &Line) -> bool {
    let Some(last) = block.lines.last().map(|&at| &lines[at]) else {
        return false;
    };
    let pitch = line.origin.1 - last.origin.1;
    let size = last.size.max(line.size);
    let narrower = line.area.width().min(block.area.width());
    pitch > 0.5 * size
        && pitch < 1.65 * size
        && (line.size - last.size).abs() < 0.12 * size
        && line.area.shared(&block.area) > 0.6 * narrower
}
