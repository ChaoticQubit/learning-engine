use uuid::Uuid;

pub const A: &str = "00000000-0000-0000-0000-00000000000a";
pub const B: &str = "00000000-0000-0000-0000-00000000000b";
pub const C: &str = "00000000-0000-0000-0000-00000000000c";
pub const D: &str = "00000000-0000-0000-0000-00000000000d";

/// The id that `text` spells. Panics on any other text, so it is for tests.
pub fn uuid(text: &str) -> Uuid {
    Uuid::parse_str(text).expect("a valid uuid")
}
