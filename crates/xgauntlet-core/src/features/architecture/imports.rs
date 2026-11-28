//! Deterministic polyglot internal import fan-out extraction.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::sloc::{strip_comments_preserving_lines, strip_rust_cfg_test};

/// Extracts sorted, unique internal module imports across Rust, TS/JS, Python, Go, and Java.
pub fn extract_internal_imports(
    workspace_root: &Path,
    rel_path: &str,
    content: &str,
) -> Vec<String> {
    let ext = rel_path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let without_tests = if ext == "rs" {
        strip_rust_cfg_test(content)
    } else {
        content.to_string()
    };
    let cleaned = strip_comments_preserving_lines(&ext, &without_tests);
    let mut set = BTreeSet::new();

    match ext.as_str() {
        "rs" => collect_rust_internal_imports(&cleaned, &mut set),
        "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => {
            collect_ts_internal_imports(&cleaned, &mut set);
        }
        "py" => collect_python_internal_imports(workspace_root, rel_path, &cleaned, &mut set),
        "go" => collect_go_internal_imports(workspace_root, rel_path, &cleaned, &mut set),
        "java" => collect_java_internal_imports(&cleaned, &mut set),
        _ => {}
    }

    set.into_iter().collect()
}

fn collect_rust_internal_imports(cleaned: &str, out: &mut BTreeSet<String>) {
    let mut current = String::new();
    let mut collecting = false;

    for raw_line in cleaned.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !collecting {
            let stmt = trimmed
                .strip_prefix("pub(crate) ")
                .or_else(|| trimmed.strip_prefix("pub(super) "))
                .or_else(|| trimmed.strip_prefix("pub "))
                .unwrap_or(trimmed);
            if let Some(rest) = stmt.strip_prefix("use ") {
                collecting = true;
                current.clear();
                current.push_str(rest);
            }
        } else {
            current.push(' ');
            current.push_str(trimmed);
        }

        if collecting && current.contains(';') {
            let stmt = current.split(';').next().unwrap_or("").trim().to_string();
            collecting = false;
            current.clear();
            for path in expand_rust_use_tree(&stmt) {
                if let Some(norm) = normalize_rust_internal_module(&path) {
                    out.insert(norm);
                }
            }
        }
    }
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
                } else if item.contains('{') || item.contains("::") {
                    let combined = if prefix.is_empty() {
                        item.to_string()
                    } else {
                        format!("{prefix}::{item}")
                    };
                    results.extend(expand_rust_use_tree(&combined));
                } else if matches!(prefix, "crate" | "super" | "self" | "") {
                    let combined = if prefix.is_empty() {
                        item.to_string()
                    } else {
                        format!("{prefix}::{item}")
                    };
                    results.push(combined);
                } else {
                    // Leaf symbol(s) inside `prefix::{fn_a, TypeB}` belong to owning module `prefix`
                    results.push(prefix.to_string());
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

fn normalize_rust_internal_module(raw: &str) -> Option<String> {
    let no_alias = raw.split(" as ").next().unwrap_or(raw).trim();
    if !(no_alias.starts_with("crate::")
        || no_alias.starts_with("super::")
        || no_alias.starts_with("self::"))
    {
        return None;
    }
    let mut segs: Vec<&str> = no_alias.split("::").filter(|s| !s.is_empty()).collect();
    if segs.len() <= 1 {
        return None;
    }
    if segs.last().is_some_and(|s| *s == "*" || *s == "self") {
        segs.pop();
    }
    while segs.len() > 2
        && segs
            .last()
            .and_then(|s| s.chars().next())
            .is_some_and(|c| c.is_ascii_uppercase())
    {
        segs.pop();
    }
    if segs.len() == 2
        && segs[1]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_uppercase())
    {
        return Some(segs[0].to_string());
    }
    Some(segs.join("::"))
}

