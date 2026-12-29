use gateway_pdf::Spot;
use hayro::hayro_interpret::TransformExt;
use hayro::hayro_syntax::page::Page;
use hayro::kurbo::Point;

/// Where the point a destination names is on the page as it is shown. A turned
/// page shows the `x` of the file down and the `y` across.
pub(crate) fn shown_spot(page: &Page<'_>, x: Option<f64>, y: Option<f64>) -> Option<Spot> {
    let turn = page.initial_transform(true).to_kurbo();
    let (width, height) = page.render_dimensions();
    let at = turn * Point::new(x.unwrap_or(0.0), y.unwrap_or(0.0));
    let step = turn * Point::new(1.0, 0.0) - turn * Point::ZERO;
    let level = step.x.abs() > step.y.abs();
    let (across, down) = if level { (x, y) } else { (y, x) };
    let part = |at: f64, side: f32| {
        let part = at / f64::from(side);
        part.is_finite().then(|| part.clamp(0.0, 1.0))
    };
    let across = across.and(part(at.x, width));
    Spot::new(across, down.and(part(at.y, height))).ok()
}
