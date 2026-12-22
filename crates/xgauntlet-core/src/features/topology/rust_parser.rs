//! Rust file parser extracting path-unique module nodes, imports, symbols, and line spans.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use super::import_resolver::{ImportKind, ImportLanguage, PendingImport};
use super::models::{
    EdgeType, NodeType, TopologyEdge, TopologyGraph, TopologyNode, TopologyOptions,
};
use super::rust_ast::{extract_brace_body, parse_enum_variants, parse_struct_fields};

/// Parses a single Rust source file into path-unique nodes, spans, trait impls, and pending imports.
pub fn parse_rust_file(
    root: &Path,
    file_path: &Path,
    package_map: &BTreeMap<PathBuf, String>,
    options: &TopologyOptions,
    graph: &mut TopologyGraph,
    trait_impls: &mut Vec<(String, String)>,
    pending_imports: &mut Vec<PendingImport>,
) -> Result<(), super::models::TopologyError> {
    let default_pkg = "crate".to_string();
    let (pkg_name, pkg_rel_dir) = find_enclosing_package_info(root, file_path, package_map)
        .unwrap_or((&default_pkg, String::new()));

    let stem = file_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("mod");
    let rel_path = path_to_rel_str(root, file_path);
    let legacy_id = format!("{pkg_name}::{stem}");
    let module_path = compute_rust_module_path(pkg_name, &pkg_rel_dir, &rel_path);

    let mod_node = TopologyNode::new(&rel_path, stem, NodeType::Module, &rel_path)
        .with_metadata("language", "rust")
        .with_metadata("legacy_id", legacy_id)
        .with_metadata("module_path", module_path);
    graph.add_node(mod_node);

    let content = match fs::read_to_string(file_path) {
        Ok(c) => c,
        Err(_) => return Ok(()),
    };

    let is_domain_file = rel_path.ends_with("models.rs")
        || rel_path.contains("/models/")
        || rel_path.contains("\\models\\");

    let lines: Vec<&str> = content.lines().collect();
    let mut seen_symbols: HashMap<String, usize> = HashMap::new();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();

        // Skip single-line comments
        if trimmed.starts_with("//") {
            i += 1;
            continue;
        }

        // mod foo;
        if let Some(mod_name) = extract_mod_decl(trimmed) {
            pending_imports.push(PendingImport {
                from_node_id: rel_path.clone(),
                from_rel_path: rel_path.clone(),
                language: ImportLanguage::Rust,
                spec: mod_name,
                kind: ImportKind::RustMod,
            });
            i += 1;
            continue;
        }

        // Multi-line or single-line `use ...;`
        if let Some(use_rest) = strip_use_prefix(trimmed) {
            let mut stmt = use_rest.to_string();
            let mut end_idx = i;
            while !stmt.contains(';') && end_idx + 1 < lines.len() {
                end_idx += 1;
                stmt.push(' ');
                stmt.push_str(lines[end_idx].trim());
            }
            if let Some(clean_stmt) = stmt.split(';').next() {
                for expanded in expand_rust_use_tree(clean_stmt.trim()) {
                    if expanded.starts_with("crate::")
                        || expanded.starts_with("super::")
                        || expanded.starts_with("self::")
                    {
                        pending_imports.push(PendingImport {
                            from_node_id: rel_path.clone(),
                            from_rel_path: rel_path.clone(),
                            language: ImportLanguage::Rust,
                            spec: expanded,
                            kind: ImportKind::RustUse,
                        });
                    }
                }
            }
            i = end_idx + 1;
            continue;
        }

        if options.detect_symbols {
            if let Some((fn_name, end_idx, sig)) = parse_rust_fn(&lines, i) {
                add_symbol(
                    graph,
                    &rel_path,
                    &fn_name,
                    NodeType::Function,
                    i + 1,
                    end_idx + 1,
                    sig,
                    false,
                    &mut seen_symbols,
                    None,
                );
                i += 1;
                continue;
            }

            if let Some(st_name) = extract_type_decl(trimmed, "struct ") {
                let (fields, end_idx) = if !trimmed.ends_with(';') || trimmed.contains('{') {
                    let (body, next_idx) = extract_brace_body(&lines, i);
                    (parse_struct_fields(&body), next_idx)
                } else {
                    (Vec::new(), i)
                };
                let mut extra = Vec::new();
                if !fields.is_empty() {
                    extra.push(("fields", fields.join(",")));
                }
                add_symbol(
                    graph,
                    &rel_path,
                    &st_name,
                    NodeType::Struct,
                    i + 1,
                    end_idx + 1,
                    clean_signature(trimmed),
                    is_domain_file,
                    &mut seen_symbols,
                    Some(extra),
                );
                i = end_idx + 1;
                continue;
            }

            if let Some(en_name) = extract_type_decl(trimmed, "enum ") {
                let (variants, end_idx) = if !trimmed.ends_with(';') || trimmed.contains('{') {
                    let (body, next_idx) = extract_brace_body(&lines, i);
                    (parse_enum_variants(&body), next_idx)
                } else {
                    (Vec::new(), i)
                };
                let mut extra = vec![("is_enum", "true".to_string())];
                if !variants.is_empty() {
                    extra.push(("variants", variants.join(",")));
                }
                add_symbol(
                    graph,
                    &rel_path,
                    &en_name,
                    NodeType::Struct,
                    i + 1,
                    end_idx + 1,
                    clean_signature(trimmed),
                    is_domain_file,
                    &mut seen_symbols,
                    Some(extra),
                );
                i = end_idx + 1;
                continue;
            }

            if let Some(tr_name) = extract_type_decl(trimmed, "trait ") {
                let end_idx = find_rust_item_end(&lines, i);
                add_symbol(
                    graph,
                    &rel_path,
                    &tr_name,
                    NodeType::Interface,
                    i + 1,
                    end_idx + 1,
                    clean_signature(trimmed),
                    is_domain_file,
                    &mut seen_symbols,
                    None,
                );
                i += 1;
                continue;
            }

            if let Some((target_name, trait_name)) = parse_trait_impl(trimmed) {
                trait_impls.push((target_name, trait_name));
            }
        }

        i += 1;
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn add_symbol(
    graph: &mut TopologyGraph,
    rel_path: &str,
    name: &str,
    node_type: NodeType,
    start_line: usize,
    end_line: usize,
    signature: String,
    is_domain: bool,
    seen: &mut HashMap<String, usize>,
    extra_meta: Option<Vec<(&str, String)>>,
) {
    let count = seen.entry(name.to_string()).or_insert(0);
    let sym_id = if *count == 0 {
        format!("{rel_path}::{name}")
    } else {
        format!("{rel_path}::{name}@{start_line}")
    };
    *count += 1;

    let mut node = TopologyNode::new(&sym_id, name, node_type, rel_path)
        .with_span(start_line, end_line)
        .with_signature(signature);
    if is_domain {
        node.metadata
            .insert("is_domain_model".to_string(), "true".to_string());
    }
    if let Some(meta) = extra_meta {
        for (k, v) in meta {
            node.metadata.insert(k.to_string(), v);
        }
    }
    graph.add_node(node);
    graph.add_edge(TopologyEdge::new(rel_path, sym_id, EdgeType::Defines));
}

fn extract_mod_decl(trimmed: &str) -> Option<String> {
    if !trimmed.ends_with(';') {
        return None;
    }
    let rest = trimmed
        .strip_prefix("pub(crate) mod ")
        .or_else(|| trimmed.strip_prefix("pub(super) mod "))
        .or_else(|| trimmed.strip_prefix("pub mod "))
        .or_else(|| trimmed.strip_prefix("mod "))?;
    let name = rest.trim_end_matches(';').trim();
    if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        Some(name.to_string())
    } else {
        None
    }
}

