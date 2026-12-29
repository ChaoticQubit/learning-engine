use gateway_ocr::{Corners, ReadingError};

fn square(low: f32, high: f32) -> [[f32; 2]; 4] {
    [[low, low], [high, low], [high, high], [low, high]]
}

#[test]
fn corners_inside_the_picture_are_kept() {
    let corners = Corners::fitted(square(10.0, 20.0), 100, 50);
    assert_eq!(corners.map(Corners::points), Ok(square(10.0, 20.0)));
}

#[test]
fn a_corner_a_little_past_the_edge_is_brought_to_the_edge() {
    let points = [[-1.0, -0.5], [101.0, 0.0], [101.5, 50.9], [0.0, 50.0]];
    let fitted = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]];
    let corners = Corners::fitted(points, 100, 50);
    assert_eq!(corners.map(Corners::points), Ok(fitted));
}

#[test]
fn a_corner_far_outside_or_not_a_number_is_refused() {
    for bad in [-30.0, 130.0, f32::NAN, f32::INFINITY] {
        let mut points = square(10.0, 20.0);
        points[2][0] = bad;
        let refused = Corners::fitted(points, 100, 100);
        assert_eq!(refused, Err(ReadingError::OutsidePicture), "{bad}");
    }
}
