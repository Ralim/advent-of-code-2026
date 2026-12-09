use array2d::Array2D;
use shared::{ChallengeDay, Question, get_question_data_to_grid};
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
type CellPosition = (i32, i32);
fn is_cell_connectable(
    grid: &Array2D<u8>,
    checking: CellPosition,
    target_position: CellPosition,
) -> Option<bool> {
    let target = grid.get(target_position.0 as usize, target_position.1 as usize);
    let offset = (
        checking.0 - target_position.0,
        checking.1 - target_position.1,
    );
    Some(match target {
        Some(b'.') => return None,
        Some(b'#') | None => false,
        Some(b'-') => matches!(offset, (0, -1) | (0, 1)),
        Some(b'|') => matches!(offset, (-1, 0) | (1, 0)),
        Some(b'F') => matches!(offset, (1, 0) | (0, 1)),
        Some(b'7') => matches!(offset, (1, 0) | (0, -1)),
        Some(b'L') => matches!(offset, (-1, 0) | (0, 1)),
        Some(b'J') => matches!(offset, (-1, 0) | (0, -1)),
        _ => unreachable!("Invalid pipe cell at {target_position:?}: {target:?}"),
    })
}
fn time_to_print(v: u8) -> usize {
    match v {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        b'.' => 0, // Not printed
        b'#' => 0, // Not printed
        _ => unreachable!(),
    }
}
// Directions are above, below, left, right.
const NEIGHBOUR_OFFSETS: [CellPosition; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const PIPE_CONNECTIONS: [(u8, [bool; 4]); 6] = [
    (b'-', [false, false, true, true]),
    (b'F', [false, true, false, true]),
    (b'7', [false, true, true, false]),
    (b'L', [true, false, false, true]),
    (b'J', [true, false, true, false]),
    (b'|', [true, true, false, false]),
];

fn get_possible_values(grid: &Array2D<u8>, position: CellPosition) -> impl Iterator<Item = u8> {
    let connectable = NEIGHBOUR_OFFSETS.map(|offset| {
        is_cell_connectable(
            grid,
            position,
            (position.0 + offset.0, position.1 + offset.1),
        )
    });
    get_matching_pipes(connectable)
}

fn get_matching_pipes(connectable: [Option<bool>; 4]) -> impl Iterator<Item = u8> {
    PIPE_CONNECTIONS
        .into_iter()
        .filter(move |(_, connections)| {
            // Unknown neighbours impose no constraint.
            connectable
                .iter()
                .zip(connections)
                .all(|(known, connection)| known.is_none_or(|value| value == *connection))
        })
        .map(|(pipe, _)| pipe)
}

fn infer_pipe(connectable: [Option<bool>; 4]) -> Option<u8> {
    let mut candidates = get_matching_pipes(connectable);
    let pipe = candidates
        .next()
        .unwrap_or_else(|| panic!("No pipe matches neighbour connections {connectable:?}"));
    if candidates.next().is_some() {
        None
    } else {
        Some(pipe)
    }
}

fn part_a(question: Question) -> usize {
    let mut grid = get_question_data_to_grid(ChallengeDay::Day9, question);
    first_pass_solve(&mut grid);
    grid.enumerate_row_major()
        .map(|((row, col), v)| (1 + row + 1000 * col) * time_to_print(*v))
        .sum()
}

fn first_pass_solve(grid: &mut Array2D<u8>) {
    // We have a grid of characters representing a map, where every cell in the map only connects to two others.
    // Pre-fill corners
    grid.set(0, 0, b'F').unwrap();
    grid.set(0, grid.num_columns() - 1, b'7').unwrap();
    grid.set(grid.num_rows() - 1, 0, b'L').unwrap();
    grid.set(grid.num_rows() - 1, grid.num_columns() - 1, b'J')
        .unwrap();
    let mut items_changed = true;
    while items_changed {
        items_changed = false;
        // Any place can only connect to two others.
        // walk the grid in order and update those we can
        for row in 0..grid.num_rows() {
            for col in 0..grid.num_columns() {
                let position = (row as i32, col as i32);
                if grid.get(row, col) == Some(&b'.') {
                    // Cell is unknown and could be a possible item
                    let above = is_cell_connectable(grid, position, (row as i32 - 1, col as i32));
                    let below = is_cell_connectable(grid, position, (row as i32 + 1, col as i32));
                    let left = is_cell_connectable(grid, position, (row as i32, col as i32 - 1));
                    let right = is_cell_connectable(grid, position, (row as i32, col as i32 + 1));
                    if let Some(new_value) = infer_pipe([above, below, left, right]) {
                        items_changed = true;
                        grid.set(row, col, new_value).unwrap();
                    }
                }
            }
        }
    }
}

fn part_b(question: Question) -> usize {
    let mut grid = get_question_data_to_grid(ChallengeDay::Day9, question);
    first_pass_solve(&mut grid);
    if !solve_remaining(&mut grid) {
        unreachable!("");
    }

    grid.enumerate_row_major()
        .map(|((row, col), v)| (1 + row + 1000 * col) * time_to_print(*v))
        .sum()
}

fn solve_remaining(grid: &mut Array2D<u8>) -> bool {
    let circuit_positions = grid
        .elements_row_major_iter()
        .filter(|&&cell| cell != b'#')
        .count();

    // Find the next `.` to hunt down
    let next_position = grid
        .enumerate_row_major()
        .find_map(|(position, &cell)| (cell == b'.').then_some(position));

    if next_position.is_none() {
        // We are either done or fucked
        return grid
            .enumerate_row_major()
            .find(|(_, cell)| **cell != b'#')
            .is_some_and(|(position, _)| complete_so_far(grid, position, circuit_positions));
    }
    let position = next_position.unwrap();

    let candidates: Vec<_> =
        get_possible_values(grid, (position.0 as i32, position.1 as i32)).collect();

    for tile in candidates {
        grid.set(position.0, position.1, tile).unwrap();
        // Have we blocked ourselves (early check)
        if complete_so_far(grid, position, circuit_positions) {
            // Recurse DFS
            if solve_remaining(grid) {
                return true;
            }
        }
        // Put back if not solvable
        grid.set(position.0, position.1, b'.').unwrap();
    }
    false
}

fn complete_so_far(grid: &Array2D<u8>, start: (usize, usize), non_obsitcle_spots: usize) -> bool {
    let start = (start.0 as i32, start.1 as i32);
    let mut current = start;
    //Prevent loop; keep n-1
    let mut previous = None;
    for visited_count in 1..=non_obsitcle_spots {
        let &cell = grid.get(current.0 as usize, current.1 as usize).unwrap();
        // Not yet done
        if cell == b'.' {
            return true;
        }
        // Find connection for the current cell
        let connections = PIPE_CONNECTIONS
            .iter()
            .find(|(sym, _)| *sym == cell)
            .map(|(_, c)| c)
            .unwrap();

        let mut next_spot = None;
        for (offset, &connected) in NEIGHBOUR_OFFSETS.iter().zip(connections) {
            let check_tile = (current.0 + offset.0, current.1 + offset.1);
            if connected {
                // We should connect to it but its not connectable. Like `-F`
                if is_cell_connectable(grid, current, check_tile) == Some(false) {
                    return false;
                }
                if Some(check_tile) != previous {
                    next_spot = Some(check_tile);
                }
            }
        }

        if let Some(neighbour) = next_spot {
            if neighbour == start {
                // A closed loop is valid only if it contains every non-obstacle cell.
                return visited_count == non_obsitcle_spots;
            }
            previous = Some(current);
            current = neighbour;
        } else {
            // No new steps found
            return false;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 290521);
    }

    #[test]
    fn test_part_a_question1_alt_sample() {
        assert_eq!(part_a(Question::AltSample), 1853455);
    }
    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 662985);
    }
    #[test]
    fn test_part_b_question2_altsample() {
        assert_eq!(part_b(Question::AltSample), 2663193);
    }
}
