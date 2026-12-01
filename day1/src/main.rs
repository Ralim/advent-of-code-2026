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

fn part_a(question: Question) -> u32 {
    let input_file = get_question_data_lines(ChallengeDay::Day1, question);
    let numbers: Vec<u32> = input_file.iter().map(|s| s.parse().unwrap()).collect();
    println!("Numbers: {:?}", numbers);

    // Find the three most commonly occuring numbers
    let mut counts = HashMap::new();
    for &num in &numbers {
        *counts.entry(num).or_insert(0) += 1;
    }
    println!("Counts: {:?}", counts);

    let mut occurance_counts = counts.values().cloned().collect::<Vec<_>>();
    occurance_counts.sort();
    occurance_counts.reverse();
    println!("occurance_counts: {:?}", occurance_counts);

    let top_three: Vec<_> = counts
        .iter()
        .filter(|(_k, v)| {
            occurance_counts[0] == **v || occurance_counts[1] == **v || occurance_counts[2] == **v
        })
        .collect();
    println!("Top three: {:?}", top_three);
    top_three[0].0 * top_three[1].0 * top_three[2].0
}

fn part_b(question: Question) -> u32 {
    let input_file = get_question_data_lines(ChallengeDay::Day1, question);
    let numbers: Vec<u32> = input_file.iter().map(|s| s.parse().unwrap()).collect();
    println!("Numbers: {:?}", numbers);

    // Find the three most commonly occuring numbers
    let mut counts = HashMap::new();
    for &num in &numbers {
        *counts.entry(num).or_insert(0) += 1;
    }
    println!("Counts: {:?}", counts);

    let mut occurance_counts = counts.values().cloned().collect::<Vec<_>>();
    occurance_counts.sort();
    println!("occurance_counts: {:?}", occurance_counts);

    let top_three: Vec<_> = counts
        .iter()
        .filter(|(_k, v)| {
            occurance_counts[0] == **v || occurance_counts[1] == **v || occurance_counts[2] == **v
        })
        .collect();
    println!("Bottom three: {:?}", top_three);
    top_three[0].0 * top_three[1].0 * top_three[2].0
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
