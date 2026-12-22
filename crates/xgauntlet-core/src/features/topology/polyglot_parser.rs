//! Polyglot source parser for TypeScript/JS, Python, Go, and Java with line spans and signatures.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use super::import_resolver::{ImportKind, ImportLanguage, PendingImport};
use super::models::{
    EdgeType, NodeType, TopologyEdge, TopologyError, TopologyGraph, TopologyNode, TopologyOptions,
};

/// Parses a TypeScript/JavaScript source file with path-unique IDs, multi-line imports, and spans.
pub fn parse_ts_file(
    root: &Path,
    file_path: &Path,
    package_map: &BTreeMap<PathBuf, String>,
    options: &TopologyOptions,
    graph: &mut TopologyGraph,
    pending_imports: &mut Vec<PendingImport>,
) -> Result<(), TopologyError> {
    let default_pkg = "web".to_string();
    let pkg_name = find_enclosing_package(file_path, package_map).unwrap_or(&default_pkg);
    let stem = file_stem(file_path, "index");
    let rel_path = path_to_rel_str(root, file_path);

    register_module_node(
        graph,
        &rel_path,
        stem,
        "typescript",
        &format!("{pkg_name}::{stem}"),
        NodeType::Module,
        None,
    );

    let Ok(content) = fs::read_to_string(file_path) else {
        return Ok(());
    };
    let lines: Vec<&str> = content.lines().collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.starts_with("//") {
            i += 1;
            continue;
        }

        if (trimmed.starts_with("import ") || trimmed.starts_with("export "))
            && !trimmed.starts_with("export function ")
            && !trimmed.starts_with("export async function ")
            && !trimmed.starts_with("export class ")
            && !trimmed.starts_with("export interface ")
            && !trimmed.starts_with("export type ")
            && !trimmed.starts_with("export enum ")
            && !trimmed.starts_with("export const ")
        {
            let mut stmt = trimmed.to_string();
            let mut end_idx = i;
            while !stmt.contains(';')
                && !stmt.contains("from ")
                && !has_quoted_literal(&stmt)
                && end_idx + 1 < lines.len()
            {
                end_idx += 1;
                stmt.push(' ');
                stmt.push_str(lines[end_idx].trim());
            }
            if !stmt.contains("from ") && stmt.starts_with("import {") {
                while !stmt.contains("from ") && !stmt.contains(';') && end_idx + 1 < lines.len() {
                    end_idx += 1;
                    stmt.push(' ');
                    stmt.push_str(lines[end_idx].trim());
                }
            }
            for spec in extract_ts_import_specs(&stmt) {
                pending_imports.push(PendingImport {
                    from_node_id: rel_path.clone(),
                    from_rel_path: rel_path.clone(),
                    language: ImportLanguage::TypeScript,
                    spec,
                    kind: ImportKind::Standard,
                });
            }
            i = end_idx + 1;
            continue;
        }

        if trimmed.contains("require(") {
            for part in trimmed.split("require(").skip(1) {
                if let Some(spec) = first_quoted_literal(part) {
                    pending_imports.push(PendingImport {
                        from_node_id: rel_path.clone(),
                        from_rel_path: rel_path.clone(),
                        language: ImportLanguage::TypeScript,
                        spec,
                        kind: ImportKind::Standard,
                    });
                }
            }
        }

        if options.detect_symbols {
            if let Some((name, kind)) = detect_ts_symbol(trimmed) {
                let end_idx = find_brace_end_line(&lines, i);
                register_symbol_node(
                    graph,
                    &rel_path,
                    &name,
                    kind,
                    i + 1,
                    end_idx + 1,
                    clean_signature(trimmed),
                    &mut seen,
                );
            }
        }
        i += 1;
    }

    Ok(())
}

