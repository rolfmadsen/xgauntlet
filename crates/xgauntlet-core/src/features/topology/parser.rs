//! Polyglot codebase topology scanner orchestrator for Rust, TypeScript/JS, Python, Go, and Java.
//!
//! Zero-Daemon, zero-dependency, deterministic path-unique graph extraction.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::import_resolver::{resolve_pending_imports, PendingImport};
use super::models::{
    EdgeType, NodeType, TopologyEdge, TopologyError, TopologyGraph, TopologyNode, TopologyOptions,
};
use super::polyglot_parser::{parse_go_file, parse_java_file, parse_python_file, parse_ts_file};
use super::rust_ast::extract_type_identifiers;
use super::rust_parser::parse_rust_file;

/// Scans the specified workspace root and builds a deterministic codebase topology graph.
pub fn scan_workspace_topology(options: &TopologyOptions) -> Result<TopologyGraph, TopologyError> {
    let mut graph = TopologyGraph::new();
    let root = &options.workspace_root;

    if !root.exists() {
        return Err(TopologyError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("Workspace root '{}' does not exist", root.display()),
        )));
    }

    let mut files = Vec::new();
    collect_files(root, root, options, &mut files)?;
    files.sort();

    // First pass: Discover packages (Cargo.toml, package.json, go.mod)
    let mut package_map: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut go_mod_map: BTreeMap<PathBuf, String> = BTreeMap::new();
    discover_packages(root, &files, &mut package_map, &mut go_mod_map, &mut graph);

    // Second pass: Parse source code files with path-unique module IDs & deferred imports
    let mut trait_impls: Vec<(String, String)> = Vec::new();
    let mut pending_imports: Vec<PendingImport> = Vec::new();

    for file_path in &files {
        let ext = file_path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext {
            "rs" => parse_rust_file(
                root,
                file_path,
                &package_map,
                options,
                &mut graph,
                &mut trait_impls,
                &mut pending_imports,
            )?,
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => parse_ts_file(
                root,
                file_path,
                &package_map,
                options,
                &mut graph,
                &mut pending_imports,
            )?,
            "py" => parse_python_file(root, file_path, options, &mut graph, &mut pending_imports)?,
            "go" => parse_go_file(root, file_path, options, &mut graph, &mut pending_imports)?,
            "java" => parse_java_file(root, file_path, options, &mut graph, &mut pending_imports)?,
            _ => {}
        }
    }

    // Third pass: Resolve internal imports onto existing module/file node IDs
    resolve_pending_imports(
        root,
        &package_map,
        &go_mod_map,
        &pending_imports,
        &mut graph,
    );

    // Fourth pass: Extract inter-model relationship edges deterministically
    extract_inter_model_edges(&mut graph, &mut trait_impls);

    Ok(graph)
}

/// Convenience helper to scan a workspace directory with default options.
pub fn scan_workspace(root: &Path) -> Result<TopologyGraph, TopologyError> {
    let options = TopologyOptions {
        workspace_root: root.to_path_buf(),
        ..Default::default()
    };
    scan_workspace_topology(&options)
}

fn discover_packages(
    root: &Path,
    files: &[PathBuf],
    package_map: &mut BTreeMap<PathBuf, String>,
    go_mod_map: &mut BTreeMap<PathBuf, String>,
    graph: &mut TopologyGraph,
) {
    for path in files {
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let pkg_dir = path.parent().unwrap_or(root).to_path_buf();
        let rel_path = path_to_rel_str(root, &pkg_dir);

        if file_name == "Cargo.toml" {
            if let Ok(content) = fs::read_to_string(path) {
                if let Some(name) = extract_cargo_pkg_name(&content) {
                    package_map.insert(pkg_dir, name.clone());
                    graph.add_node(TopologyNode::new(
                        format!("crate::{name}"),
                        name,
                        NodeType::Package,
                        rel_path,
                    ));
                }
            }
        } else if file_name == "package.json" {
            if let Ok(content) = fs::read_to_string(path) {
                if let Some(name) = extract_json_pkg_name(&content) {
                    package_map.insert(pkg_dir, name.clone());
                    graph.add_node(TopologyNode::new(
                        format!("npm::{name}"),
                        name,
                        NodeType::Package,
                        rel_path,
                    ));
                }
            }
        } else if file_name == "go.mod" {
            if let Ok(content) = fs::read_to_string(path) {
                if let Some(name) = extract_go_mod_name(&content) {
                    go_mod_map.insert(pkg_dir, name.clone());
                    graph.add_node(TopologyNode::new(
                        format!("go::{name}"),
                        name,
                        NodeType::Package,
                        rel_path,
                    ));
                }
            }
        }
    }
}

