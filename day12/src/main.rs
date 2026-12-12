use std::collections::HashMap;

use array2d::Array2D;
use shared::{
    ChallengeDay, Question, find_all_items, get_question_data_lines,
    get_question_data_lines_split_lb, maze_shortest_path,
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

/// Opens the file, reads all lines, groups lines on empty lines so that you get multiple sets based on empty line breaks
pub fn get_question_data_lines_split_room(
    day: ChallengeDay,
    question: Question,
) -> Vec<(String, Vec<String>, Vec<String>)> {
    let input_file = get_question_data_lines(day, question);
    let mut chunks: Vec<Vec<String>> = Vec::new();
    for line in input_file {
        if line.contains("Room") {
            chunks.push(vec![line]);
        } else if let Some(current) = chunks.last_mut() {
            current.push(line);
        }
        // Any lines before the first "Room" line are ignored
    }

    // println!("Chunks {:?}", chunks);
    chunks
        .into_iter()
        .map(|chunk| {
            let mut items = chunk.into_iter();
            let room_name = items.next().unwrap().clone();

            // Find the name in quotes in room_name
            let room_name = room_name
                .strip_prefix("Room \"")
                .unwrap()
                .strip_suffix("\":")
                .unwrap()
                .to_owned();
            let _ = items.next(); // drop the empty line
            // Grab all lines until we hit an empty line as the recursive template
            let recursive_lines = items
                .by_ref()
                .take_while(|line| !line.is_empty())
                .collect::<Vec<String>>();
            let mundane_lines = items
                .filter(|line| !line.is_empty())
                .collect::<Vec<String>>();
            (room_name, recursive_lines, mundane_lines)
        })
        .collect()
}
pub fn get_rooms(day: ChallengeDay, question: Question) -> HashMap<String, Room> {
    let rooms = get_question_data_lines_split_room(day, question);
    let mut output = HashMap::with_capacity(rooms.len());
    for (room_name, recursive_lines, mundane_lines) in rooms.into_iter() {
        println!("Room: {} {recursive_lines:?} {mundane_lines:?}", room_name);
        let recursive = lines_to_grid(recursive_lines);
        let mundane = lines_to_grid(mundane_lines);
        output.insert(room_name, Room::new(recursive, mundane));
    }
    output
}

fn lines_to_grid(recursive_lines: Vec<String>) -> Array2D<u8> {
    let rows: Vec<Vec<u8>> = recursive_lines
        .iter()
        .map(|l| l.as_bytes().to_vec())
        .collect();
    // println!("Rows: {:?}", rows);
    Array2D::from_rows(&rows).unwrap()
}
struct Room {
    recursive_template: Array2D<u8>,
    // mundane_template: Array2D<u8>,

    //
    top_door_column_offset: usize,
    left_door_row_offset: usize,
    bottom_door_column_offset: usize,
    right_door_row_offset: usize,
    // The cost to get from the left door to the top door
    cost_left_top: usize,
    // The cost to get from the top door to the right door
    cost_top_right: usize,
    // The cost to get from the right door to the bottom door
    cost_right_bottom: usize,
    // The cost to get from the bottom door to the left door
    cost_bottom_left: usize,
    // The cost to get from the left door to the right door
    cost_left_right: usize,
    // The cost to get from the bottom door to the top door
    cost_bottom_top: usize,
}
impl Room {
    pub fn new(recursive_template: Array2D<u8>, mundane_template: Array2D<u8>) -> Self {
        // Okay we need to find the door offsets
        let doors = find_all_items(&mundane_template, b'.');
        let top_door_column_offset: usize = doors
            .iter()
            .filter(|(row, col)| *row == 0)
            .map(|(_, col)| *col)
            .next()
            .unwrap();
        let left_door_row_offset: usize = doors
            .iter()
            .filter(|(row, col)| *col == 0)
            .map(|(row, _)| *row)
            .next()
            .unwrap();
        let bottom_door_column_offset: usize = doors
            .iter()
            .filter(|(row, col)| *row == mundane_template.num_rows() - 1)
            .map(|(_, col)| *col)
            .next()
            .unwrap();
        let right_door_row_offset: usize = doors
            .iter()
            .filter(|(row, col)| *col == mundane_template.num_columns() - 1)
            .map(|(row, _)| *row)
            .next()
            .unwrap();
        let left = (left_door_row_offset, 0);
        let top = (0, top_door_column_offset);
        let right = (right_door_row_offset, mundane_template.num_columns() - 1);
        let bottom = (mundane_template.num_rows() - 1, bottom_door_column_offset);

        let cost_left_top = maze_shortest_path(&mundane_template, left, top, b'#', |_| 1)
            .unwrap()
            .len();
        let cost_top_right = maze_shortest_path(&mundane_template, top, right, b'#', |_| 1)
            .unwrap()
            .len();
        let cost_right_bottom = maze_shortest_path(&mundane_template, right, bottom, b'#', |_| 1)
            .unwrap()
            .len();
        let cost_bottom_left = maze_shortest_path(&mundane_template, bottom, left, b'#', |_| 1)
            .unwrap()
            .len();
        let cost_left_right = maze_shortest_path(&mundane_template, left, right, b'#', |_| 1)
            .unwrap()
            .len();
        let cost_bottom_top = maze_shortest_path(&mundane_template, bottom, top, b'#', |_| 1)
            .unwrap()
            .len();
        Self {
            recursive_template,
            // mundane_template,
            top_door_column_offset,
            left_door_row_offset,
            bottom_door_column_offset,
            right_door_row_offset,
            cost_left_top,
            cost_top_right,
            cost_right_bottom,
            cost_bottom_left,
            cost_left_right,
            cost_bottom_top,
        }
    }
}

struct RoomChunk {
    // This stores a patterned set of rooms
}
fn part_a(question: Question) -> u32 {
    let rooms = get_rooms(ChallengeDay::Day12, question);
    // So we have all our base rooms, and we have all the grid traversial costs

    // Recurse room T out to get the top layer
    // Then do 8 more recursive expansions below that layer
    0
}

fn part_b(question: Question) -> usize {
    let input_file = get_question_data_lines(ChallengeDay::Day12, question);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), 19472200);
    }

    #[test]
    fn test_part_b_question2_sample() {
        assert_eq!(part_b(Question::Sample), 0);
    }
}