/// Parses a Python source file with path-unique IDs, relative/package imports, and indent spans.
pub fn parse_python_file(
    root: &Path,
    file_path: &Path,
    options: &TopologyOptions,
    graph: &mut TopologyGraph,
    pending_imports: &mut Vec<PendingImport>,
) -> Result<(), TopologyError> {
    let stem = file_stem(file_path, "module");
    let rel_path = path_to_rel_str(root, file_path);
    let legacy_id = rel_path.trim_end_matches(".py").replace('/', ".");

    register_module_node(
        graph,
        &rel_path,
        stem,
        "python",
        &legacy_id,
        NodeType::Module,
        None,
    );

    let Ok(content) = fs::read_to_string(file_path) else {
        return Ok(());
    };
    let lines: Vec<&str> = content.lines().collect();
    let mut seen: HashMap<String, usize> = HashMap::new();

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("from ") {
            if let Some((mod_name, _)) = rest.split_once(" import ") {
                let spec = mod_name.trim();
                if !spec.is_empty() {
                    pending_imports.push(PendingImport {
                        from_node_id: rel_path.clone(),
                        from_rel_path: rel_path.clone(),
                        language: ImportLanguage::Python,
                        spec: spec.to_string(),
                        kind: ImportKind::Standard,
                    });
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("import ") {
            for single in rest.split(',') {
                let target = single.split_whitespace().next().unwrap_or("").trim();
                if !target.is_empty() {
                    pending_imports.push(PendingImport {
                        from_node_id: rel_path.clone(),
                        from_rel_path: rel_path.clone(),
                        language: ImportLanguage::Python,
                        spec: target.to_string(),
                        kind: ImportKind::Standard,
                    });
                }
            }
        }

        if options.detect_symbols {
            if let Some((name, kind)) = detect_python_symbol(trimmed) {
                let end_idx = find_indent_end_line(&lines, idx);
                register_symbol_node(
                    graph,
                    &rel_path,
                    &name,
                    kind,
                    idx + 1,
                    end_idx + 1,
                    clean_signature(trimmed.trim_end_matches(':')),
                    &mut seen,
                );
            }
        }
    }

    Ok(())
}

/// Parses a Go source file with path-unique IDs, single/block imports, and brace spans.
pub fn parse_go_file(
    root: &Path,
    file_path: &Path,
    options: &TopologyOptions,
    graph: &mut TopologyGraph,
    pending_imports: &mut Vec<PendingImport>,
) -> Result<(), TopologyError> {
    let stem = file_stem(file_path, "main");
    let rel_path = path_to_rel_str(root, file_path);
    let parent_dir = file_path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("pkg");

    register_module_node(
        graph,
        &rel_path,
        stem,
        "go",
        &format!("{parent_dir}::{stem}"),
        NodeType::Module,
        None,
    );

    let Ok(content) = fs::read_to_string(file_path) else {
        return Ok(());
    };
    let lines: Vec<&str> = content.lines().collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut in_import_block = false;

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }

        if !in_import_block {
            if let Some(rest) = trimmed.strip_prefix("import ") {
                let rest = rest.trim();
                if rest.starts_with('(') {
                    in_import_block = !rest.contains(')');
                }
                if let Some(spec) = first_quoted_literal(rest) {
                    pending_imports.push(PendingImport {
                        from_node_id: rel_path.clone(),
                        from_rel_path: rel_path.clone(),
                        language: ImportLanguage::Go,
                        spec,
                        kind: ImportKind::Standard,
                    });
                }
                continue;
            }
        } else {
            if trimmed.starts_with(')') {
                in_import_block = false;
                continue;
            }
            if let Some(spec) = first_quoted_literal(trimmed) {
                pending_imports.push(PendingImport {
                    from_node_id: rel_path.clone(),
                    from_rel_path: rel_path.clone(),
                    language: ImportLanguage::Go,
                    spec,
                    kind: ImportKind::Standard,
                });
            }
            if trimmed.contains(')') {
                in_import_block = false;
            }
            continue;
        }

        if options.detect_symbols {
            if let Some((name, kind)) = detect_go_symbol(trimmed) {
                let end_idx = find_brace_end_line(&lines, idx);
                register_symbol_node(
                    graph,
                    &rel_path,
                    &name,
                    kind,
                    idx + 1,
                    end_idx + 1,
                    clean_signature(trimmed),
                    &mut seen,
                );
            }
        }
    }

    Ok(())
}

