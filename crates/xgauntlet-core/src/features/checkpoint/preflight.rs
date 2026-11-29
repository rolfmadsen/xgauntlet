//! Phase-specific pre-flight invariant verification engine.

use std::path::Path;

use super::models::{CheckpointError, CheckpointOptions, CheckpointPhase};
use crate::features::config::GauntletConfig;
use crate::features::evidence::{compute_workspace_manifest, verify_self_mutation};
use crate::features::gauntlet::{
    execute_gauntlet_pipeline, execute_layer, GauntletOptions, LayerDefinition, LayerRequirement,
};
use crate::features::tasks::check_task_specification;

/// Resolves the primary test layer from workspace configuration.
pub fn resolve_test_layer(workspace: &Path) -> LayerDefinition {
    if let Ok(config) = GauntletConfig::load(workspace) {
        let layers = config.to_layer_definitions();
        if let Some(layer) = layers
            .iter()
            .find(|l| l.name == "unit" || l.name.contains("test"))
        {
            return layer.clone();
        }
        if let Some(layer) = layers
            .iter()
            .find(|l| l.requirement == LayerRequirement::Required)
        {
            return layer.clone();
        }
        if let Some(first) = layers.first() {
            return first.clone();
        }
    }

    LayerDefinition::new("test", vec!["cargo".to_string(), "test".to_string()])
}

pub use super::scoped_tests::{resolve_scoped_test_command, RustTestTarget};

fn should_enforce_provenance(options: &CheckpointOptions) -> bool {
    if options.allow_born_green {
        return false;
    }
    if options.strict_provenance {
        return true;
    }
    GauntletConfig::load(&options.workspace)
        .map(|c| c.checkpoint.enforce_provenance)
        .unwrap_or(true)
}

