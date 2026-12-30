use std::str::FromStr;

/// How many pages the shade of the paper tells apart.
pub(super) const PAGES: u32 = 20;

/// One page lying still in front of the camera, with what was drawn on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shot {
    /// The page of the drawn book, 0 to 19. A page the book lacks is read and
    /// not found.
    pub page: u32,
    /// How long it lies still, in tenths of a second.
    pub tenths: u32,
    /// Line, first word and last word of each pencil line under words.
    pub underlines: Vec<[u32; 3]>,
    /// First and last line of a pencil line in the margin.
    pub margin: Option<[u32; 2]>,
    /// The paper is empty.
    pub blank: bool,
}

/// The first bytes of a drawn film, which begins as an MP4 does.
pub(super) const HEAD: &str = "\0\0\0\u{8}ftyp\ndrawn\n";

/// The bytes of a video file that [`DrawnVideos`](super::DrawnVideos) reads.
pub fn film(shots: &[Shot]) -> Vec<u8> {
    let told_apart = shots.iter().all(|shot| shot.page < PAGES);
    assert!(told_apart, "the paper tells {PAGES} pages apart");
    let lines = shots.iter().map(written);
    format!("{HEAD}{}", lines.collect::<String>()).into_bytes()
}

fn written(shot: &Shot) -> String {
    let under: String = shot
        .underlines
        .iter()
        .map(|[line, from, to]| format!(" u {line} {from} {to}"))
        .collect();
    let margin = shot.margin.map(|[from, to]| format!(" m {from} {to}"));
    let blank = if shot.blank { " b" } else { "" };
    let margin = margin.unwrap_or_default();
    format!("{} {}{under}{margin}{blank}\n", shot.page, shot.tenths)
}

impl FromStr for Shot {
    type Err = ();

    fn from_str(line: &str) -> Result<Self, ()> {
        let mut parts = line.split_whitespace();
        let mut shot = Self {
            page: number(&mut parts)?,
            tenths: number(&mut parts)?,
            ..Self::default()
        };
        while let Some(mark) = parts.next() {
            match mark {
                "u" => shot.underlines.push([
                    number(&mut parts)?,
                    number(&mut parts)?,
                    number(&mut parts)?,
                ]),
                "m" => shot.margin = Some([number(&mut parts)?, number(&mut parts)?]),
                "b" => shot.blank = true,
                _ => return Err(()),
            }
        }
        (shot.page < PAGES).then_some(shot).ok_or(())
    }
}

fn number<'a>(parts: &mut impl Iterator<Item = &'a str>) -> Result<u32, ()> {
    parts.next().and_then(|part| part.parse().ok()).ok_or(())
}
