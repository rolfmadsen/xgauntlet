//! Proactive `build.rs` guard detecting Rust build scripts lacking `rerun-if-changed` directives.

use std::fs;
use std::path::Path;

use super::models::ArchitectureReport;

const SKIP_DIRS: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    ".worktrees",
    ".xgauntlet",
    ".system_generated",
    ".gemini",
    "dist",
    "build",
    "wasm",
    ".cargo",
    "tests",
    "fixtures",
];

/// Strips Rust `//` and nested `/* ... */` comments while preserving string and raw string literals.
fn strip_rust_comments(src: &str) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;
    let mut block_depth: usize = 0;

    while i < len {
        if block_depth > 0 {
            if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                block_depth += 1;
                i += 2;
            } else if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                block_depth -= 1;
                i += 2;
            } else {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }

        // Line comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            i += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        // Block comment start
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            block_depth = 1;
            i += 2;
            continue;
        }

        // Raw string literal: r#"..."# or br#"..."#
        let is_raw_start = (bytes[i] == b'r'
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_'))
            || (bytes[i] == b'b' && i + 1 < len && bytes[i + 1] == b'r');
        if is_raw_start {
            let mut j = if bytes[i] == b'b' { i + 2 } else { i + 1 };
            let mut hashes = 0usize;
            while j < len && bytes[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < len && bytes[j] == b'"' {
                out.push_str(&src[i..=j]);
                j += 1;
                while j < len {
                    let ch = src[j..].chars().next().unwrap();
                    out.push(ch);
                    if ch == '"' {
                        let mut k = j + 1;
                        let mut matched = 0usize;
                        while matched < hashes && k < len && bytes[k] == b'#' {
                            out.push('#');
                            matched += 1;
                            k += 1;
                        }
                        if matched == hashes {
                            j = k;
                            break;
                        }
                    }
                    j += ch.len_utf8();
                }
                i = j;
                continue;
            }
        }

        // Normal string literal
        if bytes[i] == b'"' {
            out.push('"');
            i += 1;
            while i < len {
                let ch = src[i..].chars().next().unwrap();
                out.push(ch);
                i += ch.len_utf8();
                if ch == '\\' && i < len {
                    let next_ch = src[i..].chars().next().unwrap();
                    out.push(next_ch);
                    i += next_ch.len_utf8();
                } else if ch == '"' {
                    break;
                }
            }
            continue;
        }

        // Char literal (avoid treating '"' as a string start)
        if bytes[i] == b'\'' && i + 2 < len {
            if bytes[i + 1] == b'\\' && i + 3 < len && bytes[i + 3] == b'\'' {
                out.push_str(&src[i..=i + 3]);
                i += 4;
                continue;
            } else if bytes[i + 1] != b'\'' && bytes[i + 2] == b'\'' {
                out.push_str(&src[i..=i + 2]);
                i += 3;
                continue;
            }
        }

        let ch = src[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn has_rerun_if_changed_directive(content: &str) -> bool {
    let code = strip_rust_comments(content);
    code.contains("cargo:rerun-if-changed") || code.contains("cargo::rerun-if-changed")
}

fn collect_unguarded_build_scripts(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if path.is_dir() {
            if SKIP_DIRS.contains(&name_str.as_ref()) {
                continue;
            }
            collect_unguarded_build_scripts(root, &path, out);
        } else if path.is_file()
            && name_str == "build.rs"
            && path
                .parent()
                .is_some_and(|p| p.join("Cargo.toml").is_file())
        {
            if let Ok(content) = fs::read_to_string(&path) {
                if !has_rerun_if_changed_directive(&content) {
                    let rel = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(rel);
                }
            }
        }
    }
}

/// Detects Rust `build.rs` files (root or workspace crates) lacking `cargo:rerun-if-changed` / `cargo::rerun-if-changed`.
pub fn detect_unguarded_build_scripts(workspace: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    collect_unguarded_build_scripts(workspace, workspace, &mut paths);
    paths.sort();
    paths.dedup();
    paths
}

/// Formats actionable non-blocking warning notices for unguarded Rust `build.rs` scripts.
pub fn check_rust_build_script_notices(workspace: &Path) -> Vec<String> {
    detect_unguarded_build_scripts(workspace)
        .into_iter()
        .map(|rel_path| {
            format!(
                "Rust build script '{}' does not emit `cargo::rerun-if-changed` (or `cargo:rerun-if-changed`). \
                 Without it, Cargo treats the entire package directory as dirty on every build, causing xGauntlet writes to \
                 `evidence.md`, `verification-report.json`, and `tasks/*.md` to trigger full recompilation after checkpoints. \
                 Remediation: add e.g. `println!(\"cargo::rerun-if-changed=build.rs\");` (and watch only real build inputs) in '{}'.",
                rel_path, rel_path
            )
        })
        .collect()
}

/// Appends non-blocking `build.rs` guard notices to an `ArchitectureReport`.
pub fn check_rust_build_scripts(workspace: &Path, report: &mut ArchitectureReport) {
    for notice in check_rust_build_script_notices(workspace) {
        report.add_notice(notice);
    }
}
