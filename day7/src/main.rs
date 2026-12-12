use shared::{ChallengeDay, Question, get_question_data_lines, solve_augmented_matrix};
use std::collections::{HashMap, VecDeque};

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
#[derive(Debug)]
enum Relation {
    Midpoint(String, String), // middle of two other nodes
    Delta(String, i32, i32),  // delta x and y from another node
}
#[derive(Debug)]
struct Node {
    name: String,
    x: Option<i32>,
    y: Option<i32>,
    // IF x and y are not known, we instead have a relation
    relation: Option<Relation>,
}

fn part_a(question: Question) -> String {
    let nodes = parse_node_list(question);
    let mut resolved_nodes: HashMap<String, Node> = HashMap::with_capacity(nodes.len());
    let mut unresolved_nodes: VecDeque<Node> = VecDeque::from_iter(nodes);
    let mut shovel_found = false;

    while !shovel_found {
        // println!("Resolving {}", unresolved_nodes.len());
        // println!("Resolving {:?}", unresolved_nodes);
        let mut node = unresolved_nodes.pop_front().unwrap();
        if node.x.is_none() || node.y.is_none() {
            // This node is unknown, try and resolve it
            match &node.relation {
                Some(Relation::Delta(ref_node, x, y)) => {
                    if let Some(ref_node) = resolved_nodes.get(ref_node)
                        && ref_node.x.is_some()
                        && ref_node.y.is_some()
                    {
                        node.x = Some(ref_node.x.unwrap() + x);
                        node.y = Some(ref_node.y.unwrap() + y);
                    }
                }
                Some(Relation::Midpoint(node_a, node_b)) => {
                    if let Some(node_a) = resolved_nodes.get(node_a)
                        && let Some(node_b) = resolved_nodes.get(node_b)
                        && node_a.x.is_some()
                        && node_a.y.is_some()
                        && node_b.x.is_some()
                        && node_b.y.is_some()
                    {
                        node.x = Some((node_a.x.unwrap() + node_b.x.unwrap()) / 2);
                        node.y = Some((node_a.y.unwrap() + node_b.y.unwrap()) / 2);
                    }
                }
                _ => unreachable!(),
            };
            if node.x.is_some() && node.y.is_some() {
                shovel_found = node.name == "SHOVEL";
                resolved_nodes.insert(node.name.clone(), node);
            } else {
                unresolved_nodes.push_back(node);
            }
        } else {
            //Move it to resolved nodes
            shovel_found = node.name == "SHOVEL";

            resolved_nodes.insert(node.name.clone(), node);
        }
    }
    // println!("Resolved all nodes");
    let shovelware = resolved_nodes.get("SHOVEL").unwrap();
    format!("{},{}", shovelware.x.unwrap(), shovelware.y.unwrap())
}

fn part_b(question: Question) -> String {
    let nodes = parse_node_list(question);
    fml(&nodes, "X")
}

fn parse_node_list(question: Question) -> Vec<Node> {
    let input_file = get_question_data_lines(ChallengeDay::Day7, question);
    let mut nodes = Vec::with_capacity(input_file.len());

    for line in input_file.into_iter() {
        let new_node = if line.contains("is at") {
            // Fixed location, parse `{name} is at x,y`
            let (node, rest) = line.split_once(' ').unwrap();
            let rest = rest.replace("is at", "");
            let rest = rest.trim();
            let (x, y) = rest.split_once(',').unwrap();

            Node {
                name: node.to_string(),
                x: Some(x.parse().unwrap()),
                y: Some(y.parse().unwrap()),
                relation: None,
            }
        } else if line.contains("is between") {
            // Relative location, SHOVEL is between F and C
            let (node, rest) = line.split_once(' ').unwrap();
            let rest = rest.replace("is between", "");
            let (left, right) = rest.split_once(" and ").unwrap();

            Node {
                name: node.trim().to_string(),
                x: None,
                y: None,
                relation: Some(Relation::Midpoint(
                    left.trim().to_string(),
                    right.trim().to_string(),
                )),
            }
        } else if line.contains("from") {
            //C is -91,+60 from D
            let (node, rest) = line.split_once(' ').unwrap();
            let rest = rest.replace("is", "");
            let (delta, delta_node) = rest.split_once(" from ").unwrap();
            // split delta on comma
            let delta = delta.trim();
            let (dx, dy) = delta.split_once(',').unwrap();
            Node {
                name: node.trim().to_string(),
                x: None,
                y: None,
                relation: Some(Relation::Delta(
                    delta_node.trim().to_string(),
                    dx.parse().unwrap(),
                    dy.parse().unwrap(),
                )),
            }
        } else {
            unreachable!("fuck")
        };
        nodes.push(new_node);
    }
    nodes
}

