use std::collections::HashSet;

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    // Parse each button
    let buttons = input.split_whitespace().collect();
    println!("{buttons:?}");
    // Create all the power permutations
    let combos = create_combos(buttons);
    println!("{combos:?}");
    // Run each one and add the results to a set
    let outs = run_combos(combos);
    // sum the set
    let out_nums: Vec<u64> = outs
        .into_iter()
        .map(|x| x.parse().expect("Expected a value here {x}"))
        .collect();

    Some(out_nums.iter().sum())
}

fn create_combos(buttons: Vec<&str>) -> Vec<Vec<&str>> {
    let mut out_buttons = vec![];

    for button0 in &buttons {
        out_buttons.push(vec![*button0]);
        for button1 in &buttons {
            out_buttons.push(vec![button0, button1]);
            for button2 in &buttons {
                out_buttons.push(vec![button0, button1, button2])
            }
        }
    }

    out_buttons
}

fn run_combos(combos: Vec<Vec<&str>>) -> Vec<String> {
    let mut out = HashSet::new();

    for combo in combos {
        out.insert(do_combo(combo));
    }

    out.into_iter().collect()
}

fn do_combo(combo: Vec<&str>) -> String {
    let mut current_value = String::from("0");
    for input in combo {
        current_value = do_input(current_value, input);
    }
    current_value
}

fn do_input(mut current_value: String, input: &str) -> String {
    current_value = match input {
        "[oct]" => {
            let parsed_value: u64 = current_value
                .parse()
                .expect("Expected a parsed value here {current_value}");
            format!("{parsed_value:o}")
        }
        "[bksp]" => do_bksp(current_value),
        i => do_with_value(i, current_value),
    };
    current_value
}

fn do_with_value(button: &str, current_value: String) -> String {
    let in_bracket = button[1..button.len() - 1].to_string();

    if in_bracket.len() == 1 {
        if current_value == "0" {
            return in_bracket;
        } else {
            return format!("{current_value}{in_bracket}");
        }
    } else if in_bracket.starts_with('*') {
        return do_operation(current_value, "*", in_bracket);
    } else if in_bracket.starts_with('/') {
        return do_operation(current_value, "/", in_bracket);
    }
    do_replace(current_value, in_bracket)
}

fn do_replace(current_value: String, in_bracket: String) -> String {
    let split: Vec<&str> = in_bracket.split("->").collect();

    let err_msg = format!("Expected two values in split {split:?}");
    let find = split.first().expect(&err_msg);
    let replace = split.get(1).expect(&err_msg);

    let mut out = String::new();

    for char in current_value.chars() {
        if char.to_string() == *find {
            out.push_str(replace.as_ref());
        } else {
            out.push(char)
        }
    }

    out
}

fn do_operation(current_value: String, arg: &str, in_bracket: String) -> String {
    let value: u64 = current_value
        .parse()
        .expect("Expected a number here, got {current_value}");

    let bracket_value: u64 = in_bracket[1..]
        .parse()
        .unwrap_or_else(|_| panic!(r#"Expected a number here, got {in_bracket}"#));

    let out = match arg {
        "*" => value * bracket_value,
        "/" => value / bracket_value,
        u => panic!("Unknown operation {u}"),
    };

    format!("{out}")
}

fn do_bksp(current_value: String) -> String {
    let current_value_size = current_value.len();
    if current_value_size == 1 {
        return "0".to_string();
    }

    current_value[..current_value_size - 1].to_string()
}

pub fn part_two(input: &str) -> Option<u64> {
    // Depth first search, going along each set of buttons until the button press outputs
    // a 5 digit number, which doesn't get added
    //
    let buttons = input.split_whitespace().collect::<Vec<&str>>();
    let current_value = "0".to_string();
    let possible_values = get_values(&buttons, current_value);

    Some(
        possible_values
            .iter()
            .map(|x| x.parse::<u64>().expect("Expected value to be parseable"))
            .sum(),
    )
}

fn get_values(buttons: &Vec<&str>, current_value: String) -> Vec<String> {
    let mut values = vec![];
    for button in buttons {
        // Do this button, then call get_values on this new value if its valid
        let value = do_input(current_value.clone(), button);
        if value.len() > 4 {
            continue;
        }

        if !values.contains(&value) {
            values.push(value.clone());
            values.extend(get_values(buttons, value))
        }
    }

    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(35332647));
    }
}
