//! Architecture check implementation and workspace traversal.

use std::fs;
use std::path::Path;

use super::models::{
    ArchitectureConfig, ArchitectureFinding, ArchitectureFindingCategory, ArchitectureReport,
};

/// Runs architectural analysis over a workspace directory using the provided configuration.
pub fn run_architecture_check(
    workspace: &Path,
    config: &ArchitectureConfig,
) -> Result<ArchitectureReport, std::io::Error> {
    let mut report = ArchitectureReport::new();
    super::ratchets::validate_exemptions(workspace, config, &mut report);
    super::ratchets::validate_ratchets(workspace, config, &mut report);
    super::build_rs::check_rust_build_scripts(workspace, &mut report);
    scan_dir(workspace, workspace, config, &mut report)?;
    Ok(report)
}

fn scan_dir(
    root: &Path,
    current: &Path,
    config: &ArchitectureConfig,
    report: &mut ArchitectureReport,
) -> Result<(), std::io::Error> {
    if !current.is_dir() {
        return Ok(());
    }

    let entries = match fs::read_dir(current) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();

        if path.is_dir() {
            // Skip common build, cache, and vendor directories
            if matches!(
                name.as_ref(),
                "target"
                    | "node_modules"
                    | ".git"
                    | ".system_generated"
                    | ".gemini"
                    | "dist"
                    | "build"
                    | "wasm"
                    | ".cargo"
            ) {
                continue;
            }
            scan_dir(root, &path, config, report)?;
        } else if path.is_file() {
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(
                ext,
                "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "java" | "toml" | "json"
            ) {
                // Only inspect code/config files
                if matches!(
                    ext,
                    "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "java"
                ) {
                    inspect_file(root, &path, config, report)?;
                }
            }
        }
    }

    Ok(())
}

fn inspect_file(
    root: &Path,
    path: &Path,
    config: &ArchitectureConfig,
    report: &mut ArchitectureReport,
) -> Result<(), std::io::Error> {
    let rel_path = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");

    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Ok(()), // Skip binary or unreadable files
    };

    report.files_scanned += 1;
    let line_count = content.lines().count();

    let is_test_file = rel_path.starts_with("tests/")
        || rel_path.contains("/tests/")
        || rel_path.contains("__tests__")
        || rel_path.contains("/src/test/")
        || rel_path.ends_with("_test.rs")
        || rel_path.ends_with(".test.ts")
        || rel_path.ends_with(".spec.ts")
        || rel_path.ends_with("_test.py")
        || rel_path.ends_with("_test.go")
        || rel_path.ends_with("Test.java");

    // 1. Line count evaluation with exemptions
    let (line_exemption, merged_exemption) =
        super::boundaries::resolve_file_exemptions(&config.exemptions, &rel_path);

    match line_exemption {
        Some(ex) => {
            if let Some(ceiling) = ex.max_lines {
                if line_count > ceiling {
                    report.add_finding(ArchitectureFinding {
                        file_path: rel_path.clone(),
                        line_number: None,
                        category: ArchitectureFindingCategory::ExemptionCeilingExceeded,
                        message: format!(
                            "File '{}' has {} lines, which exceeds exemption ceiling of {} lines (Reason: '{}')",
                            rel_path, line_count, ceiling, ex.reason
                        ),
                        remediation_hint: "Decompose this file into smaller feature modules or refactor logic into peer modules.".into(),
                    });
                }
            }
        }
        None => {
            if is_test_file {
                if let Some(max) = config.max_test_file_lines {
                    if line_count > max {
                        report.add_finding(ArchitectureFinding {
                            file_path: rel_path.clone(),
                            line_number: None,
                            category: ArchitectureFindingCategory::TestFileExceedsMaxLines,
                            message: format!(
                                "Test file '{}' has {} lines, which exceeds max_test_file_lines limit of {}",
                                rel_path, line_count, max
                            ),
                            remediation_hint: "Decompose monolithic tests into feature-bound test suites (e.g. tests/<feature>_test.rs).".into(),
                        });
                    }
                }
            } else if let Some(max) = config.max_file_lines {
                if line_count > max {
                    report.add_finding(ArchitectureFinding {
                        file_path: rel_path.clone(),
                        line_number: None,
                        category: ArchitectureFindingCategory::FileExceedsMaxLines,
                        message: format!(
                            "Production file '{}' has {} lines, which exceeds max_file_lines limit of {}",
                            rel_path, line_count, max
                        ),
                        remediation_hint: "Decompose monolithic file into isolated feature modules or dedicated domain components.".into(),
                    });
                }
            }
        }
    }

    // 2. Token and Import evaluation (strictly for production source code)
    if !is_test_file {
        for (line_idx, line) in content.lines().enumerate() {
            let line_num = line_idx + 1;

            // Check forbidden tokens
            for token in &config.forbidden_tokens {
                if line.contains(token) {
                    report.add_finding(ArchitectureFinding {
                    file_path: rel_path.clone(),
                    line_number: Some(line_num),
                    category: ArchitectureFindingCategory::ForbiddenTokenDetected,
                    message: format!(
                        "Forbidden token '{}' detected at {}:{}",
                        token, rel_path, line_num
                    ),
                    remediation_hint: "Use standardized Design Tokens or centralized abstractions instead of raw tokens.".into(),
                });
                }
            }

            // Check forbidden imports
            for import_pattern in &config.forbidden_imports {
                if line.contains(import_pattern) {
                    let trimmed = line.trim();
                    if trimmed.starts_with("use ")
                        || trimmed.starts_with("import ")
                        || trimmed.starts_with("from ")
                    {
                        report.add_finding(ArchitectureFinding {
                        file_path: rel_path.clone(),
                        line_number: Some(line_num),
                        category: ArchitectureFindingCategory::ForbiddenImportDetected,
                        message: format!(
                            "Forbidden import '{}' detected at {}:{}",
                            import_pattern, rel_path, line_num
                        ),
                        remediation_hint: "Decouple dependency and respect architectural package-by-feature module boundaries.".into(),
                    });
                    }
                }
            }
        }

        // 3. Deterministic Layer & Feature Boundary Gates (ADR 0013: Gate A, Gate B, Gate C)
        super::boundaries::evaluate_file_boundaries(
            root,
            &rel_path,
            &content,
            config,
            merged_exemption.as_ref(),
            report,
        );

        // 4. Composite Structural God-File Gate (ADR 0015: Gate D)
        evaluate_structural_god_file(root, &rel_path, &content, config, report);
    }

    Ok(())
}

