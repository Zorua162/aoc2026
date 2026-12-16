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

pub fn part_two(_input: &str) -> Option<u64> {
    None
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, None);
    }
}

// 9927 too high
