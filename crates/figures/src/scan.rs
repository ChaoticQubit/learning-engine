use crate::area::Area;
use crate::band::Band;

/// On a scanned page nothing tells a drawing from the paper, so the empty room
/// between the caption and the text is taken.
pub(crate) fn empty_room(band: &Band<'_>, own: &Area, (_, height): (f32, f32)) -> Option<Area> {
    let edge = 0.05 * height;
    let mut room = Area::new(
        own.left.max(band.area.left),
        band.area.top.max(edge),
        own.right.min(band.area.right),
        band.area.bottom.min(height - edge),
    );
    let columns = band
        .blockers()
        .filter(|area| area.shared(own) > 0.5 * own.width().min(area.width()));
    for column in columns {
        let left = room.left.min(column.left.max(band.area.left));
        let right = room.right.max(column.right.min(band.area.right));
        for (left, right) in [(left, room.right), (room.left, right)] {
            let wider = Area::new(
                left.min(room.left),
                room.top,
                right.max(room.right),
                room.bottom,
            );
            if wider != room && band.clear(&wider) {
                room = wider;
            }
        }
    }
    let large = room.height() > 50.0 && room.width() > 60.0;
    large.then_some(room)
}
