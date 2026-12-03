use array2d::Array2D;
use shared::{
    ChallengeDay, Point, Question, array_safe_check_is_isize, get_question_data_to_grid,
    point_is_positive_quadrant, rotate_line_90_degrees_clockwise,
};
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
    let start_file = get_question_data_to_grid(ChallengeDay::Day3, question);
    let max_square_size = start_file.row_len().min(start_file.column_len());
    // We want to find all possible squares
    find_all_grid_aligned_tree_squares(&start_file, max_square_size)
}

fn find_all_grid_aligned_tree_squares(input_file: &Array2D<u8>, max_square_size: usize) -> u32 {
    let mut square_count = 0;
    const TREE: u8 = b'#';
    for square_size in 1..=max_square_size {
        // Wall all offsets
        for offset_x in 0..(input_file.row_len() - square_size) {
            for offset_y in 0..(input_file.column_len() - square_size) {
                // We have a square starting at (offset_x, offset_y)
                // Check if all four corners are a '#'
                if input_file.get(offset_x, offset_y).unwrap() != &TREE
                    || input_file.get(offset_x + square_size, offset_y).unwrap() != &TREE
                    || input_file.get(offset_x, offset_y + square_size).unwrap() != &TREE
                    || input_file
                        .get(offset_x + square_size, offset_y + square_size)
                        .unwrap()
                        != &TREE
                {
                    continue;
                }

                // We have a square starting at (offset_x, offset_y)
                // println!(
                //     "Square of size {} starting at ({}, {})",
                //     square_size, offset_x, offset_y
                // );
                square_count += 1;
            }
        }
    }
    square_count
}

fn part_b(question: Question) -> u32 {
    let start_file = get_question_data_to_grid(ChallengeDay::Day3, question);
    // We want to find all possible squares
    find_all_possible_right_angled_squares(&start_file).len() as u32
}

fn find_all_possible_right_angled_squares(grid: &Array2D<u8>) -> Vec<[Point; 4]> {
    let _rows = grid.num_rows() as isize;
    let _cols = grid.num_columns() as isize;
    const TREE: u8 = b'#';

    // Find all tree positions as possible starting points
    let mut trees: Vec<(isize, isize)> = Vec::new();
    for r in 0..grid.num_rows() {
        for c in 0..grid.num_columns() {
            if grid[(r, c)] == TREE {
                trees.push((r as isize, c as isize));
            }
        }
    }

    let mut squares = Vec::new();

    // For every two pairs of starting tree's, compute the matching corner 3 and four and then see if those tree's exist
    for &p1 in &trees {
        for &p2 in &trees {
            if p1 == p2 {
                continue;
            }
            let (p3, p4) = rotate_line_90_degrees_clockwise((p1, p2));
            if !point_is_positive_quadrant(&p3) {
                continue;
            }
            if !point_is_positive_quadrant(&p4) {
                continue;
            }
            // If p1 is the top left corner, continue
            // Otherwise skip so we dont count squares 4 times
            if !(p1 < p2 && p1 < p3 && p1 < p4) {
                continue;
            }
            if array_safe_check_is_isize(grid, TREE, p3.0, p3.1)
                && array_safe_check_is_isize(grid, TREE, p4.0, p4.1)
            {
                squares.push([(p1.0, p1.1), (p2.0, p2.1), (p3.0, p3.1), (p4.0, p4.1)]);
            }
        }
    }

    squares
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 91); // Was tested at 30, but later sample
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 196);
    }
}
