//! Token-compact symbol lookup (`find`) and file/directory outline (`outline`) queries.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::models::{EdgeType, NodeType, TopologyError, TopologyGraph, TopologyNode};
use super::traversal::resolve_target_nodes;

const MAX_DISPLAYED_REFS: usize = 25;

/// A single symbol definition match enriched with line span and referencing files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolMatch {
    pub id: String,
    pub name: String,
    pub kind: NodeType,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    pub referencing_files: Vec<String>,
}

/// Aggregated result for `xgauntlet topology find <query>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindSymbolReport {
    pub query: String,
    pub matches: Vec<SymbolMatch>,
    pub total_matches: usize,
}

/// A single line-sorted symbol entry within a file outline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlineEntry {
    pub name: String,
    pub kind: NodeType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

/// Outline entries grouped under a single workspace-relative file path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileOutline {
    pub path: String,
    pub entries: Vec<OutlineEntry>,
}

/// Aggregated result for `xgauntlet topology outline <target>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlineReport {
    pub target: String,
    pub files: Vec<FileOutline>,
    pub total_symbols: usize,
}

/// Finds matching symbol definitions along with internal files that import or reference them.
pub fn find_symbols(graph: &TopologyGraph, workspace_root: &Path, query: &str) -> FindSymbolReport {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return FindSymbolReport {
            query: String::new(),
            matches: Vec::new(),
            total_matches: 0,
        };
    }

    let query_lower = trimmed.to_ascii_lowercase();
    let mut matched_nodes: Vec<&TopologyNode> = graph
        .nodes
        .values()
        .filter(|n| {
            matches!(
                n.node_type,
                NodeType::Function | NodeType::Struct | NodeType::Interface | NodeType::Class
            ) && n.name.to_ascii_lowercase().contains(&query_lower)
        })
        .collect();

    matched_nodes.sort_by(|a, b| {
        let a_exact = a.name == trimmed;
        let b_exact = b.name == trimmed;
        b_exact
            .cmp(&a_exact)
            .then_with(|| a.path.cmp(&b.path))
            .then_with(|| a.start_line.cmp(&b.start_line))
            .then_with(|| a.name.cmp(&b.name))
    });

    // Collect all module file paths once for reference scanning
    let module_paths: BTreeSet<String> = graph
        .nodes
        .values()
        .filter(|n| matches!(n.node_type, NodeType::Module | NodeType::File))
        .map(|n| n.path.clone())
        .collect();

    let mut file_cache: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut matches = Vec::with_capacity(matched_nodes.len());

    for node in matched_nodes {
        let def_path = node.path.clone();
        let line_count = match (node.start_line, node.end_line) {
            (Some(s), Some(e)) if e >= s => Some(e - s + 1),
            _ => None,
        };

        let mut refs: BTreeSet<String> = BTreeSet::new();

        // 1. Direct graph importers of the defining file or its barrel/mod file
        let mut import_targets = BTreeSet::new();
        import_targets.insert(def_path.clone());
        if let Some(parent) = def_path.rsplit_once('/').map(|(p, _)| p) {
            for barrel in ["mod.rs", "index.ts", "index.tsx", "index.js", "__init__.py"] {
                import_targets.insert(format!("{parent}/{barrel}"));
            }
        }

        for edge in &graph.edges {
            if edge.edge_type == EdgeType::Imports
                && import_targets.contains(&edge.to)
                && edge.from != def_path
            {
                let content_opt = file_cache
                    .entry(edge.from.clone())
                    .or_insert_with(|| fs::read_to_string(workspace_root.join(&edge.from)).ok());
                if content_opt
                    .as_deref()
                    .is_some_and(|text| contains_word(text, &node.name))
                {
                    refs.insert(edge.from.clone());
                }
            }
        }

        // 2. Any other indexed module file containing the symbol as a whole word
        for mod_path in &module_paths {
            if mod_path == &def_path || refs.contains(mod_path) {
                continue;
            }
            let content_opt = file_cache
                .entry(mod_path.clone())
                .or_insert_with(|| fs::read_to_string(workspace_root.join(mod_path)).ok());
            if content_opt
                .as_deref()
                .is_some_and(|text| contains_word(text, &node.name))
            {
                refs.insert(mod_path.clone());
            }
        }

        matches.push(SymbolMatch {
            id: node.id.clone(),
            name: node.name.clone(),
            kind: node.node_type,
            path: def_path,
            start_line: node.start_line,
            end_line: node.end_line,
            line_count,
            signature: node.signature.clone(),
            referencing_files: refs.into_iter().collect(),
        });
    }

    let total_matches = matches.len();
    FindSymbolReport {
        query: trimmed.to_string(),
        matches,
        total_matches,
    }
}

