use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use gateway_pdf::MarkKind;
use hayro::hayro_interpret::font::GlyphRun;
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, Paint, SoftMask, TransformExt, interpret_page,
};
use hayro::hayro_syntax::page::Page;
use hayro::kurbo::{BezPath, Rect, Shape};

use crate::drawn::{Drawn, TooMuch};
use crate::letters::Letter;
use crate::shown_once::ShownOnce;

/// The letters of a page in the order the file writes them.
pub(crate) fn letters<'a>(page: &'a Page<'a>, cache: &InterpreterCache<'a>) -> Vec<Letter> {
    let mut reading = Reading::default();
    pass(page, cache, &mut reading);
    reading.letters.into_letters()
}

/// The letters of a page and the boxes of all else it draws.
pub(crate) struct Everything {
    pub(crate) letters: Vec<Letter>,
    pub(crate) marks: Vec<(MarkKind, Rect)>,
}

/// `None` if the page draws more than is read.
pub(crate) fn everything<'a>(
    page: &'a Page<'a>,
    cache: &InterpreterCache<'a>,
    sheet: Rect,
) -> Option<Everything> {
    let mut reading = Reading {
        drawn: Some(Drawn::on(sheet)),
        ..Reading::default()
    };
    let read = catch_unwind(AssertUnwindSafe(|| pass(page, cache, &mut reading)));
    if let Err(panic) = read {
        if panic.is::<TooMuch>() {
            return None;
        }
        resume_unwind(panic);
    }
    let marks = reading.drawn.map(Drawn::into_marks).unwrap_or_default();
    let letters = reading.letters.into_letters();
    Some(Everything { letters, marks })
}

/// One pass over what a page draws, without drawing it.
fn pass<'a>(page: &'a Page<'a>, cache: &InterpreterCache<'a>, device: &mut Reading) {
    let (width, height) = page.render_dimensions();
    let mut context = Context::new(
        page.initial_transform(true).to_kurbo(),
        Rect::new(0.0, 0.0, width.into(), height.into()),
        cache,
        page.xref(),
        InterpreterSettings::default(),
    );
    interpret_page(page, &mut context, device);
}

#[derive(Default)]
struct Reading {
    letters: ShownOnce,
    /// `None` when only the letters are asked for.
    drawn: Option<Drawn>,
}

impl<'a> Device<'a> for Reading {
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        for glyph in run.glyphs() {
            let letter = Letter::of(glyph, props.transform * glyph.transform());
            let seen = match &mut self.drawn {
                Some(drawn) => drawn.letter(letter.area),
                None => Some(letter.area),
            };
            if let Some(area) = seen {
                self.letters.add(Letter { area, ..letter });
            }
        }
    }

    fn draw_path(&mut self, path: &BezPath, props: DrawProps<'a>, mode: &DrawMode) {
        let Some(drawn) = &mut self.drawn else {
            return;
        };
        drawn.step();
        if let Some(kind) = painted(&props.paint, mode)
            && !path.elements().is_empty()
        {
            drawn.mark(kind, (props.transform * path.clone()).bounding_box());
        }
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        if let Some(drawn) = &mut self.drawn {
            drawn.step();
            let (width, height) = (image.width(), image.height());
            let own = Rect::new(0.0, 0.0, width.into(), height.into());
            drawn.mark(MarkKind::Picture, props.transform.transform_rect_bbox(own));
        }
    }

    fn push_clip_path(&mut self, clip: &ClipPath) {
        if let Some(drawn) = &mut self.drawn {
            drawn.clip_to(clip.path.bounding_box());
        }
    }

    fn pop_clip(&mut self) {
        if let Some(drawn) = &mut self.drawn {
            drawn.unclip();
        }
    }

    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }

    fn pop_transparency_group(&mut self) {}
}

/// The kind of mark a path leaves. A fill in white or nearly clear is not seen.
fn painted(paint: &Paint<'_>, mode: &DrawMode) -> Option<MarkKind> {
    match mode {
        DrawMode::Invisible => None,
        DrawMode::Stroke(_) | DrawMode::FillAndStroke(..) => Some(MarkKind::Stroke),
        DrawMode::Fill(_) => {
            let unseen = matches!(paint, Paint::Color(color) if {
                let [red, green, blue, alpha] = color.to_rgba().to_rgba8();
                alpha < 8 || red.min(green).min(blue) >= 250
            });
            (!unseen).then_some(MarkKind::Fill)
        }
    }
}
