use std::collections::HashSet;

use shared::{ChallengeDay, Question, get_question_data_line, replace_digit, u32_to_octal_num};

fn main() {
    let t_a = std::thread::spawn(|| {
        let ans = part_a(Question::Question);
        println!("Part A:{ans}");
    });
    let t_b = std::thread::spawn(|| {
        let ans = part_b(Question::Question);
        println!("Part B:{ans}");
    });
    t_a.join().unwrap();
    t_b.join().unwrap();
}

#[derive(Debug)]
enum Button {
    AppendRight { number: u32 },
    Multiply { number: u32 },
    Divide { number: u32 },
    Replace { a: u32, b: u32 },
    ToOctal {},
    Backspace {},
}
impl Button {
    fn checked_apply(&self, accumulator: u32) -> Option<u32> {
        match self {
            Button::AppendRight { number } => accumulator.checked_mul(10)?.checked_add(*number),
            Button::Multiply { number } => accumulator.checked_mul(*number),
            Button::Divide { number } => Some(accumulator / number), // u32 div so rounds down (truncates)
            Button::Replace { a, b } => u32::try_from(replace_digit(accumulator, *a, *b)).ok(),
            Button::ToOctal {} => u32::try_from(u32_to_octal_num(accumulator)).ok(),
            Button::Backspace {} => Some(accumulator / 10), // Drop last
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        match value {
            "[oct]" => Self::ToOctal {},
            "[bksp]" => Self::Backspace {},
            _ => {
                let trimmed = &value[1..value.len() - 1];
                if trimmed.contains("->") {
                    //a and b are either side
                    let (a, b) = trimmed.split_once("->").unwrap();
                    Self::Replace {
                        a: a.parse().unwrap(),
                        b: b.parse().unwrap(),
                    }
                } else if trimmed.contains("*") {
                    let mul = trimmed[1..].parse().unwrap();
                    Self::Multiply { number: mul }
                } else if trimmed.contains("/") {
                    let mul = trimmed[1..].parse().unwrap();
                    Self::Divide { number: mul }
                } else {
                    // Just number append
                    Self::AppendRight {
                        number: trimmed.parse().unwrap(),
                    }
                }
            }
        }
    }
}

fn sum_distinct_displays(buttons: &[Button], presses: usize) -> u32 {
    let mut displays = HashSet::from([0]);
    // Depth first search; run all buttons on each display so far.
    for _ in 0..presses {
        // Replace hashset with results from this pass.
        // This will cull duplicates for us without memo
        displays = displays
            .into_iter()
            .flat_map(|display| {
                buttons.iter().map(move |button| {
                    button
                        .checked_apply(display)
                        .unwrap_or_else(|| panic!("Fuck {button:?} -> {display}"))
                })
            })
            .collect();
    }
    displays.into_iter().sum()
}
fn sum_distinct_combos_until_four_digit_overflow_stall(buttons: &[Button]) -> u32 {
    let mut displays = HashSet::from([0]);
    // We are walking till duplicate, so just queue to hashset
    // Back buffer ones to come back to as we work breath first
    let mut pending_displays = vec![0];

    while let Some(display) = pending_displays.pop() {
        for button in buttons {
            // Once we overflow, this branch is done.
            if let Some(next_display) = button.checked_apply(display)
                && next_display <= 9999
            // If its a new display, otherwise duplicate
                && displays.insert(next_display)
            {
                pending_displays.push(next_display);
            }
        }
    }
    // We now have the set of all viable end goals
    displays.into_iter().sum()
}

fn part_a(question: Question) -> u32 {
    let input_file = get_question_data_line(ChallengeDay::Day5, question);
    let buttons: Vec<_> = input_file.split_whitespace().map(Button::from).collect();
    sum_distinct_displays(&buttons, 3)
}

fn part_b(question: Question) -> u32 {
    let input_file = get_question_data_line(ChallengeDay::Day5, question);
    let buttons: Vec<_> = input_file.split_whitespace().map(Button::from).collect();
    sum_distinct_combos_until_four_digit_overflow_stall(&buttons)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 4268);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 35332647);
    }

    #[test]
    fn test_button_from_str() {
        assert!(matches!(
            Button::from("[9]"),
            Button::AppendRight { number: 9 }
        ));
        assert!(matches!(
            Button::from("[*9]"),
            Button::Multiply { number: 9 }
        ));
        assert!(matches!(Button::from("[/2]"), Button::Divide { number: 2 }));
        assert!(matches!(
            Button::from("[1->9]"),
            Button::Replace { a: 1, b: 9 }
        ));
        assert!(matches!(Button::from("[oct]"), Button::ToOctal {}));
        assert!(matches!(Button::from("[bksp]"), Button::Backspace {}));
    }
}
