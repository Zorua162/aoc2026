use std::fmt;

advent_of_code::solution!(3);

#[derive(Debug, PartialEq)]
struct Point {
    x: usize,
    y: usize,
}

#[derive(Debug, PartialEq)]
struct Square {
    points: [Point; 4],
}

impl Square {
    fn from(x: usize, y: usize, i: usize, j: usize) -> Self {
        Self {
            points: [
                Point { x: x - j, y: y + i },
                Point { x: x + i, y: y + j },
                Point { x: x + j, y: y - i },
                Point { x: x - i, y: y - j },
            ],
        }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let points = parse_points(input);
    dbg!(&points);

    let max_size = count_size(input);

    Some(count_squares(&points, max_size))
}

fn count_size(input: &str) -> usize {
    let first_line = input.lines().collect::<Vec<&str>>()[0];
    first_line.len()
}

fn count_squares(points: &[Point], max_size: usize) -> usize {
    let mut count = 0;
    // Loop over each point and then loop between current x/y and max size and look for 3 points
    for point in points {
        count += find_squares(point, points, max_size);
    }
    count
}

fn find_squares(point: &Point, points: &[Point], max_size: usize) -> usize {
    let mut count = 0;

    for i in 1..max_size {
        if check_square(points, point.x, point.y, i, i) {
            count += 1;
        }
    }
    count
}

fn check_square(points: &[Point], x1: usize, y1: usize, plus_x: usize, plus_y: usize) -> bool {
    has_point(points, x1 + plus_x, y1)
        && has_point(points, x1, y1 + plus_x)
        && has_point(points, x1 + plus_x, y1 + plus_y)
}

fn has_point(points: &[Point], x: usize, y: usize) -> bool {
    let point = Point { x, y };
    points.contains(&point)
}

fn parse_points(input: &str) -> Vec<Point> {
    let mut points = vec![];

    for (i, line) in input.lines().enumerate() {
        for (j, char) in line.chars().enumerate() {
            if char == '#' {
                points.push(Point { x: j, y: i })
            }
        }
    }

    points
}

pub fn part_two(input: &str) -> Option<usize> {
    let points = parse_points(input);
    dbg!(&points);

    let max_size = count_size(input);

    let count = count_squares(&points, max_size);

    Some(count + rotated_count(&points, max_size))
}

fn rotated_count(points: &[Point], max_size: usize) -> usize {
    let mut count = 0;

    for x in 0..max_size {
        for y in 0..max_size {
            count += check_for_rotated(points, x, y, max_size)
        }
    }

    count
}

fn check_for_rotated(points: &[Point], x: usize, y: usize, max_size: usize) -> usize {
    // Check one quadrant to the top and left of this point
    //
    // y is 0 to point.y
    // x is x to max_size
    //
    // let mut found_squares = vec![];
    let mut count = 0;
    for j in 1..max_size {
        for i in 1..max_size {
            if (x as isize) - (i as isize) < 0 || (x as isize) - (j as isize) < 0 {
                continue;
            }

            if (y as isize) - (i as isize) < 0 || (y as isize) - (j as isize) < 0 {
                continue;
            }

            if i == 0 && j == 0 {
                continue;
            }
            // let square = Square::from(x, y, i, j);
            if is_square(points, x, y, i, j) {
                println!("Rotated found at {}, {}, {}, {}", x, y, i, j);
                count += 1;
                // found_squares.push(square);
            }
        }
    }

    count
}

fn is_square(points: &[Point], x: usize, y: usize, i: usize, j: usize) -> bool {
    // x and y are the center of the rotation.
    // i and j are distances moved out from x and y
    // This is a valid square if +/- i and j around x and y are all in points.

    // x - 2, y + 1
    // x + 1, y + 2
    // x + 2, y - 1
    // x - 1, y - 2
    //
    // x - j, y + i
    // x + i, y + j
    // x + j, y - i
    // x - i, y - j
    //
    //
    // i switches with j on the vertical and horizontal.

    has_point(points, x - j, y + i)
        && has_point(points, x + i, y + j)
        && has_point(points, x + j, y - i)
        && has_point(points, x - i, y - j)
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(196));
    }
}