fn extract_inter_model_edges(graph: &mut TopologyGraph, trait_impls: &mut [(String, String)]) {
    let mut sorted_node_ids: Vec<String> = graph.nodes.keys().cloned().collect();
    sorted_node_ids.sort();

    let mut domain_types: BTreeMap<String, String> = BTreeMap::new();
    for id in &sorted_node_ids {
        let Some(node) = graph.nodes.get(id) else {
            continue;
        };
        if matches!(
            node.node_type,
            NodeType::Struct | NodeType::Class | NodeType::Interface
        ) || node.metadata.get("is_enum").map(|v| v.as_str()) == Some("true")
        {
            let is_test = is_test_path(&node.path);
            let is_domain = node
                .metadata
                .get("is_domain_model")
                .map(|v| v == "true")
                .unwrap_or(false);

            if let Some(existing_id) = domain_types.get(&node.name) {
                let existing_node = graph.nodes.get(existing_id);
                let existing_is_domain = existing_node
                    .and_then(|n| n.metadata.get("is_domain_model"))
                    .map(|v| v == "true")
                    .unwrap_or(false);
                let existing_is_test = existing_node
                    .map(|n| is_test_path(&n.path))
                    .unwrap_or(false);

                if existing_is_domain && !is_domain {
                    continue;
                }
                if !existing_is_test && is_test {
                    continue;
                }
            }

            domain_types.insert(node.name.clone(), id.clone());
        }
    }

    let mut inter_model_edges = Vec::new();
    trait_impls.sort();

    let mut prev: Option<&(String, String)> = None;
    for pair in trait_impls.iter() {
        if prev == Some(pair) {
            continue;
        }
        prev = Some(pair);
        let (target_name, trait_name) = pair;
        if let (Some(from_id), Some(to_id)) =
            (domain_types.get(target_name), domain_types.get(trait_name))
        {
            let to_is_domain = graph
                .nodes
                .get(to_id)
                .and_then(|n| n.metadata.get("is_domain_model"))
                .map(|v| v == "true")
                .unwrap_or(false);

            if to_is_domain {
                if let Some(from_node) = graph.nodes.get_mut(from_id) {
                    from_node
                        .metadata
                        .insert("is_domain_model".to_string(), "true".to_string());
                }
            }
            inter_model_edges.push(TopologyEdge::new(from_id, to_id, EdgeType::Implements));
        }
    }

    for from_id in &sorted_node_ids {
        let Some(node) = graph.nodes.get(from_id) else {
            continue;
        };
        if let Some(fields_str) = node.metadata.get("fields") {
            for field in fields_str.split(',') {
                if let Some((field_name, field_type)) = field.split_once(':') {
                    let field_name = field_name.trim();
                    let field_type = field_type.trim();
                    for ident in extract_type_identifiers(field_type) {
                        if ident != node.name {
                            if let Some(target_id) = domain_types.get(&ident) {
                                inter_model_edges.push(
                                    TopologyEdge::new(from_id, target_id, EdgeType::DependsOn)
                                        .with_metadata("field_name", field_name),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    for edge in inter_model_edges {
        graph.add_edge(edge);
    }
}

fn is_test_path(path: &str) -> bool {
    path.contains("/tests/") || path.contains("\\tests\\") || path.starts_with("tests/")
}

fn collect_files(
    root: &Path,
    current: &Path,
    options: &TopologyOptions,
    out: &mut Vec<PathBuf>,
) -> Result<(), TopologyError> {
    let entries = match fs::read_dir(current) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    let depth = current
        .strip_prefix(root)
        .map(|p| p.components().count())
        .unwrap_or(0);
    if let Some(max_depth) = options.max_depth {
        if depth > max_depth {
            return Ok(());
        }
    }

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if options.exclude_dirs.iter().any(|ex| ex == file_name) {
                continue;
            }
            collect_files(root, &path, options, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }

    Ok(())
}

fn extract_cargo_pkg_name(content: &str) -> Option<String> {
    let mut in_package = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "[package]" {
            in_package = true;
            continue;
        }
        if trimmed.starts_with('[') {
            in_package = false;
            continue;
        }
        if in_package && trimmed.starts_with("name") {
            if let Some((_, val)) = trimmed.split_once('=') {
                return Some(val.trim().trim_matches('"').trim_matches('\'').to_string());
            }
        }
    }
    None
}

fn extract_json_pkg_name(content: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("\"name\"") {
            if let Some((_, val)) = trimmed.split_once(':') {
                let clean = val.trim().trim_end_matches(',').trim().trim_matches('"');
                if !clean.is_empty() {
                    return Some(clean.to_string());
                }
            }
        }
    }
    None
}

fn extract_go_mod_name(content: &str) -> Option<String> {
    for line in content.lines() {
        if let Some(rest) = line.trim().strip_prefix("module ") {
            let name = rest.trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

fn path_to_rel_str(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
