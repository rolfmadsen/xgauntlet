//! Graph traversal algorithms: target resolution, BFS, DFS blast radius, and shortest path.
//!
//! Sub-3ms cold start, zero tokens, zero background daemons.

use super::models::{BlastRadiusReport, Direction, NodeType, TopologyError, TopologyGraph};
use std::collections::{BTreeSet, HashSet, VecDeque};

/// Resolves a node ID, relative file path, directory prefix, or legacy/module alias to node IDs.
pub fn resolve_target_nodes(graph: &TopologyGraph, target: &str) -> Vec<String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    // Fast path: exact node ID match (O(1))
    if graph.nodes.contains_key(trimmed) {
        return vec![trimmed.to_string()];
    }

    let norm = trimmed
        .replace('\\', "/")
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string();

    if graph.nodes.contains_key(&norm) {
        return vec![norm];
    }

    // Exact relative file path match among module/file nodes
    let mut exact_paths: Vec<String> = graph
        .nodes
        .iter()
        .filter(|(_, n)| {
            matches!(n.node_type, NodeType::Module | NodeType::File)
                && n.path.replace('\\', "/") == norm
        })
        .map(|(id, _)| id.clone())
        .collect();
    if !exact_paths.is_empty() {
        exact_paths.sort();
        return exact_paths;
    }

    // Directory prefix match among module/file nodes
    let dir_prefix = format!("{norm}/");
    let mut dir_nodes: Vec<String> = graph
        .nodes
        .iter()
        .filter(|(_, n)| {
            matches!(n.node_type, NodeType::Module | NodeType::File)
                && n.path.replace('\\', "/").starts_with(&dir_prefix)
        })
        .map(|(id, _)| id.clone())
        .collect();
    if !dir_nodes.is_empty() {
        dir_nodes.sort();
        return dir_nodes;
    }

    // Alias match via legacy_id or module_path metadata (e.g. `toy::lib`, `demo::features::alpha`)
    let mut aliases: Vec<String> = graph
        .nodes
        .iter()
        .filter(|(_, n)| {
            n.metadata.get("legacy_id").map(String::as_str) == Some(trimmed)
                || n.metadata.get("module_path").map(String::as_str) == Some(trimmed)
        })
        .map(|(id, _)| id.clone())
        .collect();
    aliases.sort();
    aliases
}

/// Finds all neighbors for a specified node along incoming, outgoing, or both edge directions.
pub fn find_neighbors(
    graph: &TopologyGraph,
    id: &str,
    direction: Direction,
) -> Result<Vec<String>, TopologyError> {
    if !graph.nodes.contains_key(id) {
        return Err(TopologyError::NodeNotFound(id.to_string()));
    }

    let mut neighbors = Vec::new();
    for edge in &graph.edges {
        match direction {
            Direction::Outgoing => {
                if edge.from == id && !neighbors.contains(&edge.to) {
                    neighbors.push(edge.to.clone());
                }
            }
            Direction::Incoming => {
                if edge.to == id && !neighbors.contains(&edge.from) {
                    neighbors.push(edge.from.clone());
                }
            }
            Direction::Both => {
                if edge.from == id && !neighbors.contains(&edge.to) {
                    neighbors.push(edge.to.clone());
                }
                if edge.to == id && !neighbors.contains(&edge.from) {
                    neighbors.push(edge.from.clone());
                }
            }
        }
    }

    Ok(neighbors)
}

/// Finds the shortest directed path between two nodes (or path/alias targets) via BFS.
pub fn find_shortest_path(
    graph: &TopologyGraph,
    from: &str,
    to: &str,
) -> Result<Option<Vec<String>>, TopologyError> {
    let from_nodes = resolve_target_nodes(graph, from);
    let to_nodes: BTreeSet<String> = resolve_target_nodes(graph, to).into_iter().collect();
    if from_nodes.is_empty() || to_nodes.is_empty() {
        return Ok(None);
    }

    for f in &from_nodes {
        if to_nodes.contains(f) {
            return Ok(Some(vec![f.clone()]));
        }
    }

    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    for f in from_nodes {
        if visited.insert(f.clone()) {
            queue.push_back((f.clone(), vec![f]));
        }
    }

    while let Some((curr, path)) = queue.pop_front() {
        for edge in &graph.edges {
            if edge.from == curr {
                let next = &edge.to;
                if to_nodes.contains(next) {
                    let mut final_path = path.clone();
                    final_path.push(next.clone());
                    return Ok(Some(final_path));
                }

                if visited.insert(next.clone()) {
                    let mut next_path = path.clone();
                    next_path.push(next.clone());
                    queue.push_back((next.clone(), next_path));
                }
            }
        }
    }

    Ok(None)
}

