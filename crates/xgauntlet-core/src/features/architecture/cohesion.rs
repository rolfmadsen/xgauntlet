//! Deterministic polyglot LCOM4 cohesion cluster analysis and structural metrics facade.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::imports::extract_internal_imports;
use super::models::{CohesionCluster, StructuralMetrics};
use super::sloc::{count_production_sloc, strip_comments_preserving_lines, strip_rust_cfg_test};

struct CodeUnit {
    name: String,
    owner_type: Option<String>,
    body_idents: BTreeSet<String>,
    shared_keys: BTreeSet<String>,
}

/// Computes Production SLOC, Internal Import Fan-Out, and LCOM4 Cohesion Clusters for a source file.
pub fn analyze_file_structure(
    workspace_root: &Path,
    rel_path: &str,
    content: &str,
) -> StructuralMetrics {
    let production_sloc = count_production_sloc(rel_path, content);
    let internal_imports = extract_internal_imports(workspace_root, rel_path, content);
    let cohesion_clusters = extract_cohesion_clusters(rel_path, content);
    StructuralMetrics {
        production_sloc,
        internal_imports,
        cohesion_clusters,
    }
}

/// Extracts LCOM4 connected responsibility clusters across Rust, TS/JS, Python, Go, and Java.
pub fn extract_cohesion_clusters(rel_path: &str, content: &str) -> Vec<CohesionCluster> {
    let ext = file_ext(rel_path);
    let cleaned = prepare_production_code(&ext, content);
    let masked = blank_string_literals(&ext, &cleaned);

    let units = match ext.as_str() {
        "rs" => extract_rust_units(&masked),
        "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => extract_ts_units(&masked),
        "py" => extract_python_units(&masked),
        "go" => extract_go_units(&masked),
        "java" => extract_java_units(&masked),
        _ => Vec::new(),
    };

    build_lcom4_clusters(&units)
}

fn file_ext(rel_path: &str) -> String {
    rel_path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn prepare_production_code(ext: &str, content: &str) -> String {
    let without_tests = if ext == "rs" {
        strip_rust_cfg_test(content)
    } else {
        content.to_string()
    };
    strip_comments_preserving_lines(ext, &without_tests)
}

// ----------------------------------------------------------------------------
// Polyglot LCOM4 Cohesion Cluster Extractors
// ----------------------------------------------------------------------------

fn blank_string_literals(ext: &str, content: &str) -> String {
    let is_rust = ext == "rs";
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'"' {
            out.push('"');
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                } else if bytes[i] == b'"' {
                    out.push('"');
                    i += 1;
                    break;
                } else {
                    if bytes[i] == b'\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        if !is_rust && (bytes[i] == b'\'' || bytes[i] == b'`') {
            let q = bytes[i];
            out.push(q as char);
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                } else if bytes[i] == q {
                    out.push(q as char);
                    i += 1;
                    break;
                } else {
                    if bytes[i] == b'\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        let ch = content[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn extract_rust_units(code: &str) -> Vec<CodeUnit> {
    let lines: Vec<&str> = code.lines().collect();
    let mut units = Vec::new();
    let mut i = 0;
    let mut depth = 0usize;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if depth == 0 {
            if let Some(target) = parse_rust_impl_target(trimmed) {
                let (body, end_idx) = collect_brace_span(&lines, i);
                let idents = collect_identifiers(&body);
                units.push(CodeUnit {
                    name: format!("impl::{target}"),
                    owner_type: Some(target),
                    body_idents: idents,
                    shared_keys: BTreeSet::new(),
                });
                i = end_idx + 1;
                depth = 0;
                continue;
            }
            if let Some(name) = parse_rust_top_item_name(trimmed) {
                let (body, end_idx) = if trimmed.ends_with(';') && !trimmed.contains('{') {
                    (trimmed.to_string(), i)
                } else {
                    collect_brace_span(&lines, i)
                };
                let is_type = trimmed.contains("struct ")
                    || trimmed.contains("enum ")
                    || trimmed.contains("trait ");
                let mut idents = collect_identifiers(&body);
                idents.remove(&name);
                units.push(CodeUnit {
                    name: name.clone(),
                    owner_type: if is_type { Some(name) } else { None },
                    body_idents: idents,
                    shared_keys: BTreeSet::new(),
                });
                i = end_idx + 1;
                depth = 0;
                continue;
            }
        }
        depth = update_brace_depth(depth, lines[i]);
        i += 1;
    }

    units
}

fn parse_rust_impl_target(trimmed: &str) -> Option<String> {
    let after = trimmed.strip_prefix("impl")?;
    if !after.starts_with([' ', '<']) {
        return None;
    }
    let mut s = after.trim();
    if s.starts_with('<') {
        s = skip_angle_generics(s).trim();
    }
    if let Some((_, rhs)) = s.split_once(" for ") {
        s = rhs.trim();
    }
    let ident: String = s
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if ident.is_empty() {
        None
    } else {
        Some(ident)
    }
}

fn parse_rust_top_item_name(trimmed: &str) -> Option<String> {
    let mut s = trimmed;
    for prefix in ["pub(crate) ", "pub(super) ", "pub ", "async ", "unsafe "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.trim_start();
        }
    }
    for kw in ["struct ", "enum ", "trait ", "fn "] {
        if let Some(rest) = s.strip_prefix(kw) {
            let ident: String = rest
                .trim_start()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                return Some(ident);
            }
        }
    }
    None
}

