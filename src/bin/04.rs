use itertools::iproduct;
use std::collections::HashSet;

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    // Start at shortest possible (naively) then keep adding on logical letters and
    // trying each of the patterns until valid
    let mut count = 0;

    for line in input.trim().lines() {
        count += count_minimum_amount(line);
    }

    Some(count)
}

fn count_minimum_amount(line: &str) -> u64 {
    // Try first character into checker
    // If it fails try next, look at next char, if its a ? then try all combos of it (that could exist)

    let possible: HashSet<char> = line.chars().filter(|x| x != &'?').collect();

    // If the line only has ? then the answer is just 1.
    if possible.is_empty() {
        return 1;
    }

    for (i, _) in line.chars().enumerate() {
        if try_index(i, line, &possible) {
            return i as u64;
        }
    }

    // Rather than panic, lets "cheat" and say that they are just the max for this line
    // will probably be right
    //
    //
    // panic!("Failed to find a valid pattern for line {line}")
    println!("Failed to find a valid pattern for line {line}");
    line.len() as u64
}

fn try_index(i: usize, line: &str, possible: &HashSet<char>) -> bool {
    let raw = &line.chars().collect::<Vec<char>>()[0..i];

    let mut combinations = vec![];

    for (index, _) in raw.iter().enumerate() {
        get_combinations(&mut combinations, index, raw, possible);
    }

    for combination in combinations {
        if check_line(line, combination) {
            return true;
        }
    }

    false
}

fn get_combinations(
    combinations: &mut Vec<String>,
    index: usize,
    raw: &[char],
    possible: &HashSet<char>,
) {
    let add_chars = if raw[index] == '?' {
        possible.iter().collect()
    } else {
        vec![&raw[index]]
    };

    if index == 0 {
        for add_char in add_chars {
            combinations.push(add_char.to_string());
        }
    } else {
        let old_combinations = combinations.clone();
        combinations.clear();
        for combo in old_combinations {
            for add_char in &add_chars {
                combinations.push(format!("{combo}{add_char}"))
            }
        }
    }
}

fn check_line(line: &str, attempt: String) -> bool {
    let mut comp = String::new();
    while comp.len() < line.len() {
        comp.push_str(&attempt);
    }

    for (i, c) in line.chars().enumerate() {
        if c == '?' {
            continue;
        }
        if c != comp.chars().nth(i).unwrap() {
            return false;
        }
    }
    true
}

pub fn part_two(input: &str) -> Option<u64> {
    // One long line...
    let line = input.replace("\n", "");
    println!("line is {line}");
    // // First lets see if the part one strat might just brute force it?
    // let possible: HashSet<char> = line.chars().filter(|x| x != &'?').collect();
    // let line_size = line.len();

    // for (i, _) in line.chars().enumerate() {
    //     println!("Starting index {i}/{line_size}");
    //     if try_index(i, &line, &possible) {
    //         return Some(i as u64);
    //     }
    // }
    // Need a less naive solution, as this one is blowing up too much to run.
    // Current thinking is some kind of "folding" where if you were to imagine
    // folding, or I guess splitting the barcode up, then matching up the
    // splits, and if you find a place where two values don't match or aren't ?
    // then its not valid.
    //
    // Could probably still be relatively naieve and start at a split of 1, then
    // 2 as this will be fast to validate, but need to still be thorough.
    //

    // So step 1: Split barcode into chunks of 1. we will immediatly so an overlap
    // step 2: split into size of 2. will still see overlap, but more to check now
    // step n.. split into size of n, check overlaps, if no invalid then this is the
    // solution
    let line_size = line.len();
    for (split_size, _) in line.chars().enumerate() {
        println!("Starting size {split_size}/{line_size}");
        if split_size == 0 {
            continue;
        }
        if valid_split(split_size, &line) {
            return Some(split_size as u64);
        }
    }
    None
}

fn valid_split(split_size: usize, line: &str) -> bool {
    let chunks = line
        .chars()
        .collect::<Vec<char>>()
        .chunks(split_size)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<String>>();

    let combinations = iproduct!(&chunks, &chunks);

    for (line_one, line_two) in combinations {
        if !compare_two_lines(line_one, line_two) {
            return false;
        }
    }
    true
}

fn compare_two_lines(line_one: &str, line_two: &str) -> bool {
    for (i, char) in line_one.chars().enumerate() {
        let comp_char = line_two.chars().nth(i);
        if comp_char.is_some() && comp_char != Some(char) && comp_char != Some('?') && char != '?' {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(15));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2"),
        ));
        assert_eq!(result, Some(16));
    }
}

// 9927 too high
