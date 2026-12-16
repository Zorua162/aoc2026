use std::fmt;

use std::collections::HashSet;

advent_of_code::solution!(3);

#[derive(Debug, Eq, Hash, PartialEq, Clone)]
struct Point {
    x: isize,
    y: isize,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, PartialEq)]
struct Square {
    corners: HashSet<Point>,
}
impl Square {
    fn is_valid(&self, points: &[Point]) -> bool {
        for corner in &self.corners {
            if !points.contains(corner) {
                return false;
            }
        }
        true
    }

    fn load(corners: [Point; 4]) -> Square {
        let mut corner_set = HashSet::new();
        for corner in &corners {
            corner_set.insert(corner.clone());
        }

        Square {
            corners: corner_set,
        }
    }
}

pub fn part_one(input: &str) -> Option<isize> {
    let points = parse_points(input);
    dbg!(&points);

    let max_size = count_size(input);

    Some(count_squares(&points, max_size))
}

fn count_size(input: &str) -> isize {
    let first_line = input.lines().collect::<Vec<&str>>()[0];
    first_line.len() as isize
}

fn count_squares(points: &[Point], max_size: isize) -> isize {
    let mut count = 0;
    // Loop over each point and then loop between current x/y and max size and look for 3 points
    for point in points {
        count += find_squares(point, points, max_size);
    }
    count
}

fn find_squares(point: &Point, points: &[Point], max_size: isize) -> isize {
    let mut count = 0;

    for i in 1..max_size {
        if check_square(points, point.x, point.y, i, i) {
            count += 1;
        }
    }
    count
}

fn check_square(points: &[Point], x1: isize, y1: isize, plus_x: isize, plus_y: isize) -> bool {
    has_point(points, x1 + plus_x, y1)
        && has_point(points, x1, y1 + plus_x)
        && has_point(points, x1 + plus_x, y1 + plus_y)
}

fn has_point(points: &[Point], x: isize, y: isize) -> bool {
    let point = Point { x, y };
    points.contains(&point)
}

fn parse_points(input: &str) -> Vec<Point> {
    let mut points = vec![];

    for (i, line) in input.lines().enumerate() {
        for (j, char) in line.chars().enumerate() {
            if char == '#' {
                points.push(Point {
                    x: j as isize,
                    y: i as isize,
                })
            }
        }
    }

    points
}

pub fn part_two(input: &str) -> Option<usize> {
    let points = parse_points(input);
    dbg!(&points);

    let max_size = count_size(input);

    let mut squares = vec![];

    // count += count_squares(&points, max_size);
    rotated_count(&mut squares, &points, max_size);

    Some(squares.len())
}

fn rotated_count(squares: &mut Vec<Square>, points: &[Point], max_size: isize) {
    for point in points {
        check_for_rotated(&mut *squares, points, point.x, point.y, max_size);
    }
}

fn check_for_rotated(
    squares: &mut Vec<Square>,
    points: &[Point],
    x: isize,
    y: isize,
    max_size: isize,
) {
    // Check one quadrant to the top and left of this point
    //

    // We start at a point we are searching
    // then we are going to generate "steps" to try find the corners
    // If we can do 4 steps that would return to our current location, then
    // we have a square.
    // We can then check the 4 corners of the square to see if it actually exists.
    //
    // So for example:
    // We start at postion 2,0
    // We iterate through possible steps, and first "valid" square would be, 1,0
    // This would then be applied 1,0, 0,1, -1,0, 0,-1

    for j in 0..max_size {
        for i in 0..max_size {
            if i == 0 && j == 0 {
                continue;
            }
            if let Some(square) = is_square(points, x, y, i, j) {
                println!("Rotated found at {}, {}, {}, {}", x, y, i, j);
                if !squares.contains(&square) {
                    squares.push(square);
                }
            }
        }
    }
}

fn is_square(points: &[Point], x: isize, y: isize, i: isize, j: isize) -> Option<Square> {
    // x and y are the center of the rotation.
    // i and j are distances moved out from x and y
    // This is a valid square if +/- i and j around x and y are all in points.

    // point1: x, y
    // point2: x + 2, y + 1
    // point3: x + 2 - 1, y + 1 + 2
    // point4: x + 2 - 1 - 2, y + 1 + 2 - 1
    //
    // point2: x + i, y + j
    // point3: x + i - j, y + i + j
    // point4: x - j, y + i
    // i switches with j on the vertical and horizontal.
    //

    if (x + i - j) < 0 || (x - j) < 0 {
        return None;
    }

    let square = Square::load([
        Point { x, y },
        Point { x: x + i, y: y + j },
        Point {
            x: x + i - j,
            y: y + i + j,
        },
        Point { x: x - j, y: y + i },
    ]);

    if square.is_valid(points) {
        return Some(square);
    }
    None

    // has_point(points, x + i, y + j)
    //     && has_point(points, x + i - j, y + i + j)
    //     && has_point(points, x - j, y + i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_simple() {
        let result = part_one(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("simple"),
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_medium() {
        let result = part_one(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("medium"),
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two_01() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2-01"),
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_02() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2-02"),
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_03() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2-03"),
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_04() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2-04"),
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_05() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2-05"),
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2-many"),
        ));
        // For some reason this is expecte to
        assert_eq!(result, Some(196));
    }
}

// Addendum
// Running this I can see now its a super unoptimized solution. Give more time I'd
// really like to come back to it and optimize it more
