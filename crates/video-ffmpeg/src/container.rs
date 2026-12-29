/// The two containers a phone writes, told apart by the first bytes of a file.
/// ffmpeg is told which one it is, so that it never guesses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Container {
    Mov,
    Matroska,
}

pub(crate) const HEAD: u64 = 12;

impl Container {
    pub(crate) fn of(head: &[u8]) -> Option<Self> {
        match head {
            [0x1a, 0x45, 0xdf, 0xa3, ..] => Some(Self::Matroska),
            [_, _, _, _, kind @ ..] => {
                let boxes = [b"ftyp", b"moov", b"mdat", b"wide", b"free", b"skip"];
                boxes
                    .iter()
                    .any(|name| kind.starts_with(*name))
                    .then_some(Self::Mov)
            }
            _ => None,
        }
    }

    pub(crate) const fn demuxer(self) -> &'static str {
        match self {
            Self::Mov => "mov",
            Self::Matroska => "matroska",
        }
    }
}
