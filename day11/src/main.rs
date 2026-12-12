use std::collections::BTreeSet;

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

    // Reverse apply to a whole range at once; to avoid expanding<->contracting ranges
    // Returns up to two ranges, since an instruction can split
    // So provide in th range of possibilities and then it can be sliced into two based on the condition
    fn reverse_apply_ranged(&self, (start, end): (i64, i64)) -> [Option<(i64, i64)>; 2] {
        let (start, end) = (start, end);

        let (min, max) = (i64::MIN, i64::MAX);

        let intersect = |(start, end): (i64, i64), (lower, upper): (i64, i64)| {
            let (start, end) = (start.max(lower).max(min), end.min(upper).min(max));
            (start <= end).then_some((start, end))
        };

        // For start and end, calculate the inverse; since the range moves at once (linear)
        let inverse = match self.action {
            Action::Add(x) => (start - x, end - x),
            Action::LessAcc(x) => (x - end, x - start),
        };

        // based on condition; we then have to selected either the new inverse as is (always runs)
        // Or we have to take the new range and the slice it based on the condition value which will make one chunk of the range unaffected and one chunk affected
        let (condition, unchanged) = match self.condition {
            Condition::LessThan(x) => (
                // The inverse only applies to min -> x-1. At x it flips
                (min, x - 1),
                // From x -> max; we do nada and leave this section unchanged
                intersect((start, end), (x, max)),
            ),
            Condition::GreaterThan(x) => (
                // Greater than, so for x+1 -> max we want to apply the inverse
                (x + 1, max),
                // From min -> x we do nada and leave this section unchanged
                intersect((start, end), (min, x)),
            ),
            // Always apply the change
            Condition::True => ((min, max), None),
        };

        [intersect(inverse, condition), unchanged]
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
/// Ripped from https://github.com/ryanq/ranged_set
#[derive(Debug, Default)]
struct RangeCollapser {
    storage: BTreeSet<(i64, i64)>,
}

impl RangeCollapser {
    // Insert a single value
    fn insert(&mut self, value: i64) -> bool {
        let mut start = value;
        let mut end = value;
        if let Some(&(previous_start, previous_end)) =
            self.storage.range(..=(value, i64::MAX)).next_back()
        {
            if value <= previous_end {
                return false;
            }
            if previous_end.checked_add(1) == Some(value) {
                self.storage.remove(&(previous_start, previous_end));
                start = previous_start;
            }
        }
        if let Some(&(next_start, next_end)) = self.storage.range((value, i64::MIN)..).next()
            && value.checked_add(1) == Some(next_start)
        {
            self.storage.remove(&(next_start, next_end));
            end = next_end;
        }
        self.storage.insert((start, end));
        true
    }
    // Insert a whole range
    fn insert_range(&mut self, (mut start, mut end): (i64, i64)) {
        if let Some(&(previous_start, previous_end)) =
            self.storage.range(..=(start, i64::MAX)).next_back()
            && previous_end.saturating_add(1) >= start
        {
            self.storage.remove(&(previous_start, previous_end));
            start = previous_start;
            end = end.max(previous_end);
        }
        while let Some(&(next_start, next_end)) = self.storage.range((start, i64::MIN)..).next()
            && next_start <= end.saturating_add(1)
        {
            self.storage.remove(&(next_start, next_end));
            end = end.max(next_end);
        }
        self.storage.insert((start, end));
    }

    /// Returns the number of distinct values, not the number of stored ranges.
    fn len(&self) -> u128 {
        self.storage
            .iter()
            .map(|&(start, end)| (i128::from(end) - i128::from(start) + 1) as u128)
            .sum()
    }

    // Yield all ranges
    fn drain(&mut self) -> impl Iterator<Item = (i64, i64)> + use<> {
        std::mem::take(&mut self.storage).into_iter()
    }
}

impl FromIterator<i64> for RangeCollapser {
    fn from_iter<T: IntoIterator<Item = i64>>(values: T) -> Self {
        let mut set = Self::default();
        for value in values {
            set.insert(value);
        }
        set
    }
}

fn part_b(question: Question) -> usize {
    let input_file = get_question_data_lines(ChallengeDay::Day11, question);
    let instructions: Vec<Instruction> = input_file.into_iter().map(|s| s.into()).collect();
    let instruction_count = instructions.len();

    // Have to walk it backwards down every instruction to find all the ones that can produce 2026
    // Store only reachable signed states, not a dense set spanning the i64 range.

    let mut current_state = RangeCollapser::from_iter([2026]);
    let mut alt_set = RangeCollapser::default();
    for (i, instruction) in instructions.iter().rev().enumerate() {
        println!("{i}/{instruction_count}");
        // Reverse whole ranges without enumerating their individual values.

        for state in current_state.drain() {
            for value in instruction
                .reverse_apply_ranged(state)
                .into_iter()
                .flatten()
            {
                alt_set.insert_range(value);
            }
        }
        (current_state, alt_set) = (alt_set, current_state);
    }
    current_state.len() as usize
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
    fn test_part_a_question2_sample() {
        assert_eq!(part_a(Question::Sample), 3545);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 40);
    }
}
