//! Scoped Rust test target discovery for single-binary harnesses, `[[test]]` targets, and lib modules.

use std::path::Path;

/// Target resolution for scoped Rust test execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RustTestTarget {
    IntegrationTest {
        package: Option<String>,
        target_name: String,
        filter: Option<String>,
        command: Vec<String>,
    },
    HarnessSubmodule {
        package: Option<String>,
        harness_name: String,
        submodule: String,
        command: Vec<String>,
    },
    LibModule {
        package: Option<String>,
        module_path: String,
        command: Vec<String>,
    },
    Custom {
        command: Vec<String>,
    },
}

impl RustTestTarget {
    pub fn command(&self) -> &[String] {
        match self {
            RustTestTarget::IntegrationTest { command, .. } => command,
            RustTestTarget::HarnessSubmodule { command, .. } => command,
            RustTestTarget::LibModule { command, .. } => command,
            RustTestTarget::Custom { command } => command,
        }
    }
}

struct ExplicitTestEntry {
    name: String,
    path: String,
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_double => escaped = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_toml_string_assignment(line: &str, key: &str) -> Option<String> {
    let (lhs, rhs) = line.split_once('=')?;
    if lhs.trim() != key {
        return None;
    }
    let val = rhs.trim();
    if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
        || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
    {
        Some(val[1..val.len() - 1].to_string())
    } else {
        Some(val.trim_matches('"').trim_matches('\'').to_string())
    }
}

fn parse_package_name(cargo_toml: &Path) -> Option<String> {
    let content = std::fs::read_to_string(cargo_toml).ok()?;
    let mut in_pkg = false;
    for raw_line in content.lines() {
        let trimmed = strip_toml_comment(raw_line).trim();
        if trimmed == "[package]" {
            in_pkg = true;
        } else if trimmed.starts_with('[') {
            in_pkg = false;
        } else if in_pkg {
            if let Some(name) = parse_toml_string_assignment(trimmed, "name") {
                return Some(name);
            }
        }
    }
    None
}

fn parse_explicit_test_entries(cargo_toml: &Path) -> Vec<ExplicitTestEntry> {
    let Ok(content) = std::fs::read_to_string(cargo_toml) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    let mut in_test_block = false;
    let mut current_name: Option<String> = None;
    let mut current_path: Option<String> = None;

    for raw_line in content.lines() {
        let trimmed = strip_toml_comment(raw_line).trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "[[test]]" {
            if let (Some(name), Some(path)) = (current_name.take(), current_path.take()) {
                entries.push(ExplicitTestEntry {
                    name,
                    path: normalize_rel_path(&path),
                });
            }
            in_test_block = true;
        } else if trimmed.starts_with('[') {
            if let (Some(name), Some(path)) = (current_name.take(), current_path.take()) {
                entries.push(ExplicitTestEntry {
                    name,
                    path: normalize_rel_path(&path),
                });
            }
            in_test_block = false;
        } else if in_test_block {
            if let Some(name) = parse_toml_string_assignment(trimmed, "name") {
                current_name = Some(name);
            } else if let Some(path) = parse_toml_string_assignment(trimmed, "path") {
                current_path = Some(path);
            }
        }
    }

    if let (Some(name), Some(path)) = (current_name, current_path) {
        entries.push(ExplicitTestEntry {
            name,
            path: normalize_rel_path(&path),
        });
    }

    entries
}

fn normalize_rel_path(path: &str) -> String {
    let slash = path.replace('\\', "/");
    slash.trim_start_matches("./").to_string()
}

fn build_cargo_test_base(package: &Option<String>) -> Vec<String> {
    let mut cmd = vec!["cargo".to_string(), "test".to_string()];
    if let Some(pkg) = package {
        cmd.push("-p".to_string());
        cmd.push(pkg.clone());
    }
    cmd
}

/// Resolves targeted test commands from declared `test_refs` in task specifications.
pub fn resolve_scoped_test_command(workspace: &Path, test_ref: &str) -> RustTestTarget {
    let clean_ref = normalize_rel_path(test_ref);

    // Detect crate package root from path prefix before `/tests/` or `/src/`
    let (package, crate_dir, crate_relative_ref) = if let Some(idx) = clean_ref
        .find("/tests/")
        .or_else(|| clean_ref.find("/src/"))
    {
        let prefix = &clean_ref[..idx];
        let crate_dir = workspace.join(prefix);
        let crate_cargo = crate_dir.join("Cargo.toml");
        let pkg = if crate_cargo.is_file() {
            parse_package_name(&crate_cargo)
                .or_else(|| prefix.split('/').next_back().map(ToString::to_string))
        } else {
            prefix.split('/').next_back().map(ToString::to_string)
        };
        (pkg, crate_dir, &clean_ref[idx + 1..])
    } else {
        (None, workspace.to_path_buf(), clean_ref.as_str())
    };

    // Case C: Library module in src/
    if let Some(after_src) = crate_relative_ref.strip_prefix("src/") {
        let stripped = after_src.strip_suffix(".rs").unwrap_or(after_src);
        let mut module_path = stripped.replace('/', "::");
        if module_path.ends_with("::mod") {
            module_path = module_path
                .strip_suffix("::mod")
                .unwrap_or(&module_path)
                .to_string();
        }
        let mut command = build_cargo_test_base(&package);
        command.push("--lib".to_string());
        command.push(module_path.clone());
        return RustTestTarget::LibModule {
            package,
            module_path,
            command,
        };
    }

    let explicit_tests = parse_explicit_test_entries(&crate_dir.join("Cargo.toml"));

    // Priority 1: Exact `[[test]]` target match in Cargo.toml (takes precedence even in hybrid layouts)
    if let Some(entry) = explicit_tests
        .iter()
        .find(|e| e.path == crate_relative_ref)
    {
        let mut command = build_cargo_test_base(&package);
        command.push("--test".to_string());
        command.push(entry.name.clone());
        return RustTestTarget::IntegrationTest {
            package,
            target_name: entry.name.clone(),
            filter: None,
            command,
        };
    }

    let tests_part = crate_relative_ref
        .strip_prefix("tests/")
        .unwrap_or(crate_relative_ref);
    let base_tests_dir = crate_dir.join("tests");
    let parts: Vec<&str> = tests_part.split('/').collect();

    // Priority 2: Single-binary test harness (`tests/<harness>.rs`, `tests/<harness>/main.rs`,
    // or `tests/<harness>_acceptance.rs`)
    if parts.len() >= 2 {
        let harness_candidate = parts[0];

        if parts.len() == 2 && parts[1] == "main.rs" {
            let main_rel = format!("tests/{harness_candidate}/main.rs");
            let target_name = explicit_tests
                .iter()
                .find(|e| e.path == main_rel)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| harness_candidate.to_string());
            let mut command = build_cargo_test_base(&package);
            command.push("--test".to_string());
            command.push(target_name.clone());
            return RustTestTarget::IntegrationTest {
                package,
                target_name,
                filter: None,
                command,
            };
        }

        let harness_rs = base_tests_dir.join(format!("{harness_candidate}.rs"));
        let harness_main_rs = base_tests_dir.join(harness_candidate).join("main.rs");
        let harness_acc_rs = base_tests_dir.join(format!("{harness_candidate}_acceptance.rs"));

        let detected_harness_entry = if harness_rs.is_file() {
            Some((
                format!("tests/{harness_candidate}.rs"),
                harness_candidate.to_string(),
            ))
        } else if harness_main_rs.is_file() {
            Some((
                format!("tests/{harness_candidate}/main.rs"),
                harness_candidate.to_string(),
            ))
        } else if harness_acc_rs.is_file() {
            Some((
                format!("tests/{harness_candidate}_acceptance.rs"),
                format!("{harness_candidate}_acceptance"),
            ))
        } else {
            None
        };

        if let Some((entry_rel, default_harness_name)) = detected_harness_entry {
            let actual_harness = explicit_tests
                .iter()
                .find(|e| e.path == entry_rel)
                .map(|e| e.name.clone())
                .unwrap_or(default_harness_name);

            let mut sub_parts: Vec<&str> = parts[1..].to_vec();
            if let Some(last) = sub_parts.last_mut() {
                *last = last.strip_suffix(".rs").unwrap_or(last);
            }
            if sub_parts.len() >= 2 && sub_parts.last() == Some(&"mod") {
                sub_parts.pop();
            }
            let submodule = sub_parts.join("::");
            let filter = format!("{submodule}::");

            let mut command = build_cargo_test_base(&package);
            command.push("--test".to_string());
            command.push(actual_harness.clone());
            command.push(filter);
            return RustTestTarget::HarnessSubmodule {
                package,
                harness_name: actual_harness,
                submodule,
                command,
            };
        }
    }

    // Priority 3: Standalone integration test
    let file_name = parts.last().unwrap_or(&"");
    let target_name = file_name
        .strip_suffix(".rs")
        .unwrap_or(file_name)
        .to_string();
    let mut command = build_cargo_test_base(&package);
    command.push("--test".to_string());
    command.push(target_name.clone());
    RustTestTarget::IntegrationTest {
        package,
        target_name,
        filter: None,
        command,
    }
}
