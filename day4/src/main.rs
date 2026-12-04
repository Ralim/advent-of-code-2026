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
const WILDCARD: u8 = b'?';
fn count_shortest_repeating_sequence_to_make_barcode(barcode: &[u8]) -> usize {
    let mut pattern = Vec::with_capacity(barcode.len());
    for split_point in 1..=barcode.len() {
        //Take the first chunk to pattern match
        pattern.clear();
        pattern.extend_from_slice(&barcode[..split_point]);

        let consistent = barcode.chunks(split_point).all(|chunk| {
            chunk.iter().zip(pattern.iter_mut()).all(|(&c, slot)| {
                if c == WILDCARD {
                    true
                } else if *slot == WILDCARD {
                    //The slot we are checking is a wildcard, but the char is not.
                    // So we need to fix this wildcard to this char (as its the first matcher we see)
                    *slot = c;
                    true
                } else {
                    *slot == c
                }
            })
        });
        if consistent {
            return split_point;
        }
    }
    barcode.len()
}

fn part_a(question: Question) -> u32 {
    let input_file = get_question_data_lines(ChallengeDay::Day4, question);
    let mut accumulator = 0;
    for line in input_file {
        // We have the barcode line, any ? can be replaced by any colour
        let shortest_seq = count_shortest_repeating_sequence_to_make_barcode(line.as_bytes());
        println!("Shortest sequence: {} for {}", shortest_seq, line);
        accumulator += shortest_seq as u32;
    }
    accumulator
}

fn part_b(question: Question) -> usize {
    let input_file = get_question_data_lines(ChallengeDay::Day4, question);
    let one_line = input_file.into_iter().collect::<String>();
    // We have the barcode line, any ? can be replaced by any colour
    let shortest_seq = count_shortest_repeating_sequence_to_make_barcode(one_line.as_bytes());
    println!("Shortest sequence: {} for {}", shortest_seq, one_line);
    shortest_seq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_shortest_repeating_sequence_to_make_barcode() {
        assert_eq!(
            count_shortest_repeating_sequence_to_make_barcode(b"rgbrgbrgbr"),
            3
        );
    }

    #[test]
    fn test_count_shortest_repeating_sequence_to_make_barcode_all_questions() {
        assert_eq!(
            count_shortest_repeating_sequence_to_make_barcode(b"????"),
            1
        );
    }
    #[test]
    fn test_count_shortest_repeating_sequence_to_make_barcode2() {
        assert_eq!(
            count_shortest_repeating_sequence_to_make_barcode(b"o??v???y"),
            5
        );
    }
    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 16);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 29);
    }
}