fn collect_ts_internal_imports(cleaned: &str, out: &mut BTreeSet<String>) {
    let mut buf = String::new();
    for line in cleaned.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        buf.push(' ');
        buf.push_str(t);
        if t.ends_with(';') || (!t.starts_with("import ") && !t.starts_with("export ")) {
            extract_ts_specs_from_stmt(&buf, out);
            buf.clear();
        }
    }
    if !buf.is_empty() {
        extract_ts_specs_from_stmt(&buf, out);
    }
}

fn extract_ts_specs_from_stmt(stmt: &str, out: &mut BTreeSet<String>) {
    let trimmed = stmt.trim();
    if (trimmed.contains("import ") || trimmed.contains("export ")) && trimmed.contains("from ") {
        for part in trimmed.split("from ").skip(1) {
            if let Some(spec) = first_quoted_literal(part) {
                if let Some(norm) = normalize_ts_internal_spec(&spec) {
                    out.insert(norm);
                }
            }
        }
    } else if trimmed.starts_with("import ") {
        if let Some(spec) = first_quoted_literal(trimmed) {
            if let Some(norm) = normalize_ts_internal_spec(&spec) {
                out.insert(norm);
            }
        }
    }
    for part in trimmed.split("require(").skip(1) {
        if let Some(spec) = first_quoted_literal(part) {
            if let Some(norm) = normalize_ts_internal_spec(&spec) {
                out.insert(norm);
            }
        }
    }
}

fn normalize_ts_internal_spec(spec: &str) -> Option<String> {
    let s = spec.trim();
    if !(s.starts_with("./")
        || s.starts_with("../")
        || s.starts_with("@/")
        || s.starts_with("~/")
        || s.starts_with('#'))
    {
        return None;
    }
    let no_ext = s
        .strip_suffix(".tsx")
        .or_else(|| s.strip_suffix(".ts"))
        .or_else(|| s.strip_suffix(".jsx"))
        .or_else(|| s.strip_suffix(".js"))
        .or_else(|| s.strip_suffix(".mjs"))
        .or_else(|| s.strip_suffix(".cjs"))
        .unwrap_or(s);
    Some(no_ext.strip_suffix("/index").unwrap_or(no_ext).to_string())
}

