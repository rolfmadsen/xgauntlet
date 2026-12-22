//! Deterministic polyglot import resolution onto path-unique module nodes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::models::{EdgeType, NodeType, TopologyEdge, TopologyGraph};

/// Language classification for deferred import resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportLanguage {
    Rust,
    TypeScript,
    Python,
    Go,
    Java,
}

/// Specific import syntax kind affecting relative resolution rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportKind {
    RustMod,
    RustUse,
    Standard,
}

/// A deferred import statement collected during file parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingImport {
    pub from_node_id: String,
    pub from_rel_path: String,
    pub language: ImportLanguage,
    pub spec: String,
    pub kind: ImportKind,
}

/// Resolves all deferred internal imports onto existing module/file node IDs deterministically.
pub fn resolve_pending_imports(
    root: &Path,
    package_map: &BTreeMap<PathBuf, String>,
    go_mod_map: &BTreeMap<PathBuf, String>,
    pending: &[PendingImport],
    graph: &mut TopologyGraph,
) {
    let module_ids: BTreeSet<String> = graph
        .nodes
        .iter()
        .filter(|(_, n)| matches!(n.node_type, NodeType::Module | NodeType::File))
        .map(|(id, _)| id.clone())
        .collect();

    let go_dir_index = build_go_dir_index(&module_ids);
    let java_fqn_index = build_java_fqn_index(graph);
    let py_roots = collect_python_roots(root, &module_ids);

    let mut edges_to_add: BTreeSet<(String, String)> = BTreeSet::new();

    for imp in pending {
        let targets = match imp.language {
            ImportLanguage::Rust => resolve_rust_import(root, package_map, imp, &module_ids),
            ImportLanguage::TypeScript => resolve_ts_import(root, package_map, imp, &module_ids),
            ImportLanguage::Python => resolve_python_import(imp, &py_roots, &module_ids),
            ImportLanguage::Go => resolve_go_import(root, go_mod_map, imp, &go_dir_index),
            ImportLanguage::Java => resolve_java_import(imp, &java_fqn_index),
        };
        for target in targets {
            if target != imp.from_node_id && module_ids.contains(&target) {
                edges_to_add.insert((imp.from_node_id.clone(), target));
            }
        }
    }

    for (from, to) in edges_to_add {
        graph.add_edge(TopologyEdge::new(from, to, EdgeType::Imports));
    }
}

fn build_go_dir_index(module_ids: &BTreeSet<String>) -> BTreeMap<String, Vec<String>> {
    let mut index: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in module_ids {
        if id.ends_with(".go") {
            let dir = parent_rel(id).to_string();
            index.entry(dir).or_default().push(id.clone());
        }
    }
    index
}

fn build_java_fqn_index(graph: &TopologyGraph) -> BTreeMap<String, Vec<String>> {
    let mut index: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (id, node) in &graph.nodes {
        if node.node_type == NodeType::File && id.ends_with(".java") {
            let stem = file_stem_str(id);
            if let Some(pkg) = node.metadata.get("package_name") {
                if !pkg.is_empty() {
                    let fqn = format!("{pkg}.{stem}");
                    index.entry(fqn).or_default().push(id.clone());
                    let wildcard = format!("{pkg}.*");
                    index.entry(wildcard).or_default().push(id.clone());
                }
            }
        }
    }
    for vals in index.values_mut() {
        vals.sort();
        vals.dedup();
    }
    index
}

fn collect_python_roots(root: &Path, module_ids: &BTreeSet<String>) -> Vec<String> {
    let mut roots: BTreeSet<String> = BTreeSet::new();
    roots.insert(String::new());
    if root.join("src").is_dir() {
        roots.insert("src".to_string());
    }
    for id in module_ids {
        if id.ends_with(".py") {
            let parts: Vec<&str> = id.split('/').collect();
            for i in 1..parts.len() {
                let candidate = parts[..i].join("/");
                if !candidate.is_empty() {
                    roots.insert(candidate);
                }
            }
        }
    }
    roots.into_iter().collect()
}

