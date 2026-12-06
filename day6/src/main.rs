use graphrs::{Edge, Graph};
use shared::{
    ChallengeDay, Coord, Question, file_lines_to_graph, find_middle, get_graph_adj,
    get_question_data_lines,
};
use std::collections::{HashMap, HashSet};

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
    let graph = get_graph(question);
    find_middle(graph)
}

fn get_graph(question: Question) -> Graph<u32, ()> {
    file_lines_to_graph(
        &get_question_data_lines(ChallengeDay::Day6, question),
        |line| {
            let parts: Vec<&str> = line.split('-').collect();
            let u: u32 = parts[0].parse().unwrap();
            let v: Vec<u32> = parts[1]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>();
            v.into_iter().map(|v| Edge::new(u, v)).collect()
        },
    )
}

pub fn project_grid_to_2d(
    adj: &HashMap<u32, Vec<u32>>,
    known_nodes: &[(u32, (isize, isize)); 3],
) -> HashMap<u32, Coord> {
    let mut coords: HashMap<u32, Coord> = HashMap::new();
    let mut occupied: HashSet<Coord> = HashSet::new();
    let mut placed_nodes: HashSet<u32> = HashSet::new();
    // We know where these nodes are
    for (node, coord) in known_nodes.iter() {
        coords.insert(
            *node,
            Coord {
                x: coord.0 as i32,
                y: coord.1 as i32,
            },
        );
        occupied.insert(Coord {
            x: coord.0 as i32,
            y: coord.1 as i32,
        });
        placed_nodes.insert(*node);
    }

    // For every other node, walking outwards add the node in the next free orthogonal slot
    // Need to recusrively try and place the remaining nodes outwards from these known nodes
    // With backtracking :vomit:

    let mut remaining_nodes = adj
        .keys()
        .copied()
        .filter(|n| !coords.contains_key(n))
        .collect();

    if !try_place_next_node(&mut coords, &mut occupied, &mut remaining_nodes, adj) {
        panic!("Fuck");
    }
    coords
}

fn try_place_next_node(
    coords: &mut HashMap<u32, Coord>,
    occupied: &mut HashSet<Coord>,
    remaining_nodes: &mut HashSet<u32>,
    adj: &HashMap<u32, Vec<u32>>,
) -> bool {
    // The next node to place is the node with the most connections to the placed nodes
    // So that we cull search space early
    let mut valid_nodes: Vec<(u32, usize)> = remaining_nodes
        .iter()
        .filter_map(|n| {
            let edges = adj.get(n).unwrap();
            // Its edges contains a placed node, return how many match
            let rank = coords.keys().filter(|p| edges.contains(p)).count();
            if rank == 0 {
                return None;
            }
            Some((*n, rank))
        })
        .collect::<Vec<(u32, usize)>>();
    // Sort valid nodes by .1 to get the most connected node
    valid_nodes.sort_unstable_by_key(|n| n.1);
    if valid_nodes.is_empty() {
        return true; // All nodes have been placed
    }
    let next_node = valid_nodes.last().unwrap().0;

    let next_node_placed_neighbours = adj
        .get(&next_node)
        .unwrap()
        .iter()
        .filter(|p| !remaining_nodes.contains(p))
        .collect::<Vec<&u32>>();

    // Find all possible locations, this is N/E/S/W of the nodes it connects to
    // But we need to find the overlap between all nodes it _could_ connect to that are already placed
    const SHIFTS: &[(i32, i32)] = &[(-1, 0), (0, -1), (0, 1), (1, 0)];
    // Find first neighbour that is placed; we know at least one is placed
    let first_neighbour_coords = next_node_placed_neighbours
        .iter()
        .find_map(|n| coords.get(n))
        .unwrap();

    let mut valid_locations = SHIFTS
        .iter()
        .map(|(dx, dy)| Coord {
            x: first_neighbour_coords.x + *dx,
            y: first_neighbour_coords.y + *dy,
        })
        .filter(|c| !occupied.contains(c))
        .collect::<Vec<Coord>>();
    // Now we have the first nodes possible ones, we then filter these down by the other neighbour nodes
    // that are already placed

    for neighbour in next_node_placed_neighbours.into_iter() {
        let neighbour_coords: &Coord = coords.get(neighbour).unwrap();

        let new_locations = SHIFTS
            .iter()
            .map(|(dx, dy)| Coord {
                x: neighbour_coords.x + dx,
                y: neighbour_coords.y + dy,
            })
            .filter(|c| !occupied.contains(c))
            .collect::<Vec<Coord>>();
        // now filter valid
        valid_locations = valid_locations
            .into_iter()
            .filter(|c| new_locations.contains(c))
            .collect::<Vec<Coord>>();
    }
    // println!("node {next_node} -> {:?}", valid_locations);
    remaining_nodes.remove(&next_node); // We have placed the node, so it's no longer a candidate

    for location in valid_locations {
        //Spot is taken
        if occupied.contains(&location) {
            continue;
        }
        coords.insert(next_node, location);
        occupied.insert(location);
        if try_place_next_node(coords, occupied, remaining_nodes, adj) {
            return true;
        }
        //Undo placement to try the next one
        coords.remove(&next_node);
        occupied.remove(&location);
    }
    //Undo
    remaining_nodes.insert(next_node);
    false
}

fn part_b(question: Question) -> u32 {
    let given_node_coords: &[(u32, (isize, isize)); 3] = match question {
        Question::Question => &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        Question::Sample => &[(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
        Question::AltSample => unreachable!(),
    };
    let graph = get_graph(question);
    let adjacency_list = get_graph_adj(graph);
    // Now that we know the middle node id, we walk around breadth-first assigning co-ords relatively around the grid
    let coords = project_grid_to_2d(&adjacency_list, given_node_coords);
    println!("7 {:?}", coords.get(&7).unwrap());
    println!("2026 {:?}", coords.get(&2026).unwrap());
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
        assert_eq!(part_b(Question::Sample), 0);
    }
}
