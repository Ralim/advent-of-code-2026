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
fn distance_to_colour(current_spot: char, target_spot: char) -> usize {
    let cycle = "roygbvroygbv";
    let start = cycle.find(current_spot).unwrap() + 1;
    // Find next end after start

    let end = cycle[start..].find(target_spot).unwrap() + 1;
    end
}
fn part_a(question: Question) -> u32 {
    let instruction = &get_question_data_lines(ChallengeDay::Day2, question)[0];
    let mut current_spot = 'r';
    let mut distance = 0;
    for next_spot in instruction.chars() {
        let d: usize = distance_to_colour(current_spot, next_spot);
        distance += d as u32;
        current_spot = next_spot;
    }
    distance as u32
}

fn part_b(question: Question) -> usize {
    let instruction = &get_question_data_lines(ChallengeDay::Day2, question)[0];
    // Sort all chars by roygbv
    let index_lookup = ['r', 'o', 'y', 'g', 'b', 'v'];

    // Get the char counts
    let mut char_counts = instruction.chars().fold([0; 6], |mut acc, c| {
        let index = index_lookup.iter().position(|&ch| ch == c).unwrap();
        acc[index] += 1;
        acc
    });
    // Emit chars by worst case distance
    let mut output_instruction = String::new();
    {
        let mut current_spot = 'r';
        while char_counts.iter().any(|&c| c > 0) {
            let mut target_spot_costs: Vec<(&char, usize)> = index_lookup
                .iter()
                .map(|c| {
                    let char_counts_index = index_lookup.iter().position(|&ch| ch == *c).unwrap();
                    if char_counts[char_counts_index] > 0 {
                        (c, distance_to_colour(current_spot, *c))
                    } else {
                        (c, 0)
                    }
                })
                .collect();
            // Find the biggest cost
            target_spot_costs.sort_by_key(|&(_, cost)| cost);
            let (target_spot, cost) = target_spot_costs.pop().unwrap();
            println!(
                "At {current_spot} target_spot_costs {target_spot_costs:?} cost {target_spot} / {cost}",
            );
            current_spot = *target_spot;
            // Emit char_counts number of the char to the output instruction
            let char_counts_index = index_lookup
                .iter()
                .position(|&ch| ch == *target_spot)
                .unwrap();

            for _ in 0..char_counts[char_counts_index] {
                output_instruction.push(*target_spot);
            }
            char_counts[char_counts_index] = 0;
        }
    }
    println!("output_instruction: {output_instruction:?}");
    {
        let mut current_spot = 'r';
        let mut distance = 0;
        for next_spot in output_instruction.chars() {
            let d: usize = distance_to_colour(current_spot, next_spot);
            distance += d as u32;
            current_spot = next_spot;
        }
        distance as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 16);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 32);
    }
}