fn resolve_rust_import(
    root: &Path,
    package_map: &BTreeMap<PathBuf, String>,
    imp: &PendingImport,
    module_ids: &BTreeSet<String>,
) -> Vec<String> {
    let from_dir = parent_rel(&imp.from_rel_path);
    let spec = imp.spec.split(" as ").next().unwrap_or(&imp.spec).trim();

    if imp.kind == ImportKind::RustMod {
        let name = spec.trim();
        let mut bases = vec![from_dir.to_string()];
        let stem = file_stem_str(&imp.from_rel_path);
        if !matches!(stem, "mod" | "lib" | "main") {
            bases.push(join_rel(from_dir, stem));
        }
        for base in bases {
            for candidate in [
                join_rel(&base, &format!("{name}.rs")),
                join_rel(&base, &format!("{name}/mod.rs")),
            ] {
                if module_ids.contains(&candidate) {
                    return vec![candidate];
                }
            }
        }
        return Vec::new();
    }

    let pkg_src_rel = find_enclosing_rel_dir(root, package_map, &imp.from_rel_path)
        .map(|d| {
            let src_dir = if d.is_empty() {
                "src".to_string()
            } else {
                format!("{d}/src")
            };
            if root.join(&src_dir).is_dir() {
                src_dir
            } else {
                d
            }
        })
        .unwrap_or_else(|| "src".to_string());

    let (base_rel, segs): (String, Vec<&str>) = if let Some(rest) = spec.strip_prefix("crate::") {
        (pkg_src_rel.clone(), split_rust_segs(rest))
    } else if let Some(rest) = spec.strip_prefix("self::") {
        let stem = file_stem_str(&imp.from_rel_path);
        let base = if matches!(stem, "mod" | "lib" | "main") {
            from_dir.to_string()
        } else {
            join_rel(from_dir, stem)
        };
        (base, split_rust_segs(rest))
    } else if spec.starts_with("super::") {
        let mut curr = from_dir.to_string();
        let stem = file_stem_str(&imp.from_rel_path);
        let mut rest = spec;
        let mut first_super = true;
        while let Some(next) = rest.strip_prefix("super::") {
            if first_super && !matches!(stem, "mod" | "lib" | "main") {
                // `super` from `foo/bar.rs` refers to `foo/`
                first_super = false;
            } else {
                curr = parent_rel(&curr).to_string();
                first_super = false;
            }
            rest = next;
        }
        (curr, split_rust_segs(rest))
    } else {
        return Vec::new();
    };

    if segs.is_empty() {
        return Vec::new();
    }

    for len in (1..=segs.len()).rev() {
        let prefix = segs[..len].join("/");
        let target_base = join_rel(&base_rel, &prefix);
        for candidate in [format!("{target_base}.rs"), format!("{target_base}/mod.rs")] {
            if module_ids.contains(&candidate) {
                return vec![candidate];
            }
        }
    }

    if spec.starts_with("crate::") {
        let lib_rs = join_rel(&pkg_src_rel, "lib.rs");
        if module_ids.contains(&lib_rs) {
            return vec![lib_rs];
        }
        let main_rs = join_rel(&pkg_src_rel, "main.rs");
        if module_ids.contains(&main_rs) {
            return vec![main_rs];
        }
    }

    Vec::new()
}

fn resolve_ts_import(
    root: &Path,
    package_map: &BTreeMap<PathBuf, String>,
    imp: &PendingImport,
    module_ids: &BTreeSet<String>,
) -> Vec<String> {
    let spec = imp.spec.trim();
    let base_norm = if spec.starts_with("./") || spec.starts_with("../") {
        normalize_rel_path(&join_rel(parent_rel(&imp.from_rel_path), spec))
    } else if let Some(rest) = spec.strip_prefix("@/").or_else(|| spec.strip_prefix("~/")) {
        let pkg_dir =
            find_enclosing_rel_dir(root, package_map, &imp.from_rel_path).unwrap_or_default();
        let src_base = if pkg_dir.is_empty() {
            "src".to_string()
        } else {
            format!("{pkg_dir}/src")
        };
        normalize_rel_path(&join_rel(&src_base, rest))
    } else {
        return Vec::new();
    };

    let exts = ["ts", "tsx", "js", "jsx", "mjs", "cjs"];
    if module_ids.contains(&base_norm) {
        return vec![base_norm];
    }
    let stripped = strip_ts_ext(&base_norm);
    for ext in exts {
        let file_cand = format!("{stripped}.{ext}");
        if module_ids.contains(&file_cand) {
            return vec![file_cand];
        }
    }
    for ext in exts {
        let idx_cand = format!("{stripped}/index.{ext}");
        if module_ids.contains(&idx_cand) {
            return vec![idx_cand];
        }
    }
    Vec::new()
}