fn extract_ts_units(code: &str) -> Vec<CodeUnit> {
    let lines: Vec<&str> = code.lines().collect();
    let mut units = Vec::new();
    let mut i = 0;
    let mut depth = 0usize;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if depth == 0 {
            if let Some(name) = parse_ts_top_item_name(trimmed) {
                let (body, end_idx) = if trimmed.contains('{') || !trimmed.ends_with(';') {
                    collect_brace_span(&lines, i)
                } else {
                    (trimmed.to_string(), i)
                };
                let mut idents = collect_identifiers(&body);
                idents.remove(&name);
                units.push(CodeUnit {
                    name,
                    owner_type: None,
                    body_idents: idents,
                    shared_keys: BTreeSet::new(),
                });
                i = end_idx + 1;
                depth = 0;
                continue;
            }
        }
        depth = update_brace_depth(depth, lines[i]);
        i += 1;
    }

    units
}

fn parse_ts_top_item_name(trimmed: &str) -> Option<String> {
    let mut s = trimmed;
    for prefix in ["export ", "default ", "declare ", "abstract ", "async "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.trim_start();
        }
    }
    for kw in ["class ", "interface ", "enum ", "type ", "function "] {
        if let Some(rest) = s.strip_prefix(kw) {
            let ident: String = rest
                .trim_start()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                return Some(ident);
            }
        }
    }
    if let Some(rest) = s.strip_prefix("const ") {
        if rest.contains("=>") {
            let ident: String = rest
                .trim_start()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                return Some(ident);
            }
        }
    }
    None
}

fn extract_go_units(code: &str) -> Vec<CodeUnit> {
    let lines: Vec<&str> = code.lines().collect();
    let mut units = Vec::new();
    let mut i = 0;
    let mut depth = 0usize;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if depth == 0 {
            if let Some(rest) = trimmed.strip_prefix("type ") {
                let name: String = rest
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    let (body, end_idx) = if trimmed.contains('{') {
                        collect_brace_span(&lines, i)
                    } else {
                        (trimmed.to_string(), i)
                    };
                    let mut idents = collect_identifiers(&body);
                    idents.remove(&name);
                    units.push(CodeUnit {
                        name: name.clone(),
                        owner_type: Some(name),
                        body_idents: idents,
                        shared_keys: BTreeSet::new(),
                    });
                    i = end_idx + 1;
                    depth = 0;
                    continue;
                }
            } else if let Some(rest) = trimmed.strip_prefix("func ") {
                let after = rest.trim_start();
                let (owner, fn_rest) = if after.starts_with('(') {
                    if let Some(close) = after.find(')') {
                        let recv = &after[1..close];
                        let recv_type = recv
                            .split_whitespace()
                            .last()
                            .unwrap_or("")
                            .trim_start_matches('*')
                            .to_string();
                        (
                            (!recv_type.is_empty()).then_some(recv_type),
                            after[close + 1..].trim_start(),
                        )
                    } else {
                        (None, after)
                    }
                } else {
                    (None, after)
                };
                let name: String = fn_rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    let (body, end_idx) = collect_brace_span(&lines, i);
                    let mut idents = collect_identifiers(&body);
                    idents.remove(&name);
                    units.push(CodeUnit {
                        name,
                        owner_type: owner,
                        body_idents: idents,
                        shared_keys: BTreeSet::new(),
                    });
                    i = end_idx + 1;
                    depth = 0;
                    continue;
                }
            }
        }
        depth = update_brace_depth(depth, lines[i]);
        i += 1;
    }

    units
}

