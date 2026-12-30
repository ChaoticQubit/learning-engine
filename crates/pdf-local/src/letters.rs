use hayro::hayro_interpret::font::Glyph;
use hayro::kurbo::{Affine, Point, Rect, Shape, Vec2};

use crate::letter_text::letter_text;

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

impl Letter {
    /// The letter that `transform` puts on the page.
    pub(crate) fn of(glyph: &Glyph<'_>, transform: Affine) -> Self {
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
        Self {
            text: letter_text(glyph),
            origin,
            along,
            advance,
            em,
            area,
        }
    }
}
