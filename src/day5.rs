use std::collections::HashSet;

pub fn part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut nums = HashSet::new();

    // go through all combos of up to 3 presses
    for b1 in &buttons {
        let val = b1(0);
        nums.insert(val);
        for b2 in &buttons {
            let val = b2(val);
            nums.insert(val);
            for b3 in &buttons {
                nums.insert(b3(val));
            }
        }
    }

    nums.into_iter().sum()
}

pub fn part2(input: &str) -> u64 {
    const FOUR_DIGITS: usize = 10_000;

    let buttons = parse_buttons(input);
    // array showing which numbers are visited. results limited to four digits
    let mut numbers = [false; FOUR_DIGITS];

    // stack of numbers still to try every button on, starting from the initial display of 0.
    // the order they're tried in doesn't change which numbers are reachable
    let mut stack = Vec::with_capacity(buttons.len());
    stack.push(0);

    while let Some(next) = stack.pop() {
        // a number can be pushed several times before it's first popped, so skip repeats
        if !numbers[next] {
            numbers[next] = true;
            // press every button and push each result to be tried in turn
            for button in &buttons {
                let result = button(next as u64) as usize;
                // a button that would exceed four digits leaves the display on `next`,
                // which is already visited, so there's nothing to push
                if result >= FOUR_DIGITS {
                    continue;
                }
                stack.push(result)
            }
        }
    }
    numbers
        .iter()
        .enumerate()
        .filter(|(_, visited)| **visited)
        .map(|(val, _)| val as u64)
        .sum()
}

fn parse_buttons(input: &str) -> Vec<Box<dyn Fn(u64) -> u64>> {
    let mut buttons: Vec<Box<dyn Fn(u64) -> u64>> = Vec::new();
    for button in input.trim().split_ascii_whitespace() {
        let button = button.strip_prefix('[').expect("buttons start with [");
        let button = button.strip_suffix(']').expect("buttons end with ]");

        // multiply
        if let Some(val) = button.strip_prefix('*') {
            let val: u64 = val.parse().expect("multiplier should be a number");
            buttons.push(Box::new(move |num| num * val));
            continue;
        }
        // divide
        if let Some(val) = button.strip_prefix('/') {
            let val: u64 = val.parse().expect("divisor should be a number");
            buttons.push(Box::new(move |num| num / val));
            continue;
        }
        // replace
        if let Some((from, to)) = button.split_once("->") {
            let from: u64 = from.parse().expect("digits should parse");
            let to: u64 = to.parse().expect("digits should parse");
            assert!(from < 10 && to < 10, "should be single digits in repl");
            buttons.push(Box::new(move |mut num| {
                if num == 0 {
                    return if from == 0 { to } else { 0 };
                }
                let (mut out, mut place) = (0, 1);
                while num > 0 {
                    let digit = num % 10;
                    out += place * if digit == from { to } else { digit };
                    place *= 10;
                    num /= 10;
                }
                out
            }));
            continue;
        }
        match button {
            "oct" => {
                buttons.push(Box::new(|mut num| {
                    let (mut out, mut place) = (0, 1);
                    while num > 0 {
                        out += (num % 8) * place;
                        place *= 10;
                        num /= 8;
                    }
                    out
                }));
            }
            "bksp" => {
                buttons.push(Box::new(|num| num / 10));
            }
            // append
            n if n.bytes().all(|b| b.is_ascii_digit()) => {
                let val: u64 = n.parse().expect("button should be a number");
                // shift the display left by the width of the new digits, then add them;
                // a display of 0 shifts to 0, so it is replaced rather than appended to
                let shift = 10u64.pow(n.len() as u32);
                buttons.push(Box::new(move |num| num * shift + val));
            }
            _ => panic!("unrecognised button '[{button}]'"),
        }
    }
    buttons
}

#[cfg(test)]
mod tests {
    use super::{parse_buttons, part1, part2};

    // Example from the puzzle text.

    #[test]
    fn part1_example() {
        // Reachable in at most three presses, starting from 0:
        // 0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn single_button_presses_from_the_puzzle_text() {
        // (button, displayed value, displayed value after one press)
        let presses = [
            ("[3]", 0, 3),
            ("[3]", 3, 33),
            ("[*11]", 0, 0),
            ("[*11]", 123, 1353),
            ("[/7]", 118, 16),
            ("[/7]", 16, 2),
            ("[1->8]", 101, 808),
            ("[0->8]", 0, 8),
            ("[oct]", 123, 173),
            ("[oct]", 173, 255),
            ("[bksp]", 26, 2),
            ("[bksp]", 2, 0),
            ("[bksp]", 0, 0),
        ];
        for (button, before, after) in presses {
            let buttons = parse_buttons(button);
            assert_eq!(buttons.len(), 1, "button: {button}");
            assert_eq!(
                buttons[0](before),
                after,
                "button: {button}, display: {before}"
            );
        }
    }

    // Single-button cases not in the puzzle text, each built from one of its button descriptions.

    #[test]
    fn part1_append_button() {
        // [3] takes 0 to 3, then 33, then 333.
        assert_eq!(part1("[3]"), 3 + 33 + 333);
    }

    #[test]
    fn part1_replace_button_changes_zero() {
        // [0->8] takes 0 to 8, and 8 has no 0 left to replace.
        assert_eq!(part1("[0->8]"), 8);
    }

    #[test]
    fn part1_buttons_that_leave_zero_unchanged() {
        for button in ["[*11]", "[/7]", "[oct]", "[bksp]"] {
            assert_eq!(part1(button), 0, "button: {button}");
        }
    }

    #[test]
    fn part1_no_buttons() {
        // Only the starting value 0 is reachable.
        assert_eq!(part1(""), 0);
    }

    // Part 2 examples from the puzzle text.

    #[test]
    fn part2_example() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }

    #[test]
    fn part2_button_that_would_exceed_four_digits_does_nothing() {
        // [*2] takes 4096 to 8192, but has no effect on 8192. [4096] only works from 0.
        assert_eq!(part2("[4096] [*2]"), 4096 + 8192);
    }

    // Part 2 cases not in the puzzle text.

    #[test]
    fn part2_more_than_three_presses() {
        // [3] takes 0 to 3, 33, 333, then 3333 on the fourth press, and has no effect after that.
        assert_eq!(part2("[3]"), 3 + 33 + 333 + 3333);
    }

    #[test]
    fn part2_largest_displayable_value_is_9999() {
        // 4999 doubles to 9998, which fits on the screen.
        assert_eq!(part2("[4999] [*2]"), 4999 + 9998);
        // 5000 would double to 10000, which doesn't.
        assert_eq!(part2("[5000] [*2]"), 5000);
    }

    #[test]
    fn part2_oct_obeys_the_limit() {
        // 9999 is 23417 in octal, which is five digits, so [oct] has no effect.
        assert_eq!(part2("[9999] [oct]"), 9999);
    }

    #[test]
    fn part2_buttons_that_leave_zero_unchanged() {
        for button in ["[*11]", "[/7]", "[oct]", "[bksp]"] {
            assert_eq!(part2(button), 0, "button: {button}");
        }
    }

    #[test]
    fn part2_no_buttons() {
        // Only the starting value 0 is reachable.
        assert_eq!(part2(""), 0);
    }
}