fn extract_python_units(code: &str) -> Vec<CodeUnit> {
    let lines: Vec<&str> = code.lines().collect();
    let mut units = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let indent = line.len() - line.trim_start().len();
        let trimmed = line.trim();
        if indent == 0 {
            let def_rest = trimmed
                .strip_prefix("async def ")
                .or_else(|| trimmed.strip_prefix("def "))
                .or_else(|| trimmed.strip_prefix("class "));
            if let Some(rest) = def_rest {
                let name: String = rest
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    let mut body = String::from(trimmed);
                    body.push('\n');
                    let mut j = i + 1;
                    while j < lines.len() {
                        let lj = lines[j];
                        let tj = lj.trim();
                        if !tj.is_empty() && (lj.len() - lj.trim_start().len()) == 0 {
                            break;
                        }
                        body.push_str(lj);
                        body.push('\n');
                        j += 1;
                    }
                    let mut idents = collect_identifiers(&body);
                    idents.remove(&name);
                    units.push(CodeUnit {
                        name,
                        owner_type: None,
                        body_idents: idents,
                        shared_keys: BTreeSet::new(),
                    });
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }

    units
}

fn extract_java_units(code: &str) -> Vec<CodeUnit> {
    let lines: Vec<&str> = code.lines().collect();
    let mut top_types = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if depth == 0 {
            if let Some(name) = parse_java_type_name(trimmed) {
                let (body, end_idx) = collect_brace_span(&lines, i);
                top_types.push((name, i, end_idx, body));
                i = end_idx + 1;
                depth = 0;
                continue;
            }
        }
        depth = update_brace_depth(depth, lines[i]);
        i += 1;
    }

    if top_types.len() > 1 {
        return top_types
            .into_iter()
            .map(|(name, _, _, body)| {
                let mut idents = collect_identifiers(&body);
                idents.remove(&name);
                CodeUnit {
                    name,
                    owner_type: None,
                    body_idents: idents,
                    shared_keys: BTreeSet::new(),
                }
            })
            .collect();
    }

    let Some((_, class_start, class_end, _)) = top_types.into_iter().next() else {
        return Vec::new();
    };

    // Single Java class: collect depth-1 fields and depth-1 methods
    let mut fields: BTreeSet<String> = BTreeSet::new();
    let mut methods: Vec<(String, String)> = Vec::new();
    let mut d = 0usize;
    let mut idx = class_start;

    while idx <= class_end && idx < lines.len() {
        let trimmed = lines[idx].trim();
        if d == 1 && !trimmed.is_empty() {
            if trimmed.contains('(') && !trimmed.ends_with(';') {
                if let Some(method_name) = parse_java_method_name(trimmed) {
                    let (body, end_idx) = collect_brace_span(&lines, idx);
                    methods.push((method_name, body));
                    idx = end_idx + 1;
                    continue;
                }
            } else if trimmed.ends_with(';') && !trimmed.contains('(') {
                let before_eq = trimmed
                    .split('=')
                    .next()
                    .unwrap_or(trimmed)
                    .trim_end_matches(';');
                if let Some(field_name) = before_eq.split_whitespace().last() {
                    let clean: String = field_name
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    if !clean.is_empty() {
                        fields.insert(clean);
                    }
                }
            }
        }
        d = update_brace_depth(d, lines[idx]);
        idx += 1;
    }

    methods
        .into_iter()
        .map(|(name, body)| {
            let mut idents = collect_identifiers(&body);
            idents.remove(&name);
            let shared: BTreeSet<String> = fields.intersection(&idents).cloned().collect();
            CodeUnit {
                name,
                owner_type: None,
                body_idents: idents,
                shared_keys: shared,
            }
        })
        .collect()
}

