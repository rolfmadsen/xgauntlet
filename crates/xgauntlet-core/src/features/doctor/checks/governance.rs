use crate::features::config::{
    detect_composite_typescript, load_config, validate_config, ValidationSeverity,
};
use crate::features::doctor::models::{DoctorCategory, DoctorCheckItem, DoctorCheckStatus};
use crate::features::tasks::parser::inspect_stale_task_binding;
use crate::features::tasks::{resolve_active_task_id, validate_context_glossary};
use std::fs;
use std::path::Path;
use std::time::Instant;

fn has_local_hud_template(content: &str) -> bool {
    let mut in_hud_section = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            in_hud_section = trimmed
                .to_ascii_lowercase()
                .contains("standard response hud protocol");
        }
        let has_status_line = trimmed.contains("**Status**:")
            && (trimmed.contains("Phase:") || trimmed.contains("Gauntlet:"));
        let has_section_blockquote = in_hud_section
            && trimmed.starts_with('>')
            && (trimmed.contains("Phase:")
                || trimmed.contains("Gauntlet:")
                || trimmed.contains("**Status**"));
        if has_status_line || has_section_blockquote {
            return true;
        }
    }
    false
}

fn hud_template_has_session_field(content: &str) -> bool {
    let mut in_hud_section = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            in_hud_section = trimmed
                .to_ascii_lowercase()
                .contains("standard response hud protocol");
        }
        let is_hud_status_line = trimmed.contains("**Status**:")
            && (trimmed.contains("Phase:") || trimmed.contains("Gauntlet:"));
        let is_hud_blockquote = in_hud_section && trimmed.starts_with('>');
        if (is_hud_status_line || is_hud_blockquote) && trimmed.contains("Session:") {
            return true;
        }
    }
    false
}

fn has_outdated_local_hud_template(content: &str) -> bool {
    has_local_hud_template(content) && !hud_template_has_session_field(content)
}