fn collect_python_internal_imports(
    workspace_root: &Path,
    rel_path: &str,
    cleaned: &str,
    out: &mut BTreeSet<String>,
) {
    let file_parent = workspace_root
        .join(rel_path)
        .parent()
        .map(|p| p.to_path_buf());
    for line in cleaned.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("from ") {
            if let Some((pkg, _)) = rest.split_once(" import ") {
                let pkg = pkg.trim();
                if !pkg.is_empty()
                    && (pkg.starts_with('.')
                        || python_pkg_exists_locally(workspace_root, file_parent.as_deref(), pkg))
                {
                    out.insert(pkg.to_string());
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("import ") {
            for part in rest.split(',') {
                let pkg = part.split_whitespace().next().unwrap_or("").trim();
                if !pkg.is_empty()
                    && python_pkg_exists_locally(workspace_root, file_parent.as_deref(), pkg)
                {
                    out.insert(pkg.to_string());
                }
            }
        }
    }
}

fn python_pkg_exists_locally(workspace_root: &Path, file_parent: Option<&Path>, pkg: &str) -> bool {
    let first_seg = pkg.split('.').next().unwrap_or("");
    if first_seg.is_empty() {
        return false;
    }
    let mut roots = vec![workspace_root.to_path_buf(), workspace_root.join("src")];
    if let Some(parent) = file_parent {
        roots.push(parent.to_path_buf());
    }
    roots
        .into_iter()
        .any(|r| r.join(format!("{first_seg}.py")).is_file() || r.join(first_seg).is_dir())
}

fn collect_go_internal_imports(
    workspace_root: &Path,
    rel_path: &str,
    cleaned: &str,
    out: &mut BTreeSet<String>,
) {
    let mod_name = find_go_module_name(workspace_root, rel_path);
    let mut in_block = false;
    for line in cleaned.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !in_block {
            if let Some(rest) = trimmed.strip_prefix("import ") {
                let rest = rest.trim();
                if rest.starts_with('(') {
                    in_block = !rest.contains(')');
                    if let Some(spec) = first_quoted_literal(rest) {
                        if is_go_internal_import(&spec, mod_name.as_deref()) {
                            out.insert(spec);
                        }
                    }
                } else if let Some(spec) = first_quoted_literal(rest) {
                    if is_go_internal_import(&spec, mod_name.as_deref()) {
                        out.insert(spec);
                    }
                }
            }
        } else {
            if trimmed.starts_with(')') {
                in_block = false;
                continue;
            }
            if let Some(spec) = first_quoted_literal(trimmed) {
                if is_go_internal_import(&spec, mod_name.as_deref()) {
                    out.insert(spec);
                }
            }
            if trimmed.contains(')') {
                in_block = false;
            }
        }
    }
}

fn find_go_module_name(workspace_root: &Path, rel_path: &str) -> Option<String> {
    let mut curr = workspace_root
        .join(rel_path)
        .parent()
        .map(|p| p.to_path_buf());
    while let Some(dir) = curr {
        let gomod = dir.join("go.mod");
        if gomod.is_file() {
            if let Ok(text) = fs::read_to_string(&gomod) {
                for line in text.lines() {
                    if let Some(rest) = line.trim().strip_prefix("module ") {
                        let m = rest.trim();
                        if !m.is_empty() {
                            return Some(m.to_string());
                        }
                    }
                }
            }
        }
        if dir == workspace_root {
            break;
        }
        curr = dir.parent().map(|p| p.to_path_buf());
    }
    let root_gomod = workspace_root.join("go.mod");
    if root_gomod.is_file() {
        if let Ok(text) = fs::read_to_string(root_gomod) {
            for line in text.lines() {
                if let Some(rest) = line.trim().strip_prefix("module ") {
                    let m = rest.trim();
                    if !m.is_empty() {
                        return Some(m.to_string());
                    }
                }
            }
        }
    }
    None
}

fn is_go_internal_import(spec: &str, mod_name: Option<&str>) -> bool {
    if spec.starts_with("./") || spec.starts_with("../") {
        return true;
    }
    let Some(m) = mod_name else {
        return false;
    };
    spec == m || spec.starts_with(&format!("{m}/"))
}

fn collect_java_internal_imports(cleaned: &str, out: &mut BTreeSet<String>) {
    let mut pkg_prefix: Option<String> = None;
    for line in cleaned.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("package ") {
            let pkg = rest.trim_end_matches(';').trim();
            let segs: Vec<&str> = pkg.split('.').filter(|s| !s.is_empty()).collect();
            if segs.len() >= 2 {
                pkg_prefix = Some(format!("{}.{}", segs[0], segs[1]));
            } else if segs.len() == 1 {
                pkg_prefix = Some(segs[0].to_string());
            }
            break;
        }
    }
    let Some(prefix) = pkg_prefix else {
        return;
    };
    for line in cleaned.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("import ") {
            let clean = rest
                .strip_prefix("static ")
                .unwrap_or(rest)
                .trim_end_matches(';')
                .trim();
            if clean.starts_with(&format!("{prefix}."))
                && !clean.starts_with("java.")
                && !clean.starts_with("javax.")
                && !clean.starts_with("jakarta.")
            {
                out.insert(clean.to_string());
            }
        }
    }
}

fn first_quoted_literal(s: &str) -> Option<String> {
    let quote_idx = s.find(['"', '\''])?;
    let quote_char = s.as_bytes()[quote_idx] as char;
    let rest = &s[quote_idx + 1..];
    let end = rest.find(quote_char)?;
    Some(rest[..end].to_string())
}
