use std::collections::HashMap;

advent_of_code::solution!(2);

#[derive(PartialEq, Eq, Hash, Debug)]
enum Colour {
    R,
    O,
    Y,
    G,
    B,
    V,
}

fn load_colour(input: char) -> Colour {
    match input {
        'r' => Colour::R,
        'o' => Colour::O,
        'y' => Colour::Y,
        'g' => Colour::G,
        'b' => Colour::B,
        'v' => Colour::V,
        _ => panic!("Unknown input \"{input}\""),
    }
}

fn next(colour: Colour) -> Colour {
    match colour {
        Colour::R => Colour::O,
        Colour::O => Colour::Y,
        Colour::Y => Colour::G,
        Colour::G => Colour::B,
        Colour::B => Colour::V,
        Colour::V => Colour::R,
    }
}

fn dist_to_update(mut current_colour: Colour, target_char: &Colour) -> u64 {
    // Start at a distance of 1 so we don't accidentally stay at initial
    let mut out_dist = 1;
    current_colour = next(current_colour);
    while &current_colour != target_char {
        current_colour = next(current_colour);
        out_dist += 1;
    }
    out_dist
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut dist: u64 = 0;
    let mut current_colour = load_colour('r');
    for char in input.trim().chars() {
        dbg!(&char);
        let next_colour = load_colour(char);
        dist += dist_to_update(current_colour, &next_colour);
        dbg!(&dist);
        current_colour = next_colour;
    }

    Some(dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    // roygbv
    // rrvvbbggyyoo
    let mut counts: HashMap<Colour, i32> = HashMap::new();
    let out_order = vec!['r', 'v', 'b', 'g', 'y', 'o'];

    for input_char in input.trim().chars() {
        let current_col = load_colour(input_char);
        // counts.entry(current_col).or_default() += 1;
        *counts.entry(current_col).or_default() += 1;
    }
    dbg!(&counts);

    let mut sorted = String::new();

    for char in out_order {
        dbg!(&char);
        let current = load_colour(char);

        let count = counts.get(&current).unwrap_or(&0);
        dbg!(&count);

        for _ in 0..*count {
            sorted += &char.to_string();
        }
    }

    dbg!(&sorted);

    part_one(&sorted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dist_to_update() {
        let current_char = load_colour('o');
        let char = &load_colour('b');
        let result: u64 = dist_to_update(current_char, char);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2"),
        ));
        assert_eq!(result, Some(32));
    }
}
