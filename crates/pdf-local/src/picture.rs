use contract::{LongestSide, Picture};
use gateway_pdf::PdfError;
use hayro::hayro_interpret::{InterpreterSettings, TransformExt};
use hayro::hayro_syntax::page::Page;
use hayro::kurbo::Affine;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::{Pixmap, RasterizerSettings, RenderContext, Resources, TargetInit};
use hayro::{RenderCache, RenderSettings, render_into};

use crate::claims::refuse_large_pictures;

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

    let mut context = RenderContext::new(across, down);
    render_into(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &mut context,
        stretch * page.initial_transform(true).to_kurbo(),
    );
    context.flush();
    let mut pixmap = Pixmap::new(across, down);
    let settings = RasterizerSettings {
        target_init: TargetInit::Clear(WHITE),
        ..RasterizerSettings::default()
    };
    context.render_with(&mut pixmap, &mut Resources::default(), settings);

    let bytes = pixmap.data_as_u8_slice().to_vec();
    Picture::new(across.into(), down.into(), bytes).map_err(|_| PdfError::Failed)
}
