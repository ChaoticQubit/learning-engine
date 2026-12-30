use crate::area::Area;
use crate::band::Band;

/// On a scanned page nothing tells a drawing from the paper, so the empty room
/// between the caption and the text is taken.
pub(crate) fn empty_room(band: &Band<'_>, own: &Area, (_, height): (f32, f32)) -> Option<Area> {
    let columns = band
        .blockers()
        .filter(|area| area.shared(own) > 0.5 * own.width().min(area.width()));
    let column = columns.fold(*own, |all, area| {
        Area::new(
            all.left.min(area.left),
            own.top,
            all.right.max(area.right),
            own.bottom,
        )
    });
    let edge = 0.05 * height;
    let room = Area::new(
        column.left.max(band.area.left),
        band.area.top.max(edge),
        column.right.min(band.area.right),
        band.area.bottom.min(height - edge),
    );
    let large = room.height() > 50.0 && room.width() > 60.0;
    large.then_some(room)
}
