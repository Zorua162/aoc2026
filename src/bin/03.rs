use std::fmt;

advent_of_code::solution!(3);

#[derive(Debug, PartialEq)]
struct Point {
    x: usize,
    y: usize,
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

    Some(count_squares(points, max_size))
}

fn count_size(input: &str) -> usize {
    let first_line = input.lines().collect::<Vec<&str>>()[0];
    first_line.len()
}

fn count_squares(points: Vec<Point>, max_size: usize) -> usize {
    let mut count = 0;
    // Loop over each point and then loop between current x/y and max size and look for 3 points
    for point in &points {
        count += find_squares(point, &points, max_size);
    }
    count
}

fn find_squares(point: &Point, points: &[Point], max_size: usize) -> usize {
    let mut count = 0;

    for i in 1..max_size {
        if check_square(points, point.x, point.y, i, i) {
            println!("Count found at {}", point);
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

pub fn part_two(_input: &str) -> Option<u64> {
    None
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
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, None);
    }
}