/// Inspects workspace governance artifacts: gauntlet.toml, spec.md, CONTEXT.md, tasks/, docs/adr/, and agent files.
pub fn check_governance(workspace: &Path) -> Vec<DoctorCheckItem> {
    let mut checks = Vec::new();

    // 1. Declarative gauntlet configuration (gauntlet.toml / gauntlet.json)
    let start = Instant::now();
    let toml_path = workspace.join("gauntlet.toml");
    let json_path = workspace.join("gauntlet.json");
    let has_config = toml_path.is_file() || json_path.is_file();

    if has_config {
        match load_config(workspace) {
            Ok(cfg) => {
                let report = validate_config(&cfg, Some(workspace));
                let duration = start.elapsed().as_millis() as u64;

                let has_legacy_evidence = cfg.evidence_file == "evidence.json";
                if report.issues.is_empty() {
                    let layer_count = cfg.layers.len();
                    if has_legacy_evidence {
                        checks.push(DoctorCheckItem {
                            name: "governance_gauntlet_toml".to_string(),
                            category: DoctorCategory::Governance,
                            status: DoctorCheckStatus::Warn,
                            message: "gauntlet.toml references legacy evidence_file = 'evidence.json'".to_string(),
                            detail: Some("Modern xGauntlet requires 'verification-report.json' for authoritative attestation and multi-tier verification.".to_string()),
                            remediation: Some("Action: Run 'xgauntlet migrate' (or 'xgauntlet doctor --fix')".to_string()),
                            duration_ms: duration,
                        });
                    } else {
                        checks.push(DoctorCheckItem {
                            name: "governance_gauntlet_toml".to_string(),
                            category: DoctorCategory::Governance,
                            status: DoctorCheckStatus::Pass,
                            message: format!(
                                "Valid declarative configuration ({layer_count} layers configured)"
                            ),
                            detail: Some(format!("Stack profile: {}", cfg.stack)),
                            remediation: None,
                            duration_ms: duration,
                        });
                    }
                } else {
                    let has_errors = report
                        .issues
                        .iter()
                        .any(|i| i.severity == ValidationSeverity::Error);
                    let status = if has_errors {
                        DoctorCheckStatus::Fail
                    } else {
                        DoctorCheckStatus::Warn
                    };

                    let mut detail_parts = report
                        .issues
                        .iter()
                        .map(|i| format!("[{:?}] {}: {}", i.severity, i.code, i.message))
                        .collect::<Vec<_>>();

                    if has_legacy_evidence {
                        detail_parts.push("[Warn] LEGACY_EVIDENCE_FILE: gauntlet.toml references legacy evidence_file = 'evidence.json'".to_string());
                    }
                    let detail = detail_parts.join("; ");

                    let remediation = if has_legacy_evidence {
                        Some(
                            "Action: Run 'xgauntlet migrate' (or 'xgauntlet doctor --fix')"
                                .to_string(),
                        )
                    } else {
                        report
                            .issues
                            .first()
                            .and_then(|i| i.remediation.clone())
                            .or_else(|| {
                                Some("Correct configuration defects in gauntlet.toml.".to_string())
                            })
                    };

                    let total_issues =
                        report.issues.len() + if has_legacy_evidence { 1 } else { 0 };
                    checks.push(DoctorCheckItem {
                        name: "governance_gauntlet_toml".to_string(),
                        category: DoctorCategory::Governance,
                        status,
                        message: format!("Configuration has {} issue(s)", total_issues),
                        detail: Some(detail),
                        remediation,
                        duration_ms: duration,
                    });
                }
            }
            Err(e) => {
                let duration = start.elapsed().as_millis() as u64;
                checks.push(DoctorCheckItem {
                    name: "governance_gauntlet_toml".to_string(),
                    category: DoctorCategory::Governance,
                    status: DoctorCheckStatus::Fail,
                    message: format!("Failed to parse gauntlet.toml: {e}"),
                    detail: None,
                    remediation: Some(
                        "Fix syntax errors in gauntlet.toml or run 'xgauntlet init --force' to regenerate."
                            .to_string(),
                    ),
                    duration_ms: duration,
                });
            }
        }
    } else {
        let duration = start.elapsed().as_millis() as u64;
        checks.push(DoctorCheckItem {
            name: "governance_gauntlet_toml".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Warn,
            message: "Missing 'gauntlet.toml' configuration in workspace root".to_string(),
            detail: None,
            remediation: Some(
                "Run 'xgauntlet init' to generate a declarative gauntlet.toml with stack defaults."
                    .to_string(),
            ),
            duration_ms: duration,
        });
    }

    // Dedicated check for composite TypeScript project references (AC3)
    if detect_composite_typescript(workspace) {
        let start = Instant::now();
        let uses_no_emit = match load_config(workspace) {
            Ok(cfg) => cfg.layers.iter().any(|l| {
                l.command.iter().any(|c| c == "tsc")
                    && l.command.iter().any(|c| c == "--noEmit")
                    && !l.command.iter().any(|c| c == "-b")
            }),
            Err(_) => false,
        };
        let duration = start.elapsed().as_millis() as u64;

        if uses_no_emit {
            checks.push(DoctorCheckItem {
                name: "governance_composite_typescript".to_string(),
                category: DoctorCategory::Governance,
                status: DoctorCheckStatus::Warn,
                message: "Composite TypeScript project detected, but gauntlet.toml uses 'tsc --noEmit'".to_string(),
                detail: Some("Root tsconfig.json uses project references; 'tsc --noEmit' does not validate sub-projects and silently passes without checking source files.".to_string()),
                remediation: Some("Configure [layers.types] in gauntlet.toml to: command = [\"npx\", \"tsc\", \"-b\"]".to_string()),
                duration_ms: duration,
            });
        } else {
            checks.push(DoctorCheckItem {
                name: "governance_composite_typescript".to_string(),
                category: DoctorCategory::Governance,
                status: DoctorCheckStatus::Pass,
                message:
                    "Composite TypeScript project correctly configured with build mode ('tsc -b')"
                        .to_string(),
                detail: None,
                remediation: None,
                duration_ms: duration,
            });
        }
    }

    // 2. Macro Specification (spec.md)
    let start = Instant::now();
    let spec_path = workspace.join("spec.md");
    let duration = start.elapsed().as_millis() as u64;

    if spec_path.is_file() {
        let size = fs::metadata(&spec_path).map(|m| m.len()).unwrap_or(0);
        checks.push(DoctorCheckItem {
            name: "governance_spec".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Pass,
            message: format!("spec.md present ({size} bytes)"),
            detail: Some(format!("Path: {}", spec_path.display())),
            remediation: None,
            duration_ms: duration,
        });
    } else {
        checks.push(DoctorCheckItem {
            name: "governance_spec".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Warn,
            message: "Missing 'spec.md' macro specification".to_string(),
            detail: None,
            remediation: Some(
                "Run 'xgauntlet init' or create 'spec.md' to define system invariants and capabilities."
                    .to_string(),
            ),
            duration_ms: duration,
        });
    }

    // 3. Ubiquitous Domain Glossary (CONTEXT.md)
    let start = Instant::now();
    let context_path = workspace.join("CONTEXT.md");

    if context_path.is_file() {
        let findings = validate_context_glossary(workspace);
        let duration = start.elapsed().as_millis() as u64;

        if findings.is_empty() {
            checks.push(DoctorCheckItem {
                name: "governance_context".to_string(),
                category: DoctorCategory::Governance,
                status: DoctorCheckStatus::Pass,
                message: "CONTEXT.md valid (Aristotelian definitions verified)".to_string(),
                detail: Some(format!("Path: {}", context_path.display())),
                remediation: None,
                duration_ms: duration,
            });
        } else {
            let detail = findings
                .iter()
                .map(|f| format!("{}: {}", f.tool_name, f.message))
                .collect::<Vec<_>>()
                .join("; ");
            let remediation = findings
                .first()
                .map(|f| f.remediation_hint.clone())
                .unwrap_or_else(|| "Align CONTEXT.md with Aristotle's formula.".to_string());

            checks.push(DoctorCheckItem {
                name: "governance_context".to_string(),
                category: DoctorCategory::Governance,
                status: DoctorCheckStatus::Warn,
                message: format!("CONTEXT.md has {} glossary defect(s)", findings.len()),
                detail: Some(detail),
                remediation: Some(remediation),
                duration_ms: duration,
            });
        }
    } else {
        let duration = start.elapsed().as_millis() as u64;
        checks.push(DoctorCheckItem {
            name: "governance_context".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Warn,
            message: "Missing 'CONTEXT.md' domain glossary".to_string(),
            detail: None,
            remediation: Some(
                "Run 'xgauntlet init' to generate CONTEXT.md with core ubiquitous domain terms."
                    .to_string(),
            ),
            duration_ms: duration,
        });
    }

    // 4. Tasks Directory and Active Task Tracking (tasks/)
    let start = Instant::now();
    let tasks_dir = workspace.join("tasks");

    if tasks_dir.is_dir() {
        let entries = crate::features::tasks::collect_task_files(&tasks_dir);

        let active_id = resolve_active_task_id(workspace);
        let duration = start.elapsed().as_millis() as u64;

        let active_str = match &active_id {
            Some(id) => format!("Active task: {id}"),
            None => "No active task".to_string(),
        };

        checks.push(DoctorCheckItem {
            name: "governance_tasks".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Pass,
            message: format!("tasks/ present ({} tasks, {active_str})", entries.len()),
            detail: Some(format!("Directory: {}", tasks_dir.display())),
            remediation: None,
            duration_ms: duration,
        });
    } else {
        let duration = start.elapsed().as_millis() as u64;
        checks.push(DoctorCheckItem {
            name: "governance_tasks".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Warn,
            message: "Missing 'tasks/' directory".to_string(),
            detail: None,
            remediation: Some(
                "Run 'xgauntlet init' to create tasks/ with initial bootstrap task package."
                    .to_string(),
            ),
            duration_ms: duration,
        });
    }

    // 4b. Stale worktree-local .xgauntlet/active_task binding
    let stale_start = Instant::now();
    if let Some(stale) = inspect_stale_task_binding(workspace) {
        checks.push(DoctorCheckItem {
            name: "governance_active_task_binding".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Warn,
            message: stale.warning_message(),
            detail: Some(format!(
                "Binding file '.xgauntlet/active_task' references '{}' ({})",
                stale.bound_id,
                stale.status_label()
            )),
            remediation: Some(format!(
                "Run 'xgauntlet task unbind' or 'xgauntlet task bind --task {}'",
                stale.bind_target_hint()
            )),
            duration_ms: stale_start.elapsed().as_millis() as u64,
        });
    }

    // 5. Architecture Decision Records (docs/adr/)
    let start = Instant::now();
    let adr_dir = workspace.join("docs").join("adr");
    let duration = start.elapsed().as_millis() as u64;

    if adr_dir.is_dir() {
        let count = fs::read_dir(&adr_dir)
            .ok()
            .map(|rd| {
                rd.filter_map(|e| e.ok().map(|d| d.path()))
                    .filter(|p| p.extension().is_some_and(|ext| ext == "md"))
                    .count()
            })
            .unwrap_or(0);

        checks.push(DoctorCheckItem {
            name: "governance_adr".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Pass,
            message: format!("docs/adr/ present ({count} records)"),
            detail: Some(format!("Directory: {}", adr_dir.display())),
            remediation: None,
            duration_ms: duration,
        });
    } else {
        checks.push(DoctorCheckItem {
            name: "governance_adr".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Info,
            message: "No 'docs/adr/' directory found".to_string(),
            detail: None,
            remediation: Some(
                "Create 'docs/adr/' to record architectural decisions and irreversible trade-offs."
                    .to_string(),
            ),
            duration_ms: duration,
        });
    }

    // 6. Agent Configuration (.agents/AGENTS.md and hooks.json)
    let start = Instant::now();
    let agents_md = workspace.join(".agents").join("AGENTS.md");
    let claude_md = workspace.join("CLAUDE.md");
    let hooks_json = workspace.join(".agents").join("hooks.json");
    let duration = start.elapsed().as_millis() as u64;

    let has_guidelines = agents_md.is_file() || claude_md.is_file();
    let has_hooks = hooks_json.is_file();

    if has_guidelines && has_hooks {
        let mut hook_warnings = Vec::new();
        if let Ok(content) = fs::read_to_string(&hooks_json) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(obj) = val.as_object() {
                    if obj.contains_key("agent-gauntlet-gatekeeper")
                        || obj.contains_key("gauntlet-gatekeeper")
                    {
                        hook_warnings.push(
                            "Legacy hook namespace 'agent-gauntlet-gatekeeper' detected"
                                .to_string(),
                        );
                    }

                    let has_pre_invocation = obj.values().any(|group| {
                        group
                            .get("PreInvocation")
                            .and_then(|pi| pi.as_array())
                            .is_some_and(|arr| {
                                arr.iter().any(|item| {
                                    let cmd =
                                        item.get("command").and_then(|c| c.as_str()).unwrap_or("");
                                    cmd.contains("xgauntlet telemetry")
                                        || cmd.contains("agent_gauntlet telemetry")
                                })
                            })
                    });

                    if !has_pre_invocation {
                        hook_warnings.push(
                            "Missing 'PreInvocation' telemetry hook in .agents/hooks.json"
                                .to_string(),
                        );
                    }
                } else {
                    hook_warnings.push(".agents/hooks.json root must be a JSON object".to_string());
                }
            } else {
                hook_warnings.push(".agents/hooks.json contains invalid JSON syntax".to_string());
            }
        }

        if !hook_warnings.is_empty() {
            checks.push(DoctorCheckItem {
                name: "governance_agent_harness".to_string(),
                category: DoctorCategory::Governance,
                status: DoctorCheckStatus::Warn,
                message: format!(
                    "Agent hooks configuration has {} warning(s)",
                    hook_warnings.len()
                ),
                detail: Some(hook_warnings.join("; ")),
                remediation: Some(
                    "Action: Run 'xgauntlet migrate' (or 'xgauntlet doctor --fix')".to_string(),
                ),
                duration_ms: duration,
            });
        } else {
            checks.push(DoctorCheckItem {
                name: "governance_agent_harness".to_string(),
                category: DoctorCategory::Governance,
                status: DoctorCheckStatus::Pass,
                message: "Agent guidelines and policy hooks configured".to_string(),
                detail: Some(
                    "Found .agents/AGENTS.md (or CLAUDE.md) and .agents/hooks.json".to_string(),
                ),
                remediation: None,
                duration_ms: duration,
            });
        }
    } else if has_guidelines {
        checks.push(DoctorCheckItem {
            name: "governance_agent_harness".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Info,
            message: "Agent guidelines found, but .agents/hooks.json is missing".to_string(),
            detail: None,
            remediation: Some(
                "Run 'xgauntlet init' to configure PreToolUse policy hooks.".to_string(),
            ),
            duration_ms: duration,
        });
    } else {
        checks.push(DoctorCheckItem {
            name: "governance_agent_harness".to_string(),
            category: DoctorCategory::Governance,
            status: DoctorCheckStatus::Info,
            message: "No agent guidelines (.agents/AGENTS.md) or hooks configured".to_string(),
            detail: None,
            remediation: Some(
                "Run 'xgauntlet init' to scaffold AI agent guidelines and security hooks."
                    .to_string(),
            ),
            duration_ms: duration,
        });
    }

    // 6b. Outdated local HUD template in .agents/AGENTS.md (missing Session: telemetry field)
    if agents_md.is_file() {
        let hud_start = Instant::now();
        if let Ok(content) = fs::read_to_string(&agents_md) {
            if has_outdated_local_hud_template(&content) {
                checks.push(DoctorCheckItem {
                    name: "governance_agents_hud_template".to_string(),
                    category: DoctorCategory::Governance,
                    status: DoctorCheckStatus::Warn,
                    message: "Outdated local HUD template in .agents/AGENTS.md (missing 'Session:' telemetry field)".to_string(),
                    detail: Some(format!(
                        "'{}' defines a local Standard Response HUD template without 'Session:', which can cause agents to omit Session Health telemetry.",
                        agents_md.display()
                    )),
                    remediation: Some(
                        "Add 'Session: <Optimal|Aging|Saturated> (<N> turns • ~<tok>)' to the HUD **Status** line in .agents/AGENTS.md, or remove the duplicated local HUD template when using the global xGauntlet plugin."
                            .to_string(),
                    ),
                    duration_ms: hud_start.elapsed().as_millis() as u64,
                });
            }
        }
    }

    // 7. Rust Cargo.toml test harness consolidation check (AC5)
    let cargo_path = workspace.join("Cargo.toml");
    if cargo_path.is_file() {
        if let Ok(content) = fs::read_to_string(&cargo_path) {
            let test_binary_count = content.lines().filter(|l| l.trim() == "[[test]]").count();
            if test_binary_count > 10 {
                checks.push(DoctorCheckItem {
                    name: "governance_cargo_test_harnesses".to_string(),
                    category: DoctorCategory::Governance,
                    status: DoctorCheckStatus::Warn,
                    message: format!(
                        "High count of separate test binaries detected in Cargo.toml ({test_binary_count} [[test]] sections)"
                    ),
                    detail: Some("Each [[test]] binary adds linker overhead (15-25s re-link in large workspaces).".to_string()),
                    remediation: Some(
                        "Consolidate feature tests into modules under a single harness (tests/features.rs) jf. ADR 0011 and tdd skill.".to_string(),
                    ),
                    duration_ms: 1,
                });
            }
        }
    }

    checks
}
