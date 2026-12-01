use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut id_map: HashMap<u64, u64> = HashMap::new();

    for id in input.lines() {
        let parsed_id: u64 = id.parse().expect("Expected a number here");
        *id_map.entry(parsed_id).or_default() += 1;
    }

    let mut sorted: Vec<_> = id_map.iter().collect();
    sorted.sort_by_key(|a| Reverse(*a.1));
    dbg!(&sorted);

    Some(sorted[0].0 * sorted[1].0 * sorted[2].0)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut id_map: HashMap<u64, u64> = HashMap::new();

    for id in input.lines() {
        let parsed_id: u64 = id.parse().expect("Expected a number here");
        *id_map.entry(parsed_id).or_default() += 1;
    }

    let mut sorted: Vec<_> = id_map.iter().collect();
    sorted.sort_by_key(|a| *a.1);
    dbg!(&sorted);

    Some(sorted[0].0 * sorted[1].0 * sorted[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(193050));
    }
}