/// Parses a Java source file with path-unique IDs, package metadata, imports, and brace spans.
pub fn parse_java_file(
    root: &Path,
    file_path: &Path,
    options: &TopologyOptions,
    graph: &mut TopologyGraph,
    pending_imports: &mut Vec<PendingImport>,
) -> Result<(), TopologyError> {
    let rel_path = path_to_rel_str(root, file_path);
    let file_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&rel_path)
        .to_string();

    let Ok(content) = fs::read_to_string(file_path) else {
        register_module_node(
            graph,
            &rel_path,
            &file_name,
            "java",
            &format!("java::{rel_path}"),
            NodeType::File,
            None,
        );
        return Ok(());
    };

    let package_name = content.lines().find_map(|l| {
        l.trim()
            .strip_prefix("package ")
            .map(|r| r.trim_end_matches(';').trim().to_string())
    });

    register_module_node(
        graph,
        &rel_path,
        &file_name,
        "java",
        &format!("java::{rel_path}"),
        NodeType::File,
        package_name.as_deref(),
    );

    let lines: Vec<&str> = content.lines().collect();
    let mut seen: HashMap<String, usize> = HashMap::new();

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("import ") {
            let spec = rest
                .strip_prefix("static ")
                .unwrap_or(rest)
                .trim_end_matches(';')
                .trim();
            if !spec.is_empty() {
                pending_imports.push(PendingImport {
                    from_node_id: rel_path.clone(),
                    from_rel_path: rel_path.clone(),
                    language: ImportLanguage::Java,
                    spec: spec.to_string(),
                    kind: ImportKind::Standard,
                });
            }
            continue;
        }

        if options.detect_symbols {
            if let Some((name, kind)) = detect_java_symbol(trimmed) {
                let end_idx = find_brace_end_line(&lines, idx);
                register_symbol_node(
                    graph,
                    &rel_path,
                    &name,
                    kind,
                    idx + 1,
                    end_idx + 1,
                    clean_signature(trimmed),
                    &mut seen,
                );
            }
        }
    }

    Ok(())
}

fn register_module_node(
    graph: &mut TopologyGraph,
    rel_path: &str,
    name: &str,
    language: &str,
    legacy_id: &str,
    node_type: NodeType,
    package_name: Option<&str>,
) {
    let mut node = TopologyNode::new(rel_path, name, node_type, rel_path)
        .with_metadata("language", language)
        .with_metadata("legacy_id", legacy_id);
    if let Some(pkg) = package_name {
        if !pkg.is_empty() {
            node.metadata
                .insert("package_name".to_string(), pkg.to_string());
        }
    }
    graph.add_node(node);
}

#[allow(clippy::too_many_arguments)]
fn register_symbol_node(
    graph: &mut TopologyGraph,
    rel_path: &str,
    name: &str,
    node_type: NodeType,
    start_line: usize,
    end_line: usize,
    signature: String,
    seen: &mut HashMap<String, usize>,
) {
    let count = seen.entry(name.to_string()).or_insert(0);
    let sym_id = if *count == 0 {
        format!("{rel_path}::{name}")
    } else {
        format!("{rel_path}::{name}@{start_line}")
    };
    *count += 1;

    let node = TopologyNode::new(&sym_id, name, node_type, rel_path)
        .with_span(start_line, end_line)
        .with_signature(signature);
    graph.add_node(node);
    graph.add_edge(TopologyEdge::new(rel_path, sym_id, EdgeType::Defines));
}

fn detect_ts_symbol(trimmed: &str) -> Option<(String, NodeType)> {
    let clean = trimmed
        .strip_prefix("export default ")
        .or_else(|| trimmed.strip_prefix("export "))
        .unwrap_or(trimmed);
    let clean = clean.strip_prefix("async ").unwrap_or(clean);
    if let Some(name) = clean.strip_prefix("function ").and_then(leading_ident) {
        return Some((name, NodeType::Function));
    }
    if let Some(name) = clean
        .strip_prefix("class ")
        .or_else(|| clean.strip_prefix("abstract class "))
        .and_then(leading_ident)
    {
        return Some((name, NodeType::Class));
    }
    if let Some(name) = clean.strip_prefix("interface ").and_then(leading_ident) {
        return Some((name, NodeType::Interface));
    }
    if let Some(name) = clean
        .strip_prefix("enum ")
        .or_else(|| clean.strip_prefix("type "))
        .and_then(leading_ident)
    {
        return Some((name, NodeType::Struct));
    }
    if let Some(rest) = clean.strip_prefix("const ") {
        if rest.contains("=>") {
            return leading_ident(rest).map(|n| (n, NodeType::Function));
        }
    }
    None
}

fn detect_python_symbol(trimmed: &str) -> Option<(String, NodeType)> {
    if let Some(name) = trimmed.strip_prefix("class ").and_then(leading_ident) {
        return Some((name, NodeType::Class));
    }
    if let Some(name) = trimmed
        .strip_prefix("async def ")
        .or_else(|| trimmed.strip_prefix("def "))
        .and_then(leading_ident)
    {
        return Some((name, NodeType::Function));
    }
    None
}

fn detect_go_symbol(trimmed: &str) -> Option<(String, NodeType)> {
    if let Some(rest) = trimmed.strip_prefix("func ") {
        let rest = rest.trim_start();
        let after_recv = if rest.starts_with('(') {
            rest.split_once(')').map(|(_, r)| r.trim_start())?
        } else {
            rest
        };
        return leading_ident(after_recv).map(|n| (n, NodeType::Function));
    }
    if let Some(rest) = trimmed.strip_prefix("type ") {
        let name = leading_ident(rest)?;
        let kind = if rest.contains(" interface") {
            NodeType::Interface
        } else {
            NodeType::Struct
        };
        return Some((name, kind));
    }
    None
}

