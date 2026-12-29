/// The most cards the program gives for one round.
pub const MOST_IN_A_ROUND: u32 = 200;

/// The number a button to practise may show: `total` as the program counted
/// it, and no more than one round gives.
pub fn promised(total: u32) -> u32 {
    total.min(MOST_IN_A_ROUND)
}
