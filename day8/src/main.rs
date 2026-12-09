use shared::{ChallengeDay, DynamicCompressedBuffer, Question, get_question_data_lines};
fn main() {
    let t_a = std::thread::spawn(|| {
        let ans = part_a(Question::Question);
        println!("Part A:{ans}");
    });
    let t_b = std::thread::spawn(|| {
        let ans = part_b(Question::Question);
        println!("Part B:{ans}");
    });
    let t_bc = std::thread::spawn(|| {
        let ans = part_b_crimes(Question::Question);
        println!("Part B Crimes:{ans}");
    });
    t_a.join().unwrap();
    t_b.join().unwrap();
    t_bc.join().unwrap();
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
// Find the largest value of n before n starts after the output
//Computes triangle number sequence+start to find n step of triangle sequence
fn find_required_n(start: usize, target: usize) -> (usize, usize) {
    let mut n = 0;
    let mut output_size = start;
    loop {
        output_size += n;
        if output_size >= target {
            return (output_size, n);
        }
        n += 1;
    }
}
fn part_b_crimes(question: Question) -> String {
    let input_file = get_question_data_lines(ChallengeDay::Day8, question);
    let seed = input_file[0].split_once(':').unwrap().1;
    let seed = seed.trim();
    let start = input_file[1].split_once(':').unwrap().1;
    let mut start: usize = start.trim().parse().unwrap();
    let length = input_file[2].split_once(':').unwrap().1;
    let length: usize = length.trim().parse().unwrap();
    start += 100000000000000;
    // Run expansion until it is long enough to contain the password
    let required_length = start + length;
    let mut value = DynamicCompressedBuffer::default();
    //Inject seed
    for c in seed.as_bytes() {
        value.push_back(*c);
    }
    let mut iter = 1;
    while value.len() < required_length as usize {
        value = {
            let start = iter - 1;
            let end: usize = start + iter;
            let chars: Vec<u8> = (start..end).rev().map(|index| value.get(index)).collect();
            for c in chars {
                value.push_back(c);
            }
            value
        };
        if iter % 10_000 == 0 {
            println!("{iter} {}", value.len());
        }
        iter += 1;
    }
    let chars: Vec<u8> = ((start - 1)..(required_length - 1))
        .map(|index| value.get(index))
        .collect();
    String::from_utf8_lossy(&chars).to_string()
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
    let (final_size, target_n) = find_required_n(seed.len(), start + length);
    // println!("n {target_n:?}");
    // So an n of 14142135 is the last n before the password. 14142135 covers the password
    // So we need to calculate what pattern that gave us based on our original seed
    // Every run expands by the triangle number+ seed.len()
    //
    //  abc
    // abca
    // abcabc
    // abcabc bac b= 3rd_slot+3, a = 3rd_slot+2 c = 3rd_slot+1 therefore nth digit = slot+(slot-n)
    // on every run, we add the n digits starting at n, backwards. This means the pattern flips
    //run number 14142135 gives us a final size of final_size
    // That means that that run started at final_size-n

    // We need to backtrack these digits
    let start = start - 1; // Shift 0->1 based back
    let mut indices: Vec<usize> = (start..start + length).collect();

    // length of the current run of n digits
    let mut current_size = final_size;
    // what our current n is
    let mut n = target_n;

    let seed_indices = {
        while n >= 1 {
            // if n % 10_000 == 0 {
            //     println!("{n} {current_size}");
            // }
            let this_pass_start = current_size - n;
            // For each index, we need to shift it backwards
            for indicy in indices.iter_mut() {
                // In this chunk
                if *indicy >= this_pass_start {
                    let chunk_offset = *indicy - this_pass_start; // The output index we have stored is the pass start + the index in, where index in is the reversed pos in the prior chunk
                    let chunk_end_would_be = (2 * n) - 1; // end of the chunk if we didn't reverse would be at (2*n)-1
                    *indicy = chunk_end_would_be - (chunk_offset + 1); // This index maps back to where the end of the previous chunk would be, minus its reversed offset +1
                }
            }
            current_size = this_pass_start; // We have stepped back the virtual size
            n -= 1;
        }
        indices
    };
    // for each index left, find it in seed
    let seed_c: Vec<char> = seed.chars().collect();
    let password: String = seed_indices.into_iter().map(|i| seed_c[i]).collect();
    password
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