fn parse_java_type_name(trimmed: &str) -> Option<String> {
    for kw in ["class ", "interface ", "enum ", "record "] {
        if let Some(pos) = trimmed.find(kw) {
            let rest = trimmed[pos + kw.len()..].trim_start();
            let ident: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                return Some(ident);
            }
        }
    }
    None
}

fn parse_java_method_name(trimmed: &str) -> Option<String> {
    let paren_idx = trimmed.find('(')?;
    let before = trimmed[..paren_idx].trim();
    let name = before.split_whitespace().last()?;
    if matches!(name, "if" | "for" | "while" | "switch" | "catch" | "return") {
        return None;
    }
    let clean: String = name
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn collect_brace_span(lines: &[&str], start: usize) -> (String, usize) {
    let mut body = String::new();
    let mut depth = 0usize;
    let mut entered = false;
    let mut idx = start;

    while idx < lines.len() {
        let line = lines[idx];
        body.push_str(line);
        body.push('\n');
        let opens = line.chars().filter(|&c| c == '{').count();
        let closes = line.chars().filter(|&c| c == '}').count();
        if opens > 0 {
            entered = true;
        }
        depth = depth.saturating_add(opens).saturating_sub(closes);
        if entered && depth == 0 {
            return (body, idx);
        }
        idx += 1;
    }

    (body, lines.len().saturating_sub(1))
}

fn update_brace_depth(depth: usize, line: &str) -> usize {
    let opens = line.chars().filter(|&c| c == '{').count();
    let closes = line.chars().filter(|&c| c == '}').count();
    depth.saturating_add(opens).saturating_sub(closes)
}

fn skip_angle_generics(s: &str) -> &str {
    let mut depth = 0usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return &s[idx + 1..];
                }
            }
            _ => {}
        }
    }
    s
}

fn collect_identifiers(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let mut curr = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            curr.push(ch);
        } else if !curr.is_empty() {
            if curr.len() >= 2 && !curr.chars().all(|c| c.is_ascii_digit()) {
                set.insert(curr.clone());
            }
            curr.clear();
        }
    }
    if curr.len() >= 2 && !curr.chars().all(|c| c.is_ascii_digit()) {
        set.insert(curr);
    }
    set
}

fn build_lcom4_clusters(units: &[CodeUnit]) -> Vec<CohesionCluster> {
    let n = units.len();
    if n == 0 {
        return Vec::new();
    }
    let mut parent: Vec<usize> = (0..n).collect();

    for i in 0..n {
        for j in (i + 1)..n {
            let same_owner =
                units[i].owner_type.is_some() && units[i].owner_type == units[j].owner_type;
            let direct_ref = units[i].body_idents.contains(&units[j].name)
                || units[j].body_idents.contains(&units[i].name);
            let shared_field = !units[i].shared_keys.is_disjoint(&units[j].shared_keys);
            if same_owner || direct_ref || shared_field {
                union(&mut parent, i, j);
            }
        }
    }

    let mut groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (idx, unit) in units.iter().enumerate() {
        let root = find(&mut parent, idx);
        let label = unit
            .name
            .strip_prefix("impl::")
            .unwrap_or(&unit.name)
            .to_string();
        let entry = groups.entry(root).or_default();
        if !entry.contains(&label) {
            entry.push(label);
        }
    }

    let mut clusters: Vec<CohesionCluster> = groups
        .into_values()
        .map(|mut symbols| {
            symbols.sort();
            CohesionCluster { symbols }
        })
        .collect();
    clusters.sort_by(|a, b| {
        b.symbols
            .len()
            .cmp(&a.symbols.len())
            .then_with(|| a.symbols.cmp(&b.symbols))
    });
    clusters
}

fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let ra = find(parent, a);
    let rb = find(parent, b);
    if ra != rb {
        parent[rb] = ra;
    }
}
