use std::collections::HashMap;

use array2d::Array2D;
use pathfinding::prelude::dijkstra_all;
use shared::{
    ArrayPosition, ChallengeDay, Question, find_all_items, get_question_data_lines, lines_to_grid,
    maze_shortest_path,
};

const WALL: u8 = b'#';
const OPEN: u8 = b'.';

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

/// Opens the file and splits it into rooms of (name, recursive template lines, mundane template lines)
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

    chunks
        .into_iter()
        .map(|chunk| {
            let mut items = chunk.into_iter();
            let room_name = items.next().unwrap();

            // Find the name in quotes in room_name
            let room_name = room_name
                .strip_prefix("Room \"")
                .and_then(|name| name.strip_suffix("\":"))
                .unwrap_or_else(|| panic!("Malformed room header: {room_name}"))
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

/// Parses every room, keyed by its single byte name (the byte used for it in recursive templates)
pub fn get_rooms(day: ChallengeDay, question: Question) -> HashMap<u8, Room> {
    let rooms = get_question_data_lines_split_room(day, question);
    let mut output = HashMap::with_capacity(rooms.len());
    for (room_name, recursive_lines, mundane_lines) in rooms {
        let room_id = room_name.as_bytes()[0]; // single char
        let recursive = lines_to_grid(recursive_lines);
        let mundane = lines_to_grid(mundane_lines);
        output.insert(room_id, Room::new(recursive, &mundane));
    }
    output
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DoorLocation {
    Top = 0,
    Left = 1,
    Bottom = 2,
    Right = 3,
}

impl DoorLocation {
    const ALL: [DoorLocation; 4] = [
        DoorLocation::Top,
        DoorLocation::Left,
        DoorLocation::Bottom,
        DoorLocation::Right,
    ];

    /// The door of the neighbouring room that this door opens into
    fn get_opposite(self) -> DoorLocation {
        match self {
            DoorLocation::Top => DoorLocation::Bottom,
            DoorLocation::Left => DoorLocation::Right,
            DoorLocation::Bottom => DoorLocation::Top,
            DoorLocation::Right => DoorLocation::Left,
        }
    }

    /// Return the door that matches up to the given location
    fn get_match(
        self,
        (row, col): ArrayPosition,
        num_rows: usize,
        num_columns: usize,
    ) -> Option<ArrayPosition> {
        match self {
            DoorLocation::Top => row.checked_sub(1).map(|row| (row, col)),
            DoorLocation::Left => col.checked_sub(1).map(|col| (row, col)),
            DoorLocation::Bottom => (row + 1 < num_rows).then_some((row + 1, col)),
            DoorLocation::Right => (col + 1 < num_columns).then_some((row, col + 1)),
        }
    }
}

/// Number of moves to walk from one door to another, indexed `[from as usize][to as usize]`.
/// `None` when the doors are not connected.
pub type DoorCosts = [[Option<usize>; 4]; 4];

pub struct Room {
    recursive_template: Array2D<u8>,
    /// Offset of each door along its edge (column for top/bottom, row for left/right), indexed by `Door`
    door_offsets: [usize; 4],
    /// Moves between doors when this room is mundane (the bottom of the recursion)
    mundane_door_costs: DoorCosts,
}

impl Room {
    pub fn new(recursive_template: Array2D<u8>, mundane_template: &Array2D<u8>) -> Self {
        // A recursive room places one sub room per mundane tile, so the door tiles of the mundane
        // template are also the sub rooms holding the doors of the recursive room.

        let last_row = mundane_template.num_rows() - 1;
        let last_column = mundane_template.num_columns() - 1;
        let doors = find_all_items(mundane_template, OPEN);

        // The door positions in order of `DoorLocation::ALL`
        let door_offsets = DoorLocation::ALL.map(|door: DoorLocation| -> usize {
            doors
                .iter()
                .find_map(|&(row, col)| match door {
                    DoorLocation::Top => (row == 0).then_some(col),
                    DoorLocation::Left => (col == 0).then_some(row),
                    DoorLocation::Bottom => (row == last_row).then_some(col),
                    DoorLocation::Right => (col == last_column).then_some(row),
                })
                .unwrap_or_else(|| panic!("Room has no {door:?} door"))
        });

        let mut room = Self {
            recursive_template,
            door_offsets,
            mundane_door_costs: [[None; 4]; 4],
        };
        // Form the 9 possible door-to-door move costs to warp across the mundane grid given to us
        for from in DoorLocation::ALL {
            for to in DoorLocation::ALL {
                if from == to {
                    continue;
                }
                room.mundane_door_costs[from as usize][to as usize] = maze_shortest_path(
                    mundane_template,
                    room.get_door_position(from),
                    room.get_door_position(to),
                    WALL,
                    |_| 1,
                )
                // The path includes the starting tile, which takes no move to reach
                .map(|path| path.len() - 1);
            }
        }
        room
    }

    fn get_door_position(&self, door: DoorLocation) -> ArrayPosition {
        let offset = self.door_offsets[door as usize];
        match door {
            DoorLocation::Top => (0, offset),
            DoorLocation::Left => (offset, 0),
            DoorLocation::Bottom => (self.recursive_template.num_rows() - 1, offset),
            DoorLocation::Right => (offset, self.recursive_template.num_columns() - 1),
        }
    }

    /// Given the cost's computed for the sub-rooms, expand this rooms sub-room map and find the cost for its outer four doors

    fn compute_recursive_door_costs(&self, sub_room_costs: &HashMap<u8, DoorCosts>) -> DoorCosts {
        let template = &self.recursive_template;

        let possible_moves_and_costs = |&(position, door): &(ArrayPosition, DoorLocation)| {
            // Find out template lookup for expansion at row/col
            let get_room_costs = {
                let (row, col) = position;
                sub_room_costs.get(&template[(row, col)]).unwrap()
            };

            // Costs to go across the sub-room itself from door to door
            let across_sub_room = DoorLocation::ALL.into_iter().filter_map(move |to| {
                // Going from door to to costs the value in the costs matrix; none if not-reachable
                get_room_costs[door as usize][to as usize].map(|moves| ((position, to), moves))
            });
            // If there is a matching door on the next grid across, add entry to jump through that door; movement costs 1

            let through_door = door
                .get_match(position, template.num_rows(), template.num_columns()) // Get the matching grid position on the flip of the door
                .map(|neighbour| ((neighbour, door.get_opposite()), 1)); // Grab the door that then is found at that position; cost is always 1
            // Map across all possible door-to-door moves from `from` to `to`
            across_sub_room.chain(through_door).collect::<Vec<_>>()
        };

        let mut costs: DoorCosts = [[None; 4]; 4];
        for from in DoorLocation::ALL {
            // Get the cost for all door-to-door moves, for all exterior doors of this grid
            let node_costs = dijkstra_all(
                &(self.get_door_position(from), from),
                possible_moves_and_costs,
            );
            for to in DoorLocation::ALL {
                if from != to {
                    costs[from as usize][to as usize] = node_costs
                        .get(&(self.get_door_position(to), to))
                        .map(|&(_parent, moves)| moves); // Drop idea parent only want costs
                }
            }
        }
        costs
    }
}

fn part_a(question: Question) -> usize {
    let rooms = get_rooms(ChallengeDay::Day12, question);
    for r in &rooms {
        let locations = DoorLocation::ALL
            .iter()
            .map(|d| r.1.get_door_position(*d))
            .collect::<Vec<_>>();
        println!("Room {} -> {:?}", r.0, locations);
    }
    // The fully expanded room is ~19^9 tiles a side, far too big to search directly. Each level only
    // needs the door to door costs of the level below, so build those costs up level by level.
    let costs = {
        // Seed cost matrix with lowest level of costs
        let mut costs: HashMap<u8, DoorCosts> = rooms
            .iter()
            .map(|(&name, room)| (name, room.mundane_door_costs))
            .collect();

        for _ in 0..8 {
            // Compute one level of door-to-door costs up from the given costs set
            costs = rooms
                .iter()
                .map(|(&name, room)| (name, room.compute_recursive_door_costs(&costs)))
                .collect();
        }
        costs
    };

    // 9'th level is only 'T' (top tier)
    // Look up the costs across the top tier expansion
    let top_level_costs: DoorCosts = rooms
        .get(&b'T')
        .unwrap()
        .compute_recursive_door_costs(&costs);

    top_level_costs[DoorLocation::Left as usize][DoorLocation::Right as usize].unwrap()
}

fn part_b(question: Question) -> usize {
    let _input_file = get_question_data_lines(ChallengeDay::Day12, question);
    //Parrty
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