/// Builds a compact, line-sorted symbol outline for a single file or directory target.
pub fn build_outline(graph: &TopologyGraph, target: &str) -> Result<OutlineReport, TopologyError> {
    let resolved = resolve_target_nodes(graph, target);
    if resolved.is_empty() {
        return Err(TopologyError::NodeNotFound(target.to_string()));
    }

    let target_paths: BTreeSet<String> = resolved
        .into_iter()
        .filter_map(|id| graph.nodes.get(&id).map(|n| n.path.clone()))
        .collect();

    let mut grouped: BTreeMap<String, Vec<OutlineEntry>> = BTreeMap::new();
    for path in &target_paths {
        grouped.insert(path.clone(), Vec::new());
    }

    for node in graph.nodes.values() {
        if !matches!(
            node.node_type,
            NodeType::Function | NodeType::Struct | NodeType::Interface | NodeType::Class
        ) {
            continue;
        }
        if let Some(entries) = grouped.get_mut(&node.path) {
            entries.push(OutlineEntry {
                name: node.name.clone(),
                kind: node.node_type,
                start_line: node.start_line,
                end_line: node.end_line,
                signature: node.signature.clone(),
            });
        }
    }

    let mut total_symbols = 0usize;
    let mut files = Vec::with_capacity(grouped.len());
    for (path, mut entries) in grouped {
        entries.sort_by(|a, b| {
            a.start_line
                .cmp(&b.start_line)
                .then_with(|| a.name.cmp(&b.name))
        });
        total_symbols += entries.len();
        files.push(FileOutline { path, entries });
    }

    Ok(OutlineReport {
        target: target.to_string(),
        files,
        total_symbols,
    })
}

/// Formats a `FindSymbolReport` as compact, token-efficient plain text.
pub fn render_find_report(report: &FindSymbolReport) -> String {
    if report.matches.is_empty() {
        return format!("No symbols matching '{}'\n", report.query);
    }

    let mut out = String::new();
    for m in &report.matches {
        let span = match (m.start_line, m.end_line, m.line_count) {
            (Some(s), Some(e), Some(cnt)) => format!(":{s}-{e} ({cnt} lines)"),
            (Some(s), _, _) => format!(":{s}"),
            _ => String::new(),
        };
        out.push_str(&format!(
            "{} {}  {}{}\n",
            m.kind.as_str(),
            m.name,
            m.path,
            span
        ));
        if !m.referencing_files.is_empty() {
            let total = m.referencing_files.len();
            let shown = total.min(MAX_DISPLAYED_REFS);
            out.push_str(&format!("  refs ({total}):\n"));
            for rf in &m.referencing_files[..shown] {
                out.push_str(&format!("    - {rf}\n"));
            }
            if total > shown {
                out.push_str(&format!("    ... (+{} more)\n", total - shown));
            }
        }
    }
    out
}

/// Formats an `OutlineReport` as a compact table of contents without raw source dumps.
pub fn render_outline_report(report: &OutlineReport) -> String {
    let mut out = String::new();
    for file in &report.files {
        out.push_str(&format!("{} ({} symbols)\n", file.path, file.entries.len()));
        for entry in &file.entries {
            let range = match (entry.start_line, entry.end_line) {
                (Some(s), Some(e)) => format!("L{s}-{e}"),
                (Some(s), None) => format!("L{s}"),
                _ => "L?".to_string(),
            };
            out.push_str(&format!(
                "  {range:<12} {:<10} {}\n",
                entry.kind.as_str(),
                entry.name
            ));
        }
    }
    out
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let bytes = haystack.as_bytes();
    let mut search_from = 0;
    while let Some(rel_idx) = haystack[search_from..].find(needle) {
        let start = search_from + rel_idx;
        let end = start + needle.len();
        let before_ok = start == 0 || !is_word_byte(bytes[start - 1]);
        let after_ok = end == bytes.len() || !is_word_byte(bytes[end]);
        if before_ok && after_ok {
            return true;
        }
        search_from = end;
    }
    false
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