fn fml(nodes: &[Node], target: &str) -> String {
    // All the column's in A side are the nodes, in given order
    let mut columns = HashMap::new();
    for node in nodes.iter() {
        //mf repeated nodes
        if !columns.contains_key(node.name.as_str()) {
            let _ = columns.insert(node.name.as_str(), columns.len());
        }
    }
    // Add in all the ones that only appear in RHS
    for node in nodes {
        if let Some(r) = &node.relation {
            match r {
                Relation::Midpoint(a, b) => {
                    if !columns.contains_key(a.as_str()) {
                        let _ = columns.insert(a.as_str(), columns.len());
                    }
                    if !columns.contains_key(b.as_str()) {
                        let _ = columns.insert(b.as_str(), columns.len());
                    }
                }
                Relation::Delta(a, _, _) => {
                    if !columns.contains_key(a.as_str()) {
                        let _ = columns.insert(a.as_str(), columns.len());
                    }
                }
            }
        }
    }

    // Make basic augmented matrix
    let equations = build_node_matrix(nodes, &columns);

    let solutions = solve_augmented_matrix(equations, columns.len());
    // In theory we now have a nice set of solutions for all resolved items

    let target_column = *columns.get(target).unwrap();
    let coordinates = solutions[target_column].as_ref().unwrap();
    format!("{},{}", coordinates[0], coordinates[1])
}

fn build_node_matrix(nodes: &[Node], col_lookup: &HashMap<&str, usize>) -> Vec<Vec<f32>> {
    //We insert B side X unknown
    let x_column = col_lookup.len();
    // And Y unknown
    let y_column = x_column + 1;

    // Make blank matrix to fill in for A|B

    let mut equations = vec![vec![0.0; y_column + 1]; nodes.len()];

    for (row, node) in nodes.iter().enumerate() {
        let node_column = col_lookup[node.name.as_str()];

        // For every node, we need to insert the co-efficients into the matrix

        if node.x.is_some() {
            equations[row][x_column] = f32::from(node.x.unwrap() as i16);
            equations[row][y_column] = f32::from(node.y.unwrap() as i16);
            // It is just a 1.0 to itself as its known already
            // node *1.0 = (x,y)
            equations[row][node_column] = 1.0;
        } else {
            // Fill in coefficients for unknown nodes
            match &node.relation {
                Some(Relation::Delta(a, dx, dy)) => {
                    // reference node - unknown_node = (x,y)
                    equations[row][node_column] = 1.0;
                    // It is referenced _from_ the other node
                    let a_col = col_lookup[a.as_str()];
                    equations[row][a_col] = -1.0;
                    // We know its a delta to the node we added it as a reference from
                    equations[row][x_column] = f32::from((*dx) as i16);
                    equations[row][y_column] = f32::from((*dy) as i16);
                }
                Some(Relation::Midpoint(a, b)) => {
                    // (left-right)/2 = node
                    // left + right = 2 * node
                    // (left - right)-(2 * node) = 0.
                    // -(left right) + (2*node) =0
                    // -left + -right + 2*node =0
                    // -1        -1     2.0
                    equations[row][node_column] = 2.0;
                    let a_col = col_lookup[a.as_str()];
                    let b_col = col_lookup[b.as_str()];

                    equations[row][a_col] = -1.0;
                    equations[row][b_col] = -1.0;
                    // No x/y relation
                    equations[row][x_column] = 0.0;
                    equations[row][y_column] = 0.0;
                }
                None => {}
            };
        }
    }
    equations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a_question1_sample() {
        assert_eq!(part_a(Question::Sample), "10185,13797");
    }

    // #[test]
    // fn test_part_b_question2_sample() {
    //     assert_eq!(part_b(Question::Sample), "");
    // }
}