fn evaluate_structural_god_file(
    workspace_root: &Path,
    rel_path: &str,
    content: &str,
    config: &ArchitectureConfig,
    report: &mut ArchitectureReport,
) {
    let god_ex = super::boundaries::resolve_god_file_exemption(&config.exemptions, rel_path);
    if god_ex.is_some_and(|ex| ex.allow_god_file) {
        return;
    }

    let eff_sloc = god_ex
        .and_then(|e| e.max_production_sloc)
        .or(config.max_production_sloc);
    let eff_fan_out = god_ex
        .and_then(|e| e.max_internal_imports)
        .or(config.max_internal_imports);
    let eff_clusters = god_ex
        .and_then(|e| e.max_cohesion_clusters)
        .or(config.max_cohesion_clusters);

    let Some(sloc_lim) = eff_sloc else {
        return;
    };
    if eff_fan_out.is_none() && eff_clusters.is_none() {
        return;
    }

    let metrics = super::cohesion::analyze_file_structure(workspace_root, rel_path, content);
    if metrics.production_sloc <= sloc_lim {
        return;
    }

    let fan_out_count = metrics.internal_imports.len();
    let cluster_count = metrics.cohesion_clusters.len();
    let fan_out_breach = eff_fan_out.is_some_and(|lim| fan_out_count > lim);
    let cluster_breach = eff_clusters.is_some_and(|lim| cluster_count > lim);

    if !fan_out_breach && !cluster_breach {
        return;
    }

    let cluster_preview: Vec<String> = metrics
        .cohesion_clusters
        .iter()
        .take(6)
        .enumerate()
        .map(|(i, c)| {
            let syms: Vec<&str> = c.symbols.iter().take(4).map(|s| s.as_str()).collect();
            format!("C{}=[{}]", i + 1, syms.join(", "))
        })
        .collect();
    let import_preview: Vec<&str> = metrics
        .internal_imports
        .iter()
        .take(8)
        .map(|s| s.as_str())
        .collect();

    let mut triggers = Vec::new();
    if let Some(lim) = eff_fan_out.filter(|_| fan_out_breach) {
        triggers.push(format!("fan-out {} > {}", fan_out_count, lim));
    }
    if let Some(lim) = eff_clusters.filter(|_| cluster_breach) {
        triggers.push(format!("clusters {} > {}", cluster_count, lim));
    }

    report.add_finding(ArchitectureFinding {
        file_path: rel_path.to_string(),
        line_number: None,
        category: ArchitectureFindingCategory::StructuralGodFileDetected,
        message: format!(
            "Structural god-file detected in '{}': production_sloc={} (> {}), {} (clusters: {}; imports: [{}]).",
            rel_path,
            metrics.production_sloc,
            sloc_lim,
            triggers.join(" & "),
            cluster_preview.join("; "),
            import_preview.join(", ")
        ),
        remediation_hint: format!(
            "Split '{}' along domain responsibility clusters ({}) or decouple high internal fan-out ({}). Avoid mechanical helpers.rs splits.",
            rel_path,
            cluster_preview.join("; "),
            import_preview.join(", ")
        ),
    });
}