fn strip_use_prefix(trimmed: &str) -> Option<&str> {
    let without_vis = trimmed
        .strip_prefix("pub(crate) ")
        .or_else(|| trimmed.strip_prefix("pub(super) "))
        .or_else(|| trimmed.strip_prefix("pub "))
        .unwrap_or(trimmed);
    without_vis.strip_prefix("use ")
}

fn expand_rust_use_tree(expr: &str) -> Vec<String> {
    let trimmed = expr.trim();
    if let Some(open_idx) = trimmed.find('{') {
        let prefix = trimmed[..open_idx].trim().trim_end_matches("::");
        if let Some(close_idx) = trimmed.rfind('}') {
            let inner = &trimmed[open_idx + 1..close_idx];
            let mut results = Vec::new();
            for item in split_top_level_commas(inner) {
                let item = item.trim();
                if item.is_empty() {
                    continue;
                }
                if item == "self" {
                    if !prefix.is_empty() {
                        results.push(prefix.to_string());
                    }
                } else {
                    let combined = if prefix.is_empty() {
                        item.to_string()
                    } else {
                        format!("{prefix}::{item}")
                    };
                    if item.contains('{') {
                        results.extend(expand_rust_use_tree(&combined));
                    } else {
                        results.push(combined);
                    }
                }
            }
            return results;
        }
    }
    vec![trimmed.to_string()]
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&s[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    parts.push(&s[start..]);
    parts
}

fn parse_rust_fn(lines: &[&str], start_idx: usize) -> Option<(String, usize, String)> {
    let trimmed = lines[start_idx].trim();
    let after_vis = trimmed
        .strip_prefix("pub(crate) ")
        .or_else(|| trimmed.strip_prefix("pub(super) "))
        .or_else(|| trimmed.strip_prefix("pub "))
        .unwrap_or(trimmed);
    let after_qual = after_vis
        .strip_prefix("const ")
        .or_else(|| after_vis.strip_prefix("async "))
        .or_else(|| after_vis.strip_prefix("unsafe "))
        .unwrap_or(after_vis);
    let after_qual = after_qual
        .strip_prefix("async ")
        .or_else(|| after_qual.strip_prefix("unsafe "))
        .unwrap_or(after_qual);
    let rest = after_qual.strip_prefix("fn ")?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() {
        return None;
    }
    let end_idx = find_rust_item_end(lines, start_idx);
    Some((name, end_idx, clean_signature(trimmed)))
}

fn extract_type_decl(trimmed: &str, keyword: &str) -> Option<String> {
    if trimmed.contains("fn ") {
        return None;
    }
    let after_vis = trimmed
        .strip_prefix("pub(crate) ")
        .or_else(|| trimmed.strip_prefix("pub(super) "))
        .or_else(|| trimmed.strip_prefix("pub "))
        .unwrap_or(trimmed);
    let rest = after_vis.strip_prefix(keyword)?;
    let ident: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if ident.is_empty() {
        None
    } else {
        Some(ident)
    }
}

fn parse_trait_impl(trimmed: &str) -> Option<(String, String)> {
    if !trimmed.starts_with("impl ") || !trimmed.contains(" for ") {
        return None;
    }
    let after_impl = trimmed.strip_prefix("impl")?.trim();
    let without_generics = if after_impl.starts_with('<') {
        after_impl
            .split_once('>')
            .map(|(_, r)| r.trim())
            .unwrap_or(after_impl)
    } else {
        after_impl
    };
    let (raw_trait, raw_target) = without_generics.split_once(" for ")?;
    let trait_name = raw_trait
        .split(['<', ' '])
        .next()
        .unwrap_or(raw_trait)
        .rsplit("::")
        .next()
        .unwrap_or(raw_trait)
        .trim();
    let target_name = raw_target
        .split(['<', '{', ' '])
        .next()
        .unwrap_or(raw_target)
        .rsplit("::")
        .next()
        .unwrap_or(raw_target)
        .trim();
    if trait_name.is_empty() || target_name.is_empty() {
        None
    } else {
        Some((target_name.to_string(), trait_name.to_string()))
    }
}

fn find_rust_item_end(lines: &[&str], start_idx: usize) -> usize {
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

fn clean_signature(line: &str) -> String {
    let trimmed = line.split('{').next().unwrap_or(line).trim();
    let trimmed = trimmed.trim_end_matches(';').trim();
    if trimmed.len() > 100 {
        format!("{}...", &trimmed[..97])
    } else {
        trimmed.to_string()
    }
}

fn compute_rust_module_path(pkg_name: &str, pkg_rel_dir: &str, rel_path: &str) -> String {
    let within_pkg = if !pkg_rel_dir.is_empty() {
        rel_path
            .strip_prefix(&format!("{pkg_rel_dir}/"))
            .unwrap_or(rel_path)
    } else {
        rel_path
    };
    let within_src = within_pkg.strip_prefix("src/").unwrap_or(within_pkg);
    let no_ext = within_src.strip_suffix(".rs").unwrap_or(within_src);
    let mod_rel = no_ext
        .strip_suffix("/mod")
        .or_else(|| {
            if no_ext == "lib" || no_ext == "main" {
                Some("")
            } else {
                None
            }
        })
        .unwrap_or(no_ext);
    if mod_rel.is_empty() {
        pkg_name.to_string()
    } else {
        format!("{pkg_name}::{}", mod_rel.replace('/', "::"))
    }
}

fn find_enclosing_package_info<'a>(
    root: &Path,
    file_path: &Path,
    package_map: &'a BTreeMap<PathBuf, String>,
) -> Option<(&'a String, String)> {
    let mut best: Option<(&'a String, &PathBuf)> = None;
    for (dir, name) in package_map {
        if file_path.starts_with(dir)
            && best
                .as_ref()
                .is_none_or(|(_, b)| dir.as_os_str().len() > b.as_os_str().len())
        {
            best = Some((name, dir));
        }
    }
    best.map(|(name, dir)| {
        let rel = dir
            .strip_prefix(root)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        (name, rel)
    })
}

fn path_to_rel_str(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
