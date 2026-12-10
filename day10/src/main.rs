use std::collections::{HashSet, VecDeque};

use array2d::Array2D;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use shared::{
    ChallengeDay, Directions, Question, find_all_items, get_question_data_as_2d_matrices_lb_sep,
    get_question_data_lines, hash_array, maze_shortest_path, move_grid_cursor_by_direction,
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
fn minimum_instructions_to_home_robots(grid: &Array2D<u8>) -> u64 {
    // Robot is an `@`. Shelter is an `S`
    let robot_start_positions = find_all_items(&grid, b'@');
    let shelter_positions = find_all_items(&grid, b'S');
    robot_start_positions
        .iter()
        .map(|robot| {
            let shortest_path = shelter_positions
                .iter()
                .filter_map(|shelter_pos| {
                    let path = maze_shortest_path(grid, *robot, *shelter_pos, b'#', |_| 1)?;
                    Some(path.len())
                })
                .min()
                .unwrap();
            println!("shortest_path: {shortest_path} for {robot:?}");
            (shortest_path - 1) as u64
        })
        .sum()
}
fn part_a(question: Question) -> u64 {
    let grids = get_question_data_as_2d_matrices_lb_sep(ChallengeDay::Day10, question);
    println!("grids: {}", grids.len());
    grids
        .iter()
        .map(|grid| minimum_instructions_to_home_robots(grid))
        .product()
}

fn home_robots_in_sync(grid: Array2D<u8>) -> u64 {
    // Need to find the smallest number of instructions to get all of the robots to the home position _in sync_.
    // A robot will not walk through a wall #, but they will set onto a shelter and back off.

    // We do this by keeping a hashset of states we have visited, and testing every command (up/down/left/right) at each possible state until we have all robots home

    let mut shelter_positions = HashSet::new();
    for pos in find_all_items(&grid, b'S') {
        shelter_positions.insert(pos);
    }
    let all_dirs = Directions::all();

    let mut visited_states: HashSet<u64> = HashSet::new(); // Stores Hash of where we have been ushing hash_array() to get hash
    let mut solved_move_counts: Vec<u64> = Vec::new();
    let mut back_buffer = VecDeque::new();
    back_buffer.push_back((0, grid));
    while !back_buffer.is_empty() {
        let (mut movements, grid) = back_buffer.pop_front().unwrap();

        let robot_positions = find_all_items(&grid, b'@');
        // Try and apply every command at each robot position
        let new_grids = all_dirs.iter().map(|dir| {
            let mut new_grid = grid.clone();
            for robot in &robot_positions {
                if let Some(new_pos) = move_grid_cursor_by_direction(&new_grid, *dir, *robot) {
                    // Check if that would place us on a #, if so no-movy
                    let new_spot = new_grid.get(new_pos.0, new_pos.1).unwrap();
                    if new_spot != &b'#' {
                        // Move bot
                        new_grid.set(new_pos.0, new_pos.1, b'@').unwrap();
                        // Restore what was there originally
                        if shelter_positions.contains(&robot) {
                            new_grid.set(robot.0, robot.1, b'S').unwrap();
                        } else {
                            new_grid.set(robot.0, robot.1, b'.').unwrap();
                        }
                    }
                }
            }
            new_grid
        });
        movements += 1;
        for new_grid in new_grids {
            let grid_hash = hash_array(&new_grid);
            if visited_states.contains(&grid_hash) {
                continue;
            }
            visited_states.insert(grid_hash);
            // Check if solved, if all robot positions for this grid are in the shelter, and none are ontop of each other
            // This means we have drawn a robot over all shelters
            let solved = shelter_positions
                .iter()
                .all(|pos| new_grid.get(pos.0, pos.1).unwrap() == &b'@');
            if solved {
                solved_move_counts.push(movements);
                continue;
            } else {
                back_buffer.push_back((movements, new_grid));
            }
        }
    }
    println!("solved_move_counts: {:?}", solved_move_counts);
    *solved_move_counts.iter().min().unwrap()
}
fn part_b(question: Question) -> u64 {
    let grids = get_question_data_as_2d_matrices_lb_sep(ChallengeDay::Day10, question);
    println!("grids: {}", grids.len());
    grids
        .into_par_iter()
        .map(|grid| home_robots_in_sync(grid))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 48384);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 16 * 34 * 21);
    }
}
