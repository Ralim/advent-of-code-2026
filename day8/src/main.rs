use compressed_collections::{Deque, Stack};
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
fn run_expansion(mut value: String, n: usize) -> String {
    //On each step N (starting with N=1), find the N letters that start from the Nth letter in the string,
    // and copy those letters in the reverse order to the end of the string.
    //
    // So, step 1 would use just the first letter of the string,
    // step 2 would use the 2 letters starting with the 2nd letter in the string,
    // step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.

    let start = n - 1; // zero based
    let end: usize = start + n;
    // Append chunk reversed
    value.push_str(&value[start..end].chars().rev().collect::<String>());

    value
}
fn part_a(question: Question) -> String {
    let input_file = get_question_data_lines(ChallengeDay::Day8, question);
    let seed = input_file[0].split_once(':').unwrap().1;
    let seed = seed.trim();
    let start = input_file[1].split_once(':').unwrap().1;
    let start: usize = start.trim().parse().unwrap();
    let length = input_file[2].split_once(':').unwrap().1;
    let length: usize = length.trim().parse().unwrap();

    // Run expansion until it is long enough to contain the password
    let required_length = start + length;
    let mut value = seed.to_string();
    let mut iter = 1;
    while value.len() < required_length as usize {
        value = run_expansion(value, iter);
        iter += 1;
    }
    value[(start - 1)..(required_length - 1)].to_owned()
}

fn run_expansion_comp(mut value: String, n: usize) -> String {
    //On each step N (starting with N=1), find the N letters that start from the Nth letter in the string,
    // and copy those letters in the reverse order to the end of the string.
    //
    // So, step 1 would use just the first letter of the string,
    // step 2 would use the 2 letters starting with the 2nd letter in the string,
    // step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.

    let start = n - 1; // zero based
    let end: usize = start + n;
    // Append chunk reversed
    value.push_str(&value[start..end].chars().rev().collect::<String>());

    value
}
fn part_b(question: Question) -> String {
    let input_file = get_question_data_lines(ChallengeDay::Day8, question);
    let seed = input_file[0].split_once(':').unwrap().1;
    let seed = seed.trim();
    let start = input_file[1].split_once(':').unwrap().1;
    let mut start: usize = start.trim().parse().unwrap();
    start += 100000000000000;
    let length = input_file[2].split_once(':').unwrap().1;
    let length: usize = length.trim().parse().unwrap();

    // Run expansion until it is long enough to contain the password
    let mut compressed_stack: Deque<u8> = Deque::new();
    for n in seed.as_bytes() {
        compressed_stack.push_back(*n);
    }

    let required_length = start + length;
    let mut iter = 1;
    let mut queue_length = seed.len();

    while queue_length < required_length as usize {
        // Collect the first "iter" bytes

        let sequence: Vec<u8> = {
            let mut seq = Vec::new();
            for _ in 0..iter {
                seq.push(compressed_stack.pop_front().unwrap());
            }
            seq
        };
        // println!("sequence: {sequence:?}");
        for n in sequence.iter().rev() {
            compressed_stack.push_back(*n);
            queue_length += 1;
        }

        for n in &sequence[1..] {
            compressed_stack.push_front(*n);
        }
        queue_length -= 1;
        iter += 1;
        let prog = (queue_length as f64 / required_length as f64) * 100.0;
        println!("iter {iter} - {queue_length} - {prog}%");
    }
    // the queue starts at iter
    let offset = start - iter;
    //Discard the offset bytes
    for _ in 0..offset {
        compressed_stack.pop_front();
    }
    // Take next len bytes
    let result: Vec<u8> = compressed_stack.into_iter().take(length).collect();
    String::from_utf8(result).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), "dceacbed");
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), "edebcaac");
    }
}