fn resolve_preflight_test_layers(workspace: &Path, task_id: &str) -> Vec<LayerDefinition> {
    let base_layer = resolve_test_layer(workspace);
    let is_cargo_project = workspace.join("Cargo.toml").is_file()
        && base_layer.command.first().map(|c| c.as_str()) == Some("cargo");

    if !is_cargo_project {
        return vec![base_layer];
    }

    let task_info = super::engine::load_task_package_info(workspace, task_id);
    let test_refs = task_info
        .as_ref()
        .map(|t| t.test_refs.clone())
        .unwrap_or_default();

    let concrete_refs: Vec<String> = test_refs
        .into_iter()
        .filter(|r| !r.contains('*') && r.ends_with(".rs"))
        .collect();

    if !concrete_refs.is_empty() {
        concrete_refs
            .into_iter()
            .map(|tr| {
                let target = resolve_scoped_test_command(workspace, &tr);
                LayerDefinition::new(format!("scoped-test:{tr}"), target.command().to_vec())
                    .with_timeout(base_layer.timeout_seconds)
            })
            .collect()
    } else {
        vec![base_layer]
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct PreflightOutcome {
    pub reused_verification: bool,
    pub details: Option<String>,
}

/// Executes pre-flight invariant verification for a designated TDD phase.
pub async fn run_preflight_check(options: &CheckpointOptions) -> Result<(), CheckpointError> {
    run_preflight_check_detailed(options).await.map(|_| ())
}

pub(crate) async fn run_preflight_check_detailed(
    options: &CheckpointOptions,
) -> Result<PreflightOutcome, CheckpointError> {
    let task_id =
        super::engine::resolve_checkpoint_task_id(options).ok_or(CheckpointError::NoActiveTask)?;

    match options.phase {
        CheckpointPhase::Spec => {
            let task_path =
                crate::features::tasks::resolve_task_file_path(&options.workspace, Some(&task_id))
                    .unwrap_or_else(|_| {
                        options
                            .workspace
                            .join("tasks")
                            .join(format!("{task_id}.md"))
                    });
            let report = check_task_specification(&task_path, &options.workspace);
            if !report.is_valid {
                let msg = report
                    .diagnostics
                    .iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                return Err(CheckpointError::SpecPhaseUnmet(msg));
            }
            Ok(PreflightOutcome::default())
        }
        CheckpointPhase::Red => {
            let layers = resolve_preflight_test_layers(&options.workspace, &task_id);
            let mut passed_layers = Vec::new();
            let mut failed_layers = Vec::new();

            for layer in layers {
                let res = execute_layer(&layer, &options.workspace).await;
                if res.passed {
                    passed_layers.push(layer.name);
                    continue;
                }
                // AC1: Differentiate between a test assertion failure / missing symbol in test vs syntax/manifest failure in production code
                let output = &res.output;
                let has_syntax_or_manifest_err = (output.contains("error: expected one of")
                    || output.contains("error[E0658]")
                    || output.contains("error: could not parse")
                    || output.contains("error: failed to parse manifest")
                    || output.contains("syntax error"))
                    && (output.contains("/src/")
                        || output.contains("src/")
                        || output.contains("Cargo.toml"));
                if has_syntax_or_manifest_err {
                    return Err(CheckpointError::RedPhaseUnmet {
                        details: format!(
                            "Syntax or manifest error in production code detected during RED preflight for '{}': {}",
                            layer.name,
                            output.trim()
                        ),
                    });
                }
                failed_layers.push(layer.name);
            }

            if failed_layers.is_empty() {
                return Err(CheckpointError::RedPhaseUnmet {
                    details: format!(
                        "Expected failing test assertions in RED phase for at least one target, but all passed: [{}]",
                        passed_layers.join(", ")
                    ),
                });
            }
            Ok(PreflightOutcome::default())
        }
        CheckpointPhase::Green => {
            // Epistemic test provenance check (Task 032)
            if should_enforce_provenance(options) {
                if let Ok(new_tests) =
                    super::provenance::detect_born_green_tests(&options.workspace, "HEAD")
                {
                    if !new_tests.is_empty() {
                        if options.strict_provenance {
                            return Err(CheckpointError::BornGreenTestDetected {
                                tests: new_tests,
                            });
                        }
                        let inv_evidences = super::provenance::verify_inverse_test_failure(
                            &options.workspace,
                            &new_tests,
                        )?;
                        if let Ok(mut report) =
                            crate::features::evidence::load_verification_report(&options.workspace)
                        {
                            let mut list = report.test_provenance.unwrap_or_default();
                            for ev in inv_evidences {
                                if !list.iter().any(|e| e.test_identifier == ev.test_identifier) {
                                    list.push(ev);
                                }
                            }
                            report.test_provenance = Some(list);
                            let _ = crate::features::evidence::save_verification_report(
                                &options.workspace,
                                &report,
                            );
                        }
                    }
                }
            }

            let layers = resolve_preflight_test_layers(&options.workspace, &task_id);
            for layer in layers {
                let res = execute_layer(&layer, &options.workspace).await;
                if !res.passed {
                    return Err(CheckpointError::GreenPhaseUnmet {
                        details: format!(
                            "Expected passing tests in GREEN phase for '{}', but tests failed: {}",
                            layer.name,
                            res.output.trim()
                        ),
                    });
                }
            }
            Ok(PreflightOutcome::default())
        }
        CheckpointPhase::Refactor => {
            // Refactor invariant: No new tests may be introduced during refactoring without provenance
            if should_enforce_provenance(options) {
                if let Ok(new_tests) =
                    super::provenance::detect_born_green_tests(&options.workspace, "HEAD")
                {
                    if !new_tests.is_empty() {
                        if options.strict_provenance {
                            return Err(CheckpointError::BornGreenTestDetected {
                                tests: new_tests,
                            });
                        }
                        let inv_evidences = super::provenance::verify_inverse_test_failure(
                            &options.workspace,
                            &new_tests,
                        )?;
                        if let Ok(mut report) =
                            crate::features::evidence::load_verification_report(&options.workspace)
                        {
                            let mut list = report.test_provenance.unwrap_or_default();
                            for ev in inv_evidences {
                                if !list.iter().any(|e| e.test_identifier == ev.test_identifier) {
                                    list.push(ev);
                                }
                            }
                            report.test_provenance = Some(list);
                            let _ = crate::features::evidence::save_verification_report(
                                &options.workspace,
                                &report,
                            );
                        }
                    }
                }
            }

            let layers = resolve_preflight_test_layers(&options.workspace, &task_id);
            let pre_manifest = compute_workspace_manifest(&options.workspace, None).ok();
            for layer in layers {
                let res = execute_layer(&layer, &options.workspace).await;
                if !res.passed {
                    return Err(CheckpointError::RefactorPhaseUnmet {
                        details: format!(
                            "Expected passing tests in REFACTOR phase for '{}', but tests failed: {}",
                            layer.name,
                            res.output.trim()
                        ),
                    });
                }
            }
            if let Some(pre) = pre_manifest {
                if let Ok(post) = compute_workspace_manifest(&options.workspace, None) {
                    if let Err(err) = verify_self_mutation(&pre, &post) {
                        return Err(CheckpointError::RefactorPhaseUnmet {
                            details: format!("Self-mutation detected in REFACTOR phase: {err}"),
                        });
                    }
                }
            }
            Ok(PreflightOutcome::default())
        }
        CheckpointPhase::Done => {
            // AC1: Both standard TDD and Fast-Track (2-step RED -> DONE) require a preceding RED commit.
            let task_info = super::engine::load_task_package_info(&options.workspace, &task_id);
            let has_red = has_task_red_commit(&options.workspace, &task_id);

            if !has_red {
                let changed =
                    get_working_tree_changed_files(&options.workspace).unwrap_or_default();
                let is_fast_track = task_info
                    .as_ref()
                    .is_some_and(|info| super::provenance::is_fast_track_eligible(info, &changed));
                if is_fast_track {
                    return Err(CheckpointError::DonePhaseUnmet(
                        "Fast-Track Bugfix Lane requires a preceding RED commit (2-step flow: RED -> DONE). Run 'xgauntlet checkpoint -p red' before 'xgauntlet checkpoint -p done'.".to_string(),
                    ));
                }
                return Err(CheckpointError::DonePhaseUnmet(
                    "Skipping TDD phases (RED/GREEN) is not permitted without a preceding RED commit. Run 'xgauntlet checkpoint -p red' first (Fast-Track bugfixes require RED -> DONE; other tasks require standard TDD).".to_string(),
                ));
            }

            if !options.force_verify
                && super::reuse::can_reuse_verified_report(&options.workspace, &task_id)
            {
                return Ok(PreflightOutcome {
                    reused_verification: true,
                    details: Some(
                        "Reused verified verification-report.json (manifest, config, policy, task, and check_definitions digests matched)"
                            .to_string(),
                    ),
                });
            }

            let outcome = execute_gauntlet_pipeline(
                &options.workspace,
                &GauntletOptions {
                    task_id: Some(task_id),
                    save_evidence: true,
                    layers: None,
                },
            )
            .await
            .map_err(|e| CheckpointError::DonePhaseUnmet(format!("Pipeline error: {e}")))?;

            if !outcome.success || outcome.is_self_mutated {
                return Err(CheckpointError::DonePhaseUnmet(format!(
                    "Gauntlet verification pipeline failed: verdict={}",
                    outcome.report.verdict
                )));
            }
            Ok(PreflightOutcome::default())
        }
    }
}

/// Checks if a task has a preceding RED checkpoint commit in Git history.
pub fn has_task_red_commit(workspace: &Path, task_id: &str) -> bool {
    let short_id = super::git::extract_short_task_id(task_id);
    let output = match std::process::Command::new("git")
        .args(["log", "-n", "50", "--format=%s"])
        .current_dir(workspace)
        .output()
    {
        Ok(out) => out,
        Err(_) => return false,
    };
    if !output.status.success() {
        return false;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("test(")
            && (trimmed.contains(task_id) || (!short_id.is_empty() && trimmed.contains(short_id)))
            && (trimmed.contains("[RED]") || trimmed.contains("red"))
        {
            return true;
        }
    }
    false
}

/// Lists modified, added, or deleted files in the working tree.
pub fn get_working_tree_changed_files(workspace: &Path) -> Result<Vec<String>, std::io::Error> {
    let output = std::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(workspace)
        .output()?;
    if !output.status.success() {
        return Ok(Vec::new());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut files = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.len() > 3 {
            let path_part = trimmed[3..].trim();
            files.push(path_part.to_string());
        }
    }
    Ok(files)
}
