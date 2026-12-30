//! One figure at one width, as a caller would do it: read, place, cover, read
//! again, and drop what still shows until nothing does.

use std::time::Instant;

use contract::{PageIndex, Picture};
use figure_labels::{Drawn, Refusal, agreed, places, still_read};
use gateway_ocr::{Languages, Pixels, Reading, TextReader};
use gateway_pdf::{Cover, Frame, Part, PartPicture, PdfDocument};

use crate::bmp;
use crate::judge::Tally;
use crate::truth::Wanted;

pub(crate) struct Figure<'a> {
    pub(crate) book: &'a dyn PdfDocument,
    pub(crate) page: PageIndex,
    pub(crate) frame: Frame,
    pub(crate) width: u32,
    pub(crate) tag: String,
}

impl Figure<'_> {
    fn draw(&self, width: u32, covered: &[(&str, Frame)]) -> Option<Picture> {
        let covers = covered.iter().enumerate().map(|(at, &(_, frame))| Cover {
            frame,
            asked: at == 0,
        });
        let part = Part::new(self.frame, width, covers.collect())?;
        match self.book.picture_of(self.page, &part) {
            Ok(PartPicture::Drawn(picture)) => Some(picture),
            _ => None,
        }
    }

    pub(crate) fn run(&self, reader: &dyn TextReader, wanted: &Wanted, tally: &mut Tally) {
        let labels: Vec<&str> = wanted.labels.iter().map(String::as_str).collect();
        let started = Instant::now();
        let Some(first) = self.draw(self.width, &[]) else {
            tally.undrawn += 1;
            return;
        };
        let drawn = Drawn {
            frame: self.frame,
            width: self.width,
        };
        let Some(found) = self.agreed_places(reader, &first, &labels) else {
            tally.too_much += 1;
            return;
        };
        tally.refused(&labels, &found, &self.tag);
        let mut covered: Vec<(&str, Frame)> = labels
            .iter()
            .zip(&found)
            .filter_map(|(&label, place)| place.ok().map(|place| (label, place)))
            .collect();
        let last = self.covered_until_gone(reader, &mut covered, tally);
        let taken = started.elapsed().as_secs_f64();
        tally.figure(labels.len(), taken, &self.tag);
        tally.judge(wanted, &covered, (&first, drawn), &self.tag);
        self.check_again(reader, &covered, tally);
        bmp::write(&format!("{}.bmp", self.tag), &last);
    }

    /// What the width drawn and another one both place. A frame too tall to be
    /// drawn at the other width is placed from the one alone.
    fn agreed_places(
        &self,
        reader: &dyn TextReader,
        first: &Picture,
        labels: &[&str],
    ) -> Option<Vec<Result<Frame, Refusal>>> {
        let place = |picture: &Picture, width: u32| {
            let drawn = Drawn {
                frame: self.frame,
                width,
            };
            places(&read(reader, picture), drawn, labels).ok()
        };
        let one = place(first, self.width)?;
        let width = self.other();
        match self.draw(width, &[]) {
            Some(picture) => Some(agreed(&one, &place(&picture, width)?)),
            None => {
                let covers = one.into_iter();
                Some(covers.map(|place| Ok(place?.cover())).collect())
            }
        }
    }

    fn other(&self) -> u32 {
        if self.width == 1_500 { 1_200 } else { 1_500 }
    }

    /// Drops what still shows at the width drawn or at another one, until
    /// nothing does.
    fn covered_until_gone(
        &self,
        reader: &dyn TextReader,
        covered: &mut Vec<(&str, Frame)>,
        tally: &mut Tally,
    ) -> Picture {
        loop {
            let (picture, shown) = self.shown(reader, self.width, covered);
            let (_, again) = self.shown(reader, self.other(), covered);
            let before = covered.len();
            let mut shows = shown.iter().zip(&again);
            covered.retain(|_| {
                let (&one, &two) = shows.next().expect("one for each");
                tally.shown += usize::from(one);
                tally.only_wider += usize::from(!one && two);
                !(one || two)
            });
            if before == covered.len() {
                return picture.expect("drawn before");
            }
        }
    }

    fn shown(
        &self,
        reader: &dyn TextReader,
        width: u32,
        covered: &[(&str, Frame)],
    ) -> (Option<Picture>, Vec<bool>) {
        let Some(picture) = self.draw(width, covered) else {
            return (None, vec![false; covered.len()]);
        };
        let drawn = Drawn {
            frame: self.frame,
            width,
        };
        let shown = still_read(&read(reader, &picture), drawn, covered).expect("in bounds");
        (Some(picture), shown)
    }

    /// Reads the covered picture at a width that no check used.
    fn check_again(&self, reader: &dyn TextReader, covered: &[(&str, Frame)], tally: &mut Tally) {
        let (_, shown) = self.shown(reader, 1_050, covered);
        for ((label, _), _) in covered.iter().zip(shown).filter(|(_, shown)| *shown) {
            println!("STILL {}: {label}", self.tag);
            tally.still += 1;
        }
    }
}

fn read(reader: &dyn TextReader, picture: &Picture) -> Reading {
    reader
        .read(Pixels::from(picture), &Languages::default())
        .expect("a reading")
}
