use contract::{LongestSide, PageSize, Picture};
use gateway_pdf::{Part, PdfError};
use hayro::hayro_interpret::{InterpreterSettings, TransformExt};
use hayro::hayro_syntax::page::Page;
use hayro::kurbo::Affine;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::{Pixmap, RasterizerSettings, RenderContext, Resources, TargetInit};
use hayro::{RenderCache, RenderSettings, render_into};

use crate::claims::refuse_large_pictures;
use crate::cover::paint_over;

/// Draws the page on white. The library's own `render` cuts the sides to whole
/// pixels, which can lose one, so the two sides are rounded here.
pub(crate) fn draw(page: &Page<'_>, longest_side: LongestSide) -> Result<Picture, PdfError> {
    refuse_large_pictures(page)?;
    let (width, height) = page.render_dimensions();
    let (width, height) = (f64::from(width), f64::from(height));
    let scale = f64::from(longest_side.get()) / width.max(height);
    let pixels = |points: f64| (points * scale).round().max(1.0) as u16;
    let (across, down) = (pixels(width), pixels(height));
    let stretch = Affine::scale_non_uniform(f64::from(across) / width, f64::from(down) / height);
    let bytes = raster(page, (across, down), stretch);
    Picture::new(across.into(), down.into(), bytes).map_err(|_| PdfError::Failed)
}

/// Draws what of the part lies on the page, without the rest of it.
pub(crate) fn draw_part(page: &Page<'_>, part: &Part) -> Result<Picture, PdfError> {
    refuse_large_pictures(page)?;
    let (width, height) = page.render_dimensions();
    let (shown, down) = part.on(PageSize { width, height })?;
    let (left, top) = (f64::from(shown.left()), f64::from(shown.top()));
    let scale = (
        f64::from(part.width()) / (f64::from(shown.right()) - left),
        f64::from(down) / (f64::from(shown.bottom()) - top),
    );
    let moved = Affine::scale_non_uniform(scale.0, scale.1) * Affine::translate((-left, -top));
    let sides = (part.width() as u16, down as u16);
    let mut bytes = raster(page, sides, moved);
    paint_over(&mut bytes, sides, moved, part.covers());
    Picture::new(part.width(), down, bytes).map_err(|_| PdfError::Failed)
}

/// The pixels of a picture of these sides, `place` putting the points of the
/// page as it is shown into it.
fn raster(page: &Page<'_>, (across, down): (u16, u16), place: Affine) -> Vec<u8> {
    let mut context = RenderContext::new(across, down);
    render_into(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &mut context,
        place * page.initial_transform(true).to_kurbo(),
    );
    context.flush();
    let mut pixmap = Pixmap::new(across, down);
    let settings = RasterizerSettings {
        target_init: TargetInit::Clear(WHITE),
        ..RasterizerSettings::default()
    };
    context.render_with(&mut pixmap, &mut Resources::default(), settings);
    pixmap.data_as_u8_slice().to_vec()
}
