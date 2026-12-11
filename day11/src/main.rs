use std::collections::HashSet;

use shared::{ChallengeDay, Question, get_question_data_lines};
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
#[derive(Debug, PartialEq, Eq)]
enum Action {
    Add(i64),
    LessAcc(i64),
}
#[derive(Debug, PartialEq, Eq)]
enum Condition {
    GreaterThan(i64),
    LessThan(i64),
    True,
}
#[derive(Debug, PartialEq, Eq)]
struct Instruction {
    action: Action,
    condition: Condition,
}
impl Instruction {
    fn matches_condition(&self, val: i64) -> bool {
        match &self.condition {
            Condition::GreaterThan(x) => val > *x,
            Condition::LessThan(x) => val < *x,
            Condition::True => true,
        }
    }
    pub fn apply(&self, acc: i64) -> i64 {
        if self.matches_condition(acc) {
            match self.action {
                Action::Add(x) => acc + x,
                Action::LessAcc(x) => x - acc,
            }
        } else {
            acc
        }
    }

    fn reverse_apply(&self, state: i64) -> [Option<i64>; 2] {
        let mut out = [None, None];
        let mut idx = 0;
        let if_applied = match self.action {
            // state = acc + x  =>  acc = state - x
            Action::Add(x) => state.checked_sub(x),
            // state = x - acc  =>  acc = x - state
            Action::LessAcc(x) => x.checked_sub(state),
        };

        // println!("State {state} ->{self:?} ->  {if_applied}");
        // Reversing the conditional.
        // So if the given state would have been applied, we know it would have been if_applied
        // Would that have passed the condition?
        if let Some(acc) = if_applied {
            if self.matches_condition(acc) {
                out[idx] = Some(acc);
                idx += 1;
            }
        }

        // OR  condition did not hold, so `acc` passed through unchanged as `state`
        if !self.matches_condition(state) && out[..idx].iter().all(|&prev| prev != Some(state)) {
            out[idx] = Some(state);
        }
        out
    }
}
impl From<String> for Instruction {
    fn from(s: String) -> Self {
        /*
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        */
        let chunks = s.split(' ').collect::<Vec<_>>();
        let action = match (chunks.get(2), chunks.get(4)) {
            (Some(&"acc"), Some(y)) => Action::Add(y.parse::<i64>().unwrap()),
            (Some(x), Some(&"acc")) => Action::LessAcc(x.parse::<i64>().unwrap()),
            _ => unreachable!(),
        };
        let condition = match (chunks.get(7), chunks.get(8)) {
            (Some(&"<"), Some(y)) => Condition::LessThan(y.parse::<i64>().unwrap()),
            (Some(&">"), Some(y)) => Condition::GreaterThan(y.parse::<i64>().unwrap()),
            (None, None) => Condition::True,
            _ => unreachable!(),
        };

        Instruction { action, condition }
    }
}

fn part_b(question: Question) -> usize {
    let input_file = get_question_data_lines(ChallengeDay::Day11, question);
    let instructions: Vec<Instruction> = input_file.into_iter().map(|s| s.into()).collect();
    let instruction_count = instructions.len();

    // Have to walk it backwards down every instruction to find all the ones that can produce 2026
    // Store only reachable signed states, not a dense set spanning the i64 range.
    let mut current_state = HashSet::from([2026]);
    let mut alt_set = HashSet::new();
    for (i, instruction) in instructions.iter().rev().enumerate() {
        println!("{i}/{instruction_count}");
        // For every state in current_state, apply the instruction in reverse to get all possible prior states

        for state in current_state.drain() {
            for value in instruction.reverse_apply(state).into_iter().flatten() {
                alt_set.insert(value);
            }
        }
        (current_state, alt_set) = (alt_set, current_state);
    }
    current_state.len()
}

fn run_computer(mut acc: i64, instructions: Vec<Instruction>) -> i64 {
    for instruction in instructions.into_iter() {
        // println!("Acc {acc} -> {instruction:?}");
        acc = instruction.apply(acc);
    }
    acc
}
fn part_a(question: Question) -> i64 {
    let input_file = get_question_data_lines(ChallengeDay::Day11, question);
    let instructions: Vec<Instruction> = input_file.into_iter().map(|s| s.into()).collect();
    run_computer(2026, instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 3545);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 40);
    }
}