fn detect_java_symbol(trimmed: &str) -> Option<(String, NodeType)> {
    for (kw, kind) in [
        ("interface ", NodeType::Interface),
        ("class ", NodeType::Class),
        ("enum ", NodeType::Struct),
        ("record ", NodeType::Struct),
    ] {
        if trimmed.contains(kw)
            && (trimmed.starts_with("public ")
                || trimmed.starts_with("private ")
                || trimmed.starts_with("protected ")
                || trimmed.starts_with("abstract ")
                || trimmed.starts_with("final ")
                || trimmed.starts_with("sealed ")
                || trimmed.starts_with(kw))
        {
            if let Some(name) = trimmed.split(kw).nth(1).and_then(leading_ident) {
                return Some((name, kind));
            }
        }
    }
    // Java method declaration ending in '{' and containing '('
    if trimmed.contains('(')
        && trimmed.contains(')')
        && trimmed.ends_with('{')
        && !trimmed.starts_with("if ")
        && !trimmed.starts_with("for ")
        && !trimmed.starts_with("while ")
        && !trimmed.starts_with("switch ")
        && !trimmed.starts_with("catch ")
    {
        let before_paren = trimmed.split('(').next()?.trim();
        let method_name = before_paren.split_whitespace().last()?;
        if !method_name.is_empty() && method_name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return Some((method_name.to_string(), NodeType::Function));
        }
    }
    None
}

fn extract_ts_import_specs(stmt: &str) -> Vec<String> {
    let mut specs = Vec::new();
    if stmt.contains("from ") {
        for part in stmt.split("from ").skip(1) {
            if let Some(spec) = first_quoted_literal(part) {
                specs.push(spec);
            }
        }
    } else if stmt.starts_with("import ") {
        if let Some(spec) = first_quoted_literal(stmt) {
            specs.push(spec);
        }
    }
    specs
}

fn find_brace_end_line(lines: &[&str], start_idx: usize) -> usize {
    let mut depth: isize = 0;
    let mut seen_open = false;
    for (idx, line) in lines.iter().enumerate().skip(start_idx) {
        let code = line.split("//").next().unwrap_or("");
        let opens = code.chars().filter(|&c| c == '{').count() as isize;
        let closes = code.chars().filter(|&c| c == '}').count() as isize;
        if opens > 0 {
            seen_open = true;
        }
        depth += opens - closes;
        if seen_open && depth <= 0 {
            return idx;
        }
        if !seen_open && code.trim().ends_with(';') {
            return idx;
        }
    }
    start_idx
}

fn find_indent_end_line(lines: &[&str], start_idx: usize) -> usize {
    let base_indent = lines[start_idx]
        .chars()
        .take_while(|c| c.is_whitespace())
        .count();
    let mut last_non_empty = start_idx;
    for (idx, line) in lines.iter().enumerate().skip(start_idx + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.chars().take_while(|c| c.is_whitespace()).count();
        if indent <= base_indent {
            break;
        }
        last_non_empty = idx;
    }
    last_non_empty
}

fn leading_ident(s: &str) -> Option<String> {
    let ident: String = s
        .trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if ident.is_empty() {
        None
    } else {
        Some(ident)
    }
}

fn has_quoted_literal(s: &str) -> bool {
    first_quoted_literal(s).is_some()
}

fn first_quoted_literal(s: &str) -> Option<String> {
    let idx = s.find(['"', '\''])?;
    let quote = s.as_bytes()[idx] as char;
    let rest = &s[idx + 1..];
    let end = rest.find(quote)?;
    Some(rest[..end].to_string())
}

fn clean_signature(line: &str) -> String {
    let trimmed = line.split('{').next().unwrap_or(line).trim();
    let trimmed = trimmed.trim_end_matches(';').trim();
    if trimmed.len() > 100 {
        format!("{}...", &trimmed[..97])
    } else {
        trimmed.to_string()
    }
}

fn file_stem<'a>(path: &'a Path, fallback: &'a str) -> &'a str {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(fallback)
}

fn find_enclosing_package<'a>(
    file_path: &Path,
    package_map: &'a BTreeMap<PathBuf, String>,
) -> Option<&'a String> {
    package_map
        .iter()
        .filter(|(dir, _)| file_path.starts_with(dir))
        .max_by_key(|(dir, _)| dir.as_os_str().len())
        .map(|(_, name)| name)
}

fn path_to_rel_str(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
