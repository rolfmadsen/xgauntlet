//! Exemption ADR validation and monotonic ratchet governance (ADR 0010 & ADR 0015).

use std::fs;
use std::path::Path;

use super::models::{
    ArchitectureConfig, ArchitectureExemption, ArchitectureFinding, ArchitectureFindingCategory,
    ArchitectureReport,
};

pub(crate) fn validate_exemptions(
    workspace: &Path,
    config: &ArchitectureConfig,
    report: &mut ArchitectureReport,
) {
    for ex in &config.exemptions {
        let trimmed_adr = ex.adr.trim();
        if trimmed_adr.is_empty() {
            report.add_finding(ArchitectureFinding {
                file_path: ex.path.clone(),
                line_number: None,
                category: ArchitectureFindingCategory::ExemptionMissingAdr,
                message: format!(
                    "Exemption for '{}' is missing mandatory 'adr' field. All architectural exemptions must reference an accepted ADR.",
                    ex.path
                ),
                remediation_hint: "Add 'adr = \"docs/adr/<adr-file>.md\"' to [[architecture.exemptions]] in gauntlet.toml pointing to an accepted ADR.".into(),
            });
            continue;
        }

        let adr_path = resolve_adr_path(workspace, trimmed_adr);

        if !adr_path.is_file() {
            report.add_finding(ArchitectureFinding {
                file_path: ex.path.clone(),
                line_number: None,
                category: ArchitectureFindingCategory::ExemptionAdrNotFound,
                message: format!(
                    "Exemption for '{}' references non-existent ADR file '{}'.",
                    ex.path, trimmed_adr
                ),
                remediation_hint: format!(
                    "Ensure ADR file '{}' exists and is committed to docs/adr/.",
                    trimmed_adr
                ),
            });
            continue;
        }

        let adr_content = match fs::read_to_string(&adr_path) {
            Ok(c) => c,
            Err(e) => {
                report.add_finding(ArchitectureFinding {
                    file_path: ex.path.clone(),
                    line_number: None,
                    category: ArchitectureFindingCategory::ExemptionAdrNotFound,
                    message: format!(
                        "Exemption for '{}' failed to read ADR file '{}': {}",
                        ex.path, trimmed_adr, e
                    ),
                    remediation_hint: "Ensure ADR file is readable.".into(),
                });
                continue;
            }
        };

        let status = extract_adr_status(&adr_content);
        let status_lower = status.to_ascii_lowercase();
        if status_lower != "accepted" && status_lower != "stable" {
            report.add_finding(ArchitectureFinding {
                file_path: ex.path.clone(),
                line_number: None,
                category: ArchitectureFindingCategory::ExemptionAdrNotAccepted,
                message: format!(
                    "Exemption for '{}' references ADR '{}' with status '{}'. Only 'accepted' or 'stable' ADRs may grant architectural exemptions.",
                    ex.path, trimmed_adr, status
                ),
                remediation_hint: format!(
                    "Update frontmatter of ADR '{}' to 'status: accepted' once the architectural decision has been approved.",
                    trimmed_adr
                ),
            });
        }
    }
}

