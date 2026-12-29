use hayro::hayro_interpret::font::{Glyph, GlyphRun};
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, SoftMask, TransformExt, interpret_page,
};
use hayro::hayro_syntax::page::Page;
use hayro::kurbo::{Affine, BezPath, Point, Rect, Shape, Vec2};

use crate::letter_text::letter_text;
use crate::shown_once::ShownOnce;

/// The part of the font size a letter without an outline is taken to be high.
const TYPE_3_HEIGHT: f64 = 0.7;

/// One letter as it is shown: lengths are points from the top left of the page.
pub(crate) struct Letter {
    pub(crate) text: String,
    pub(crate) origin: Point,
    /// The direction of writing, of length 1.
    pub(crate) along: Vec2,
    pub(crate) advance: f64,
    /// The font size.
    pub(crate) em: f64,
    /// The box around the ink.
    pub(crate) area: Rect,
}

/// The letters of a page in the order the file writes them.
pub(crate) fn letters<'a>(page: &'a Page<'a>, cache: &InterpreterCache<'a>) -> Vec<Letter> {
    let (width, height) = page.render_dimensions();
    let mut context = Context::new(
        page.initial_transform(true).to_kurbo(),
        Rect::new(0.0, 0.0, width.into(), height.into()),
        cache,
        page.xref(),
        InterpreterSettings::default(),
    );
    let mut collected = Collected(ShownOnce::default());
    interpret_page(page, &mut context, &mut collected);
    collected.0.into_letters()
}

struct Collected(ShownOnce);

impl Collected {
    fn take(&mut self, glyph: &Glyph<'_>, transform: Affine) {
        let text = letter_text(glyph);
        let origin = transform * Point::ZERO;
        let unit = transform * Point::new(1000.0, 0.0) - origin;
        let em = (transform * Point::new(0.0, 1000.0) - origin).hypot();
        let along = unit / unit.hypot().max(f64::EPSILON);
        let (width, ink) = match glyph {
            Glyph::Outline(outline) => {
                let path = transform * outline.outline();
                let ink = (!path.elements().is_empty()).then(|| path.bounding_box());
                (outline.advance_width(), ink)
            }
            Glyph::Type3(font) => (font.advance_width(), None),
        };
        let advance = unit.hypot() * f64::from(width.unwrap_or(0.0)) / 1000.0;
        let area = ink.unwrap_or_else(|| {
            let up = Vec2::new(along.y, -along.x) * (TYPE_3_HEIGHT * em);
            Rect::from_points(origin, origin + along * advance).union_pt(origin + up)
        });
        self.0.add(Letter {
            text,
            origin,
            along,
            advance,
            em,
            area,
        });
    }
}

impl<'a> Device<'a> for Collected {
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        for glyph in run.glyphs() {
            self.take(glyph, props.transform * glyph.transform());
        }
    }

    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}

    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {}

    fn push_clip_path(&mut self, _: &ClipPath) {}

    fn pop_clip(&mut self) {}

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
