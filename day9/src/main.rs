use array2d::Array2D;
use shared::{ChallengeDay, Question, get_question_data_lines, get_question_data_to_grid};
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
fn infer_pipe(connectable: [Option<bool>; 4]) -> Option<u8> {
    // Directions are above, below, left, right. Unknown neighbours impose no constraint.
    const PIPE_CONNECTIONS: [(u8, [bool; 4]); 6] = [
        (b'-', [false, false, true, true]),
        (b'F', [false, true, false, true]),
        (b'7', [false, true, true, false]),
        (b'L', [true, false, false, true]),
        (b'J', [true, false, true, false]),
        (b'|', [true, true, false, false]),
    ];
    let mut candidates = PIPE_CONNECTIONS.into_iter().filter(|(_, connections)| {
        connectable
            .iter()
            .zip(connections)
            .all(|(known, connection)| known.is_none_or(|value| value == *connection))
    });
    let (pipe, _) = candidates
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
                    let above = is_cell_connectable(&*grid, position, (row as i32 - 1, col as i32));
                    let below = is_cell_connectable(&*grid, position, (row as i32 + 1, col as i32));
                    let left = is_cell_connectable(&*grid, position, (row as i32, col as i32 - 1));
                    let right = is_cell_connectable(&*grid, position, (row as i32, col as i32 + 1));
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
    // Now the fisrt pass is solved, we want to solve all remaining squares so that it forms one giant connection
    // DFS with backtracking

    let mut remaining_nodes = grid
        .enumerate_row_major()
        .filter_map(|(pos, v)| if *v == b'.' { Some(pos) } else { None })
        .collect::<Vec<_>>();

    while let Some(pos) = remaining_nodes.pop() {
        // If this node has _any_ incoming connections, try all connections that meet that one
        let neighbours = (-1..=1)
            .flat_map(|dy: i32| (-1..=1).map(move |dx| (dy, dx)))
            .filter(|(dy, dx)| *dy != 0 || *dx != 0)
            .map(|(dy, dx)| ((pos.0 as i32) + dy, (pos.1 as i32) + dx))
            .filter(|(row, col)| {
                *row >= 0
                    && *col >= 0
                    && *row < grid.num_rows() as i32
                    && *col < grid.num_columns() as i32
            })
            .map(|pos| (pos, grid.get(pos.0 as usize, pos.1 as usize).unwrap()))
            .collect::<Vec<_>>();
        if neighbours.is_empty() {
            remaining_nodes.push(pos); // Cant handle it
            continue;
        }
        let one_sided_connections = neighbours
            .iter()
            .filter(|(_pos, v)| *v != &b'#')
            .filter(|(_pos, v)| *v != &b'.')
            .collect::<Vec<_>>();
        if one_sided_connections.is_empty() {
            remaining_nodes.push(pos); // Cant handle it
            continue;
        }
        //Otherwise try all connections that link to all one_sided_connections
        for possible_neighbour in one_sided_connections {}
    }

    grid.enumerate_row_major()
        .map(|((row, col), v)| (1 + row + 1000 * col) * time_to_print(*v))
        .sum()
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
