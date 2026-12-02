use std::collections::HashMap;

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

fn part_a(question: Question) -> u64 {
    let input_file = get_question_data_lines(ChallengeDay::Day1, question);
    let mut counts: HashMap<u32, usize> = HashMap::with_capacity(input_file.len());
    for line in &input_file {
        let num: u32 = line.parse().expect("Invalid number in input");
        *counts.entry(num).or_insert(0) += 1;
    }
    println!("Counts: {:?}", counts);
    let mut entries: Vec<(u32, usize)> = counts.into_iter().collect();
    assert!(entries.len() >= 3, "Need at least 3 distinct numbers");
    println!("occurance_counts: {:?}", entries);

    // Find top 3 in sort
    entries.select_nth_unstable_by(2, |a, b| b.1.cmp(&a.1));

    entries[..3]
        .iter()
        .map(|&(num, _count)| num as u64)
        .product()
}

fn part_b(question: Question) -> u64 {
    let input_file = get_question_data_lines(ChallengeDay::Day1, question);
    let mut counts: HashMap<u32, usize> = HashMap::with_capacity(input_file.len());
    for line in &input_file {
        let num: u32 = line.parse().expect("Invalid number in input");
        *counts.entry(num).or_insert(0) += 1;
    }
    println!("Counts: {:?}", counts);
    let mut entries: Vec<(u32, usize)> = counts.into_iter().collect();
    assert!(entries.len() >= 3, "Need at least 3 distinct numbers");
    println!("occurance_counts: {:?}", entries);

    // Find top 3 in sort
    entries.select_nth_unstable_by(2, |a, b| a.1.cmp(&b.1));

    entries[..3]
        .iter()
        .map(|&(num, _count)| num as u64)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 186276);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 193050);
    }
}