/// Mechanically validates architectural exemption ceilings against the baseline `gauntlet.toml`.
pub(crate) fn validate_ratchets(
    workspace: &Path,
    config: &ArchitectureConfig,
    report: &mut ArchitectureReport,
) {
    if !is_git_workspace(workspace) {
        report.add_notice(
            "No Git repository detected; architectural ratchet baseline comparison skipped.",
        );
        return;
    }

    let base_commit = match resolve_baseline_commit(workspace) {
        Some(c) => c,
        None => {
            report.add_finding(ArchitectureFinding {
                file_path: "gauntlet.toml".to_string(),
                line_number: None,
                category: ArchitectureFindingCategory::RatchetBaselineUnreadable,
                message: "Git repository detected, but baseline commit (merge-base with upstream or HEAD) could not be resolved.".to_string(),
                remediation_hint: "Ensure the repository has at least one committed revision.".to_string(),
            });
            return;
        }
    };

    let rel_gauntlet = resolve_git_relative_path(workspace, "gauntlet.toml");
    let show_arg = format!("{}:{}", base_commit, rel_gauntlet);
    let show_res = std::process::Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(["show", &show_arg])
        .output();

    let baseline_content = match show_res {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).to_string(),
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            report.add_finding(ArchitectureFinding {
                file_path: "gauntlet.toml".to_string(),
                line_number: None,
                category: ArchitectureFindingCategory::RatchetBaselineUnreadable,
                message: format!(
                    "Failed to read baseline '{}' from commit '{}': {}",
                    rel_gauntlet, base_commit, stderr
                ),
                remediation_hint:
                    "Ensure baseline commit contains a valid gauntlet.toml or rebase onto upstream."
                        .to_string(),
            });
            return;
        }
        Err(e) => {
            report.add_finding(ArchitectureFinding {
                file_path: "gauntlet.toml".to_string(),
                line_number: None,
                category: ArchitectureFindingCategory::RatchetBaselineUnreadable,
                message: format!("Failed to execute 'git show {}': {}", show_arg, e),
                remediation_hint: "Ensure git binary is operational.".to_string(),
            });
            return;
        }
    };

    let baseline_cfg = match crate::features::config::loader::parse_toml(&baseline_content) {
        Ok(c) => c,
        Err(e) => {
            report.add_finding(ArchitectureFinding {
                file_path: "gauntlet.toml".to_string(),
                line_number: None,
                category: ArchitectureFindingCategory::RatchetBaselineUnreadable,
                message: format!(
                    "Failed to parse baseline gauntlet.toml from commit '{}': {}",
                    base_commit, e
                ),
                remediation_hint: "Ensure baseline gauntlet.toml has valid TOML syntax."
                    .to_string(),
            });
            return;
        }
    };

    for ex in &config.exemptions {
        let baseline_ex = baseline_cfg
            .architecture
            .exemptions
            .iter()
            .find(|b| b.path == ex.path);

        let base_ex = match baseline_ex {
            Some(b) => b,
            None => continue,
        };

        validate_numeric_ratchet(
            workspace,
            ex,
            ex.max_lines,
            base_ex.max_lines,
            "max_lines",
            None,
            report,
        );
        validate_numeric_ratchet(
            workspace,
            ex,
            ex.max_production_sloc,
            base_ex.max_production_sloc,
            "max_production_sloc",
            Some("sloc"),
            report,
        );
        validate_numeric_ratchet(
            workspace,
            ex,
            ex.max_internal_imports,
            base_ex.max_internal_imports,
            "max_internal_imports",
            Some("fan_out"),
            report,
        );
        validate_numeric_ratchet(
            workspace,
            ex,
            ex.max_cohesion_clusters,
            base_ex.max_cohesion_clusters,
            "max_cohesion_clusters",
            Some("clusters"),
            report,
        );

        if ex.allow_god_file && !base_ex.allow_god_file {
            let adr_path = resolve_adr_path(workspace, &ex.adr);
            let is_authorized = fs::read_to_string(&adr_path)
                .map(|c| has_allow_god_file_authorization(&c, &ex.path))
                .unwrap_or(false);
            if !is_authorized {
                report.add_finding(ArchitectureFinding {
                    file_path: ex.path.clone(),
                    line_number: None,
                    category: ArchitectureFindingCategory::RatchetCeilingInflated,
                    message: format!(
                        "Exemption for '{}' enabled allow_god_file without explicit ADR authorization.",
                        ex.path
                    ),
                    remediation_hint: format!(
                        "Remove allow_god_file or authorize it in '{}' with line 'ratchet: {} allow_god_file'.",
                        ex.adr, ex.path
                    ),
                });
            }
        }
    }
}

fn resolve_adr_path(workspace: &Path, adr: &str) -> std::path::PathBuf {
    let trimmed = adr.trim();
    if Path::new(trimmed).is_absolute() {
        std::path::PathBuf::from(trimmed)
    } else {
        workspace.join(trimmed)
    }
}

fn validate_numeric_ratchet(
    workspace: &Path,
    ex: &ArchitectureExemption,
    curr_opt: Option<usize>,
    base_opt: Option<usize>,
    field_name: &str,
    metric_tag: Option<&str>,
    report: &mut ArchitectureReport,
) {
    match (curr_opt, base_opt) {
        (Some(curr), Some(base)) if curr > base => {
            let adr_path = resolve_adr_path(workspace, &ex.adr);
            let is_authorized = fs::read_to_string(&adr_path)
                .map(|content| match metric_tag {
                    Some(tag) => has_metric_ratchet_authorization(&content, &ex.path, tag, curr),
                    None => has_ratchet_authorization(&content, &ex.path, curr),
                })
                .unwrap_or(false);

            if !is_authorized {
                let auth_example = match metric_tag {
                    Some(tag) => format!("ratchet: {} {} <= {}", ex.path, tag, curr),
                    None => format!("ratchet: {} <= {}", ex.path, curr),
                };
                report.add_finding(ArchitectureFinding {
                    file_path: ex.path.clone(),
                    line_number: None,
                    category: ArchitectureFindingCategory::RatchetCeilingInflated,
                    message: format!(
                        "Exemption '{}' ceiling for '{}' inflated from {} to {} without explicit ADR authorization.",
                        field_name, ex.path, base, curr
                    ),
                    remediation_hint: format!(
                        "Keep {} <= {} or document explicit authorization in '{}' with line '{}'.",
                        field_name, base, ex.adr, auth_example
                    ),
                });
            }
        }
        (None, Some(base)) => {
            report.add_finding(ArchitectureFinding {
                file_path: ex.path.clone(),
                line_number: None,
                category: ArchitectureFindingCategory::RatchetCeilingInflated,
                message: format!(
                    "Exemption '{}' ceiling for '{}' removed entirely (previously {}) without authorization.",
                    field_name, ex.path, base
                ),
                remediation_hint: format!(
                    "Retain a bounded {} ceiling <= {} in gauntlet.toml.",
                    field_name, base
                ),
            });
        }
        _ => {}
    }
}