/// Calculates the downstream blast radius and affected dependents for a node, file, or directory.
pub fn calculate_blast_radius(
    graph: &TopologyGraph,
    target: &str,
    max_depth: Option<usize>,
) -> Result<BlastRadiusReport, TopologyError> {
    let seeds = resolve_target_nodes(graph, target);
    if seeds.is_empty() {
        return Err(TopologyError::NodeNotFound(target.to_string()));
    }

    let mut visited = HashSet::new();
    let mut current_frontier = Vec::new();
    for seed in seeds {
        if visited.insert(seed.clone()) {
            current_frontier.push(seed);
        }
    }

    let mut direct_dependents = Vec::new();
    let mut indirect_dependents = Vec::new();
    let mut affected_nodes = Vec::new();
    let mut depth = 0;
    let mut max_depth_reached = 0;

    while !current_frontier.is_empty() {
        if let Some(limit) = max_depth {
            if depth >= limit {
                break;
            }
        }

        depth += 1;
        let mut next_frontier = Vec::new();

        for curr in &current_frontier {
            for edge in &graph.edges {
                if edge.to == *curr {
                    let dependent = &edge.from;
                    if visited.insert(dependent.clone()) {
                        next_frontier.push(dependent.clone());
                        affected_nodes.push(dependent.clone());
                        if depth == 1 {
                            direct_dependents.push(dependent.clone());
                        } else {
                            indirect_dependents.push(dependent.clone());
                        }
                    }
                }
            }
        }

        if !next_frontier.is_empty() {
            max_depth_reached = depth;
        }
        current_frontier = next_frontier;
    }

    affected_nodes.sort();
    direct_dependents.sort();
    indirect_dependents.sort();
    let total_affected_count = affected_nodes.len();

    Ok(BlastRadiusReport {
        target: target.to_string(),
        affected_nodes,
        direct_dependents,
        indirect_dependents,
        max_depth_reached,
        total_affected_count,
    })
}

/// Renders a human-friendly ASCII tree representation of the codebase topology.
pub fn render_ascii_topology(
    graph: &TopologyGraph,
    root: Option<&str>,
) -> Result<String, TopologyError> {
    let mut output = String::new();
    let roots: Vec<String> = match root {
        Some(r) => {
            let resolved = resolve_target_nodes(graph, r);
            if resolved.is_empty() {
                return Err(TopologyError::NodeNotFound(r.to_string()));
            }
            resolved
        }
        None => {
            let mut candidates: Vec<String> = graph.nodes.keys().cloned().collect();
            candidates.sort();
            candidates
        }
    };

    if roots.is_empty() {
        return Ok("Empty topology graph".to_string());
    }

    for (idx, r) in roots.iter().enumerate() {
        if let Some(node) = graph.get_node(r) {
            output.push_str(&format!(
                "[{}] {} ({})\n",
                node.node_type.as_str(),
                node.name,
                node.id
            ));
            let mut outgoing_edges: Vec<&super::models::TopologyEdge> =
                graph.edges.iter().filter(|e| e.from == *r).collect();
            outgoing_edges.sort_by(|a, b| a.to.cmp(&b.to));

            for (e_idx, edge) in outgoing_edges.iter().enumerate() {
                let is_last = e_idx == outgoing_edges.len() - 1;
                let branch = if is_last { "└──" } else { "├──" };
                output.push_str(&format!(
                    "  {} [{}] {}\n",
                    branch,
                    edge.edge_type.as_str(),
                    edge.to
                ));
            }
            if idx < roots.len() - 1 {
                output.push('\n');
            }
        }
    }

    Ok(output)
}
