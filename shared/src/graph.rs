use graphrs::{Edge, Graph, GraphSpecs};
use std::{collections::HashMap, sync::Arc};

pub fn file_lines_to_graph<F>(lines: &Vec<String>, line_mapper: F) -> Graph<u32, ()>
where
    F: Fn(&str) -> Vec<Arc<Edge<u32, ()>>>,
{
    let graph_edges: Vec<Arc<Edge<u32, ()>>> =
        lines.iter().flat_map(|line| line_mapper(line)).collect();

    let mut graph: Graph<u32, ()> = Graph::new(GraphSpecs::undirected_create_missing());

    graph.add_edges(graph_edges).unwrap();

    graph
}
pub fn file_lines_to_graph_directed<F>(lines: &Vec<String>, line_mapper: F) -> Graph<String, ()>
where
    F: Fn(&str) -> Vec<Arc<Edge<String, ()>>>,
{
    let graph_edges: Vec<Arc<Edge<String, ()>>> =
        lines.iter().flat_map(|line| line_mapper(line)).collect();

    let mut graph: Graph<String, ()> = Graph::new(GraphSpecs::directed_create_missing());

    graph.add_edges(graph_edges).unwrap();

    graph
}
pub fn get_graph_adj(graph: Graph<u32, ()>) -> HashMap<u32, Vec<u32>> {
    // Make list of all adjacent nodes for each node
    let mut adjacency_list: HashMap<u32, Vec<u32>> = HashMap::new();
    for node in graph.get_all_nodes() {
        let all_edges = graph.get_neighbor_nodes(node.name).unwrap();
        for edge in all_edges {
            adjacency_list.entry(node.name).or_default().push(edge.name);
        }
    }
    adjacency_list
}
/// Unfurls inward from boundary/outer nodes
/// https://www.baeldung.com/cs/unweighted-tree-centers
pub fn find_middle(mut graph: Graph<u32, ()>) -> u32 {
    // In a 2D grid, interior nodes have 4 neighbors; boundary/corner nodes have < 4.
    loop {
        let weights = graph.get_degree_for_all_nodes();
        // println!("weights {:?}", weights);

        let outer_nodes = weights
            .iter()
            .filter(|(_, w)| **w < 4)
            .map(|(n, _)| n)
            .collect::<Vec<_>>();
        // println!("outers {:?}", outer_nodes);

        if outer_nodes.len() == (weights.len() - 1) {
            // Single inner node is left
            //the one delta is the middle
            return *weights
                .iter()
                .find(|(n, _)| !outer_nodes.contains(n))
                .unwrap()
                .0;
        }
        //otherwise we remove all outer nodes
        let mut new_graph: Graph<u32, ()> = Graph::new(GraphSpecs::undirected_create_missing());
        for edge in graph.get_all_edges() {
            if outer_nodes.contains(&&edge.u) || outer_nodes.contains(&&edge.v) {
                continue;
            }
            new_graph.add_edge(edge.to_owned()).unwrap();
        }
        graph = new_graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