fn is_git_workspace(workspace: &Path) -> bool {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output();
    match output {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim() == "true",
        _ => false,
    }
}

fn resolve_baseline_commit(workspace: &Path) -> Option<String> {
    let upstream_res = std::process::Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(["merge-base", "HEAD", "@{upstream}"])
        .output();

    if let Ok(out) = upstream_res {
        if out.status.success() {
            let commit = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !commit.is_empty() {
                return Some(commit);
            }
        }
    }

    let head_res = std::process::Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(["rev-parse", "HEAD"])
        .output();

    if let Ok(out) = head_res {
        if out.status.success() {
            let commit = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !commit.is_empty() {
                return Some(commit);
            }
        }
    }

    None
}

fn resolve_git_relative_path(workspace: &Path, file_name: &str) -> String {
    let toplevel_out = std::process::Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(["rev-parse", "--show-toplevel"])
        .output();

    if let Ok(out) = toplevel_out {
        if out.status.success() {
            let toplevel_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let toplevel_path = Path::new(&toplevel_str);
            let full_path = workspace.join(file_name);
            if let Ok(rel) = full_path.strip_prefix(toplevel_path) {
                return rel.to_string_lossy().replace('\\', "/");
            }
        }
    }
    file_name.to_string()
}

fn has_ratchet_authorization(adr_content: &str, target_path: &str, requested_limit: usize) -> bool {
    parse_ratchet_lines(adr_content, target_path, None, requested_limit)
}

fn has_metric_ratchet_authorization(
    adr_content: &str,
    target_path: &str,
    metric_tag: &str,
    requested_limit: usize,
) -> bool {
    parse_ratchet_lines(adr_content, target_path, Some(metric_tag), requested_limit)
}

fn has_allow_god_file_authorization(adr_content: &str, target_path: &str) -> bool {
    let norm_target = target_path.replace('\\', "/");
    for line in adr_content.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if let Some(idx) = lower.find("ratchet:") {
            let tokens: Vec<&str> = trimmed[idx + "ratchet:".len()..]
                .split_whitespace()
                .map(|t| t.trim_matches(['`', '"', '\'']))
                .collect();
            if tokens.len() >= 2 && tokens[1].eq_ignore_ascii_case("allow_god_file") {
                let p = tokens[0].replace('\\', "/");
                if p == norm_target || norm_target.ends_with(&p) || p.ends_with(&norm_target) {
                    return true;
                }
            }
        }
    }
    false
}

fn parse_ratchet_lines(
    adr_content: &str,
    target_path: &str,
    expected_tag: Option<&str>,
    requested_limit: usize,
) -> bool {
    let norm_target = target_path.replace('\\', "/");
    for line in adr_content.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if let Some(idx) = lower.find("ratchet:") {
            let after_keyword = &trimmed[idx + "ratchet:".len()..];
            if let Some((lhs_part, limit_part)) = after_keyword.split_once("<=") {
                let lhs_tokens: Vec<&str> = lhs_part
                    .split_whitespace()
                    .map(|t| t.trim_matches(['`', '"', '\'']))
                    .filter(|t| !t.is_empty())
                    .collect();

                let (raw_path, found_tag) = match expected_tag {
                    Some(_) if lhs_tokens.len() >= 2 => {
                        (lhs_tokens[0], Some(lhs_tokens[1].to_ascii_lowercase()))
                    }
                    None if lhs_tokens.len() == 1 => (lhs_tokens[0], None),
                    _ => continue,
                };

                if let Some(exp) = expected_tag {
                    if found_tag.as_deref() != Some(exp) {
                        continue;
                    }
                }

                let p = raw_path.replace('\\', "/");
                let val_str = limit_part.trim().trim_matches(['`', '"', '\'']).trim();
                let authorized_limit = val_str
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse::<usize>().ok());

                if let Some(limit) = authorized_limit {
                    let matches_path =
                        p == norm_target || norm_target.ends_with(&p) || p.ends_with(&norm_target);

                    if matches_path && requested_limit <= limit {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn extract_adr_status(content: &str) -> String {
    if let Ok((Some(meta), _)) = crate::features::tasks::okf::parse_frontmatter(content) {
        if let Some(s) = meta.status {
            return s.trim().to_string();
        }
    }
    let mut in_frontmatter = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "---" {
            if in_frontmatter {
                break;
            } else {
                in_frontmatter = true;
                continue;
            }
        }
        if in_frontmatter && trimmed.starts_with("status:") {
            let val = trimmed.trim_start_matches("status:").trim();
            return val.trim_matches('\'').trim_matches('"').trim().to_string();
        }
    }
    "unknown".to_string()
}
