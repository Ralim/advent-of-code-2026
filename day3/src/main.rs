use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
};

use array2d::Array2D;
use shared::{
    ChallengeDay, Question, get_question_data_lines, get_question_data_to_grid, print_array,
    rotate_array,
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
    let mut input_file = start_file.clone();
    let mut res = 0;

    let rotations = rotations_to_cycle(start_file.row_len(), start_file.column_len());
    let mut found_squares: HashSet<(usize, usize, usize, usize)> = HashSet::new();
    for rotation in 0..rotations {
        print_array(&input_file);
        res += fun_name(&input_file, max_square_size, &mut found_squares);
        rotate_around_center(&mut input_file);
    }
    res
}
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

fn lcm(a: usize, b: usize) -> usize {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b)) * b
    }
}

/// Returns the number of 1-step ring rotations required for an R x C grid
/// to return to its original configuration.
pub fn rotations_to_cycle(rows: usize, cols: usize) -> usize {
    let layers = rows.min(cols) / 2;
    if layers == 0 {
        // 0xN, Nx0, 1xN, or Nx1 grids do not rotate
        return 1;
    }

    let mut total_rotations = 1;

    for layer in 0..layers {
        let h = rows - 2 * layer;
        let w = cols - 2 * layer;

        let ring_len = if h == 1 || w == 1 {
            h.max(w)
        } else {
            2 * (h + w) - 4
        };

        total_rotations = lcm(total_rotations, ring_len);
    }

    total_rotations
}
pub fn rotate_around_center<T: Clone>(grid: &mut Array2D<T>) {
    let rows = grid.num_rows();
    let cols = grid.num_columns();
    let layers = rows.min(cols) / 2;

    for layer in 0..layers {
        let top = layer;
        let bottom = rows - 1 - layer;
        let left = layer;
        let right = cols - 1 - layer;

        // Save the top-left corner of the current ring before overwriting
        let temp = grid[(top, left)].clone();

        // 1. Shift top row left
        for c in left..right {
            grid[(top, c)] = grid[(top, c + 1)].clone();
        }

        // 2. Shift right column up
        for r in top..bottom {
            grid[(r, right)] = grid[(r + 1, right)].clone();
        }

        // 3. Shift bottom row right
        for c in (left + 1..=right).rev() {
            grid[(bottom, c)] = grid[(bottom, c - 1)].clone();
        }

        // 4. Shift left column down
        for r in (top + 2..=bottom).rev() {
            grid[(r, left)] = grid[(r - 1, left)].clone();
        }

        // Place the saved top-left value into (top + 1, left)
        grid[(top + 1, left)] = temp;
    }
}
fn hash_array(grid: &Array2D<u8>) -> usize {
    let mut s = DefaultHasher::new();
    grid.hash(&mut s);
    s.finish() as usize
}
fn fun_name(
    input_file: &Array2D<u8>,
    max_square_size: usize,
    found_squares: &mut HashSet<(usize, usize, usize, usize)>,
) -> u32 {
    let mut square_count = 0;
    const TREE: u8 = b'#';
    let array_hash = hash_array(input_file);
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
                if found_squares.contains(&(offset_x, offset_y, square_size, array_hash)) {
                    continue;
                } else {
                    found_squares.insert((offset_x, offset_y, square_size, array_hash));
                }
                // We have a square starting at (offset_x, offset_y)
                println!(
                    "Square of size {} starting at ({}, {})",
                    square_size, offset_x, offset_y
                );
                square_count += 1;
            }
        }
    }
    square_count
}

fn part_b(question: Question) -> usize {
    let input_file = get_question_data_to_grid(ChallengeDay::Day3, question);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 6);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 196);
    }
}