fn resolve_python_import(
    imp: &PendingImport,
    py_roots: &[String],
    module_ids: &BTreeSet<String>,
) -> Vec<String> {
    let spec = imp.spec.trim();
    if spec.is_empty() {
        return Vec::new();
    }

    if spec.starts_with('.') {
        let dots = spec.chars().take_while(|&c| c == '.').count();
        let rest = &spec[dots..];
        let mut base = parent_rel(&imp.from_rel_path).to_string();
        for _ in 1..dots {
            base = parent_rel(&base).to_string();
        }
        let target = if rest.is_empty() {
            base
        } else {
            join_rel(&base, &rest.replace('.', "/"))
        };
        return match_python_target(&target, module_ids);
    }

    let mod_rel = spec.replace('.', "/");
    for root in py_roots {
        let cand = join_rel(root, &mod_rel);
        let found = match_python_target(&cand, module_ids);
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

fn match_python_target(base: &str, module_ids: &BTreeSet<String>) -> Vec<String> {
    let clean = normalize_rel_path(base);
    if clean.is_empty() {
        return Vec::new();
    }
    let py_file = format!("{clean}.py");
    if module_ids.contains(&py_file) {
        return vec![py_file];
    }
    let init_file = format!("{clean}/__init__.py");
    if module_ids.contains(&init_file) {
        return vec![init_file];
    }
    Vec::new()
}

fn resolve_go_import(
    root: &Path,
    go_mod_map: &BTreeMap<PathBuf, String>,
    imp: &PendingImport,
    go_dir_index: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    let spec = imp.spec.trim();
    if spec.starts_with("./") || spec.starts_with("../") {
        let target_dir = normalize_rel_path(&join_rel(parent_rel(&imp.from_rel_path), spec));
        return go_dir_index.get(&target_dir).cloned().unwrap_or_default();
    }

    let mut best_match: Option<(usize, String)> = None;
    for (dir, mod_name) in go_mod_map {
        if spec == mod_name || spec.starts_with(&format!("{mod_name}/")) {
            let len = mod_name.len();
            if best_match.as_ref().is_none_or(|(b, _)| len > *b) {
                let rel_mod_dir = dir
                    .strip_prefix(root)
                    .ok()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                let sub = spec
                    .strip_prefix(mod_name.as_str())
                    .unwrap_or("")
                    .trim_start_matches('/');
                let target_dir = normalize_rel_path(&join_rel(&rel_mod_dir, sub));
                best_match = Some((len, target_dir));
            }
        }
    }

    if let Some((_, dir)) = best_match {
        return go_dir_index.get(&dir).cloned().unwrap_or_default();
    }
    Vec::new()
}

fn resolve_java_import(
    imp: &PendingImport,
    java_fqn_index: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    let spec = imp.spec.trim();
    if let Some(hits) = java_fqn_index.get(spec) {
        return hits.clone();
    }
    // Handle `import static com.acme.Foo.bar;` -> `com.acme.Foo`
    if let Some((parent, _)) = spec.rsplit_once('.') {
        if let Some(hits) = java_fqn_index.get(parent) {
            return hits.clone();
        }
    }
    Vec::new()
}

fn split_rust_segs(rest: &str) -> Vec<&str> {
    rest.split("::")
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "*" && *s != "self")
        .collect()
}

fn find_enclosing_rel_dir(
    root: &Path,
    package_map: &BTreeMap<PathBuf, String>,
    rel_path: &str,
) -> Option<String> {
    let abs = root.join(rel_path);
    let mut best: Option<(usize, String)> = None;
    for dir in package_map.keys() {
        if abs.starts_with(dir) {
            let len = dir.as_os_str().len();
            if best.as_ref().is_none_or(|(b, _)| len > *b) {
                let rel = dir
                    .strip_prefix(root)
                    .ok()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                best = Some((len, rel));
            }
        }
    }
    best.map(|(_, rel)| rel)
}

fn parent_rel(rel: &str) -> &str {
    match rel.rsplit_once('/') {
        Some((parent, _)) => parent,
        None => "",
    }
}

fn file_stem_str(rel: &str) -> &str {
    let fname = rel.rsplit('/').next().unwrap_or(rel);
    match fname.rsplit_once('.') {
        Some((stem, _)) => stem,
        None => fname,
    }
}

fn join_rel(base: &str, child: &str) -> String {
    if base.is_empty() {
        child.trim_start_matches('/').to_string()
    } else if child.is_empty() {
        base.to_string()
    } else {
        format!(
            "{}/{}",
            base.trim_end_matches('/'),
            child.trim_start_matches('/')
        )
    }
}

fn normalize_rel_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in normalized.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn strip_ts_ext(path: &str) -> &str {
    for ext in [".tsx", ".ts", ".jsx", ".js", ".mjs", ".cjs"] {
        if let Some(stripped) = path.strip_suffix(ext) {
            return stripped;
        }
    }
    path
}
