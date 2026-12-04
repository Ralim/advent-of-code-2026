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
const COLOUR_ORDER: &[u8] = b"roygbv";
const WILDCARD: u8 = b'?';

fn count_shortest_repeating_sequence_to_make_barcode(barcode: &[u8]) -> usize {
    // Find the shortest repeating sequence to make the barcode, any values generated longer that source are discarded.
    //Sequencemust begin at zero
    for last_char_index in 0..barcode.len() {
        let sequence = &barcode[0..=last_char_index];
        //Repeat sequence until >= barcode.len()
        let mut output = sequence.repeat((barcode.len() / sequence.len()) + 1);

        //Truncate to barcode len
        output.truncate(barcode.len());
        //compare char wise
        let mut valid = true;
        for (a, b) in output.iter().zip(barcode.iter()) {
            if a == &WILDCARD {
                continue;
            }
            if *a != *b {
                valid = false;
                break;
            }
        }
        if valid {
            return last_char_index + 1; // length of seq
        }
    }
    0
}
fn recursively_try_questions(barcode: &[u8]) -> usize {
    let Some(question_index) = barcode.iter().position(|&c| c == b'?') else {
        return count_shortest_repeating_sequence_to_make_barcode(barcode);
    };
    let mut new_barcode = barcode.to_vec();
    COLOUR_ORDER
        .iter()
        .map(|&colour| {
            new_barcode[question_index] = colour;
            recursively_try_questions(&new_barcode)
        })
        .min()
        .unwrap_or(barcode.len())
}

fn part_a(question: Question) -> u32 {
    let input_file = get_question_data_lines(ChallengeDay::Day4, question);
    let mut accumulator = 0;
    for line in input_file {
        // We have the barcode line, any ? can be replaced by any colour
        let shortest_seq = recursively_try_questions(line.as_bytes());
        println!("Shortest sequence: {} for {}", shortest_seq, line);
        accumulator += shortest_seq as u32;
    }
    accumulator
}

fn part_b(question: Question) -> usize {
    let input_file = get_question_data_lines(ChallengeDay::Day4, question);
    let one_line = input_file.into_iter().collect::<String>();
    // We have the barcode line, any ? can be replaced by any colour
    let shortest_seq = recursively_try_questions(one_line.as_bytes());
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
    fn test_recursively_try_questions_all_questions() {
        assert_eq!(recursively_try_questions(b"????"), 1);
    }

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 31);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 16);
    }
}
