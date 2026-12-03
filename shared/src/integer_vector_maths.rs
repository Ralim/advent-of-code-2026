pub type Point = (isize, isize);
pub type Line = (Point, Point);

pub fn rotate_line_90_degrees_clockwise(line: Line) -> Line {
    let (p1, p2) = line;
    let delta_row = p2.0 - p1.0;
    let delta_col = p2.1 - p1.1;

    // Rotate edge vector 90 degrees clockwise: (-dc, dr)
    let p3 = (p2.0 - delta_col, p2.1 + delta_row);
    let p4 = (p1.0 - delta_col, p1.1 + delta_row);

    (p3, p4)
}

pub fn point_is_positive_quadrant(point: &Point) -> bool {
    point.0 >= 0 && point.1 >= 0
}

pub fn point_is_origin(point: &Point) -> bool {
    point.0 == 0 && point.1 == 0
}

pub fn point_is_negative_quadrant(point: &Point) -> bool {
    point.0 < 0 && point.1 < 0
}
