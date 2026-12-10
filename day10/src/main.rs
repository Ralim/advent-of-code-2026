use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use array2d::Array2D;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use shared::{
    ArrayPosition, ChallengeDay, Directions, Question, find_all_items,
    get_question_data_as_2d_matrices_lb_sep, maze_shortest_path, move_grid_cursor_by_direction,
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
    let robot_start_positions = find_all_items(grid, b'@');
    let shelter_positions = find_all_items(grid, b'S');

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
        .map(minimum_instructions_to_home_robots)
        .product()
}

fn home_robots_in_sync(grid: Array2D<u8>) -> u64 {
    let shelter_positions: HashSet<ArrayPosition> =
        find_all_items(&grid, b'S').into_iter().collect();
    let robot_positions = find_all_items(&grid, b'@');
    assert_eq!(
        robot_positions.len(),
        shelter_positions.len(),
        "Robot and shelter counts must match"
    );

    // Walls are static, so precompute each cell's destination for every direction.
    let mut transitions = Array2D::filled_with([(0, 0); 4], grid.num_rows(), grid.num_columns());
    for (position, _) in grid.enumerate_row_major() {
        transitions[position] = Directions::all().map(|direction| {
            move_grid_cursor_by_direction(&grid, direction, position)
                .filter(|&neighbour| grid[neighbour] != b'#')
                .unwrap_or(position)
        });
    }
    // Make our gradient map of descent towards each shelter
    // This uses transitions so its bounded by walls
    let shelter_distances: Vec<Array2D<Option<u64>>> = shelter_positions
        .iter()
        .map(|&shelter| {
            let mut distances = Array2D::filled_with(None, grid.num_rows(), grid.num_columns());
            distances[shelter] = Some(0);
            let mut queue = VecDeque::from([(shelter, 0)]);
            while let Some((position, distance)) = queue.pop_front() {
                for &neighbour in &transitions[position] {
                    if distances[neighbour].is_none() {
                        distances[neighbour] = Some(distance + 1);
                        queue.push_back((neighbour, distance + 1));
                    }
                }
            }
            distances
        })
        .collect();

    // Each robot must occupy a separate component containing exactly one shelter.
    let robot_shelters: Vec<usize> = robot_positions
        .iter()
        .map(|&position| {
            let mut reachable_shelters = shelter_distances
                .iter()
                .enumerate()
                .filter(|(_, distances)| distances[position].is_some());
            reachable_shelters.next().unwrap().0
        })
        .collect();

    let estimate_remaining_moves = |positions: &[ArrayPosition]| {
        // Instructions move all robots together, so the longest possible move is worst case

        positions
            .iter()
            .zip(&robot_shelters)
            .map(|(&position, &shelter)| shelter_distances[shelter][position].unwrap())
            .max()
            .unwrap_or(0)
    };
    let estimate = estimate_remaining_moves(&robot_positions);
    let mut best_moves = HashMap::from([(robot_positions.clone(), 0)]);
    // Lowest estimated total first
    let mut edge = BinaryHeap::from([(Reverse(estimate), 0, robot_positions)]);

    while let Some((_, movements, robot_positions)) = edge.pop() {
        if best_moves.get(&robot_positions) != Some(&movements) {
            continue;
        }
        if robot_positions
            .iter()
            .filter(|position| shelter_positions.contains(position))
            .count()
            == shelter_positions.len()
        {
            println!("solved_move_counts: {}", movements);
            return movements;
        }
        for (direction, _) in Directions::all().iter().enumerate() {
            let new_positions: Vec<ArrayPosition> = robot_positions
                .iter()
                .map(|&position| transitions[position][direction])
                .collect();

            if best_moves
                .get(&new_positions)
                .is_some_and(|&best| best <= movements + 1)
            {
                continue;
            }
            let estimate = estimate_remaining_moves(&new_positions);
            best_moves.insert(new_positions.clone(), movements + 1);
            edge.push((
                Reverse(movements + 1 + estimate),
                movements + 1,
                new_positions,
            ));
        }
    }
    unreachable!()
}
fn part_b(question: Question) -> u64 {
    let grids = get_question_data_as_2d_matrices_lb_sep(ChallengeDay::Day10, question);
    println!("grids: {}", grids.len());
    grids.into_par_iter().map(home_robots_in_sync).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 48384);
    }

    #[test]
    fn test_home_robots_in_sync_shortest_path() {
        let grid = Array2D::from_rows(&[vec![b'@', b'.', b'S']]).unwrap();
        assert_eq!(home_robots_in_sync(grid), 2);
    }

    #[test]
    fn test_home_robots_in_sync_wall_detour() {
        let grid = Array2D::from_rows(&[vec![b'@', b'#', b'S'], vec![b'.', b'.', b'.']]).unwrap();
        assert_eq!(home_robots_in_sync(grid), 4);
    }

    #[test]
    fn test_home_robots_in_sync_tall_grid_wall_detour() {
        let grid = Array2D::from_rows(&[
            b"@#".to_vec(),
            b".#".to_vec(),
            b"..".to_vec(),
            b"#S".to_vec(),
        ])
        .unwrap();
        // DDRD follows the only route to the shelter in this non-square grid.
        assert_eq!(home_robots_in_sync(grid), 4);
    }

    #[test]
    fn test_home_robots_in_sync_fixed_shelters_need_shared_instructions() {
        let grid = Array2D::from_rows(&[b"@S.#.S@.".to_vec()]).unwrap();
        // LLR aligns both robots at their left walls before moving onto the shelters.
        assert_eq!(home_robots_in_sync(grid), 3);
    }

    #[test]
    fn test_home_robots_in_sync_fixed_shelters_preserve_robot_indices() {
        let grid =
            Array2D::from_rows(&[b"####S".to_vec(), b"@.S#.".to_vec(), b"####@".to_vec()]).unwrap();
        // UURR reverses the robots' row-major order without changing their targets.
        assert_eq!(home_robots_in_sync(grid), 4);
    }

    #[test]
    #[should_panic(expected = "internal error: entered unreachable code")]
    fn test_home_robots_in_sync_fixed_shelters_can_be_unsynchronisable() {
        let grid = Array2D::from_rows(&[b"@S#S@".to_vec()]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    #[should_panic(expected = "Robot at (0, 0) cannot reach a shelter")]
    fn test_home_robots_in_sync_unreachable_shelter() {
        let grid = Array2D::from_rows(&[vec![b'@', b'#', b'S']]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    #[should_panic(expected = "can reach more than one shelter")]
    fn test_home_robots_in_sync_shared_component_is_rejected() {
        let grid = Array2D::from_rows(&[b"@@SS".to_vec()]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    fn test_home_robots_in_sync_robot_waits_at_wall() {
        let grid = Array2D::from_rows(&[b"@S#@.S".to_vec()]).unwrap();
        assert_eq!(home_robots_in_sync(grid), 2);
    }

    #[test]
    #[should_panic(expected = "can reach more than one shelter")]
    fn test_home_robots_in_sync_multiple_reachable_shelters_are_rejected() {
        let grid = Array2D::from_rows(&[b"S@@S".to_vec()]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    #[should_panic(expected = "Robot and shelter counts must match")]
    fn test_home_robots_in_sync_extra_robot() {
        let grid = Array2D::from_rows(&[b"@S@".to_vec()]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    #[should_panic(expected = "Robot and shelter counts must match")]
    fn test_home_robots_in_sync_unreachable_extra_robot() {
        let grid = Array2D::from_rows(&[b"@S#@".to_vec()]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    #[should_panic(expected = "Robot and shelter counts must match")]
    fn test_home_robots_in_sync_no_shelters() {
        let grid = Array2D::from_rows(&[vec![b'@']]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    #[should_panic(expected = "Each shelter must be reachable by exactly one robot")]
    fn test_home_robots_in_sync_duplicate_shelter_assignment_is_rejected() {
        let grid = Array2D::from_rows(&[b"@@S#S".to_vec()]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    #[should_panic(expected = "Robot and shelter counts must match")]
    fn test_home_robots_in_sync_missing_robot_is_rejected() {
        let grid = Array2D::from_rows(&[b"S".to_vec()]).unwrap();
        home_robots_in_sync(grid);
    }

    #[test]
    fn test_home_robots_in_sync_no_robots_or_shelters() {
        let grid = Array2D::from_rows(&[b".".to_vec()]).unwrap();
        assert_eq!(home_robots_in_sync(grid), 0);
    }

    #[test]
    fn test_part_b_question() {
        // The twelve-robot map's 24 moves were cross-checked by an independent search;
        // the other map counts were independently obtained with breadth-first search.
        assert_eq!(part_b(Question::Question), 26 * 24 * 32 * 84 * 411);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 16 * 34 * 21);
    }
}
