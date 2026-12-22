//! End-to-end gauntlet verification pipeline orchestrator.

use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

use crate::features::config::{ConfigError, GauntletConfig};
use crate::features::diagnostics::{DiagnosticFinding, DiagnosticParser, FindingType};
use crate::features::evidence::{
    compute_workspace_manifest, current_iso_utc, load_verification_report,
    save_verification_report, verify_self_mutation, CheckStatus, CheckSummary, ExecutionMetadata,
    ExecutionOrigin, ManifestError, ReportError, TaskContractSummary, VerificationReport,
    VerificationVerdict, WorkspaceState,
};
use crate::features::gauntlet::models::{
    GauntletReport, LayerDefinition, LayerExecutionStatus, LayerRequirement,
};
use crate::features::gauntlet::runner::run_gauntlet;
use crate::features::tasks::{resolve_task_contract, TaskError};

#[derive(Debug, Error)]
pub enum GauntletPipelineError {
    #[error("Manifest error: {0}")]
    Manifest(#[from] ManifestError),

    #[error("Task error: {0}")]
    Task(#[from] TaskError),

    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Report error: {0}")]
    Report(#[from] ReportError),
}

/// Options controlling pipeline execution.
#[derive(Debug, Clone, Default)]
pub struct GauntletOptions {
    pub task_id: Option<String>,
    pub save_evidence: bool,
    pub layers: Option<Vec<LayerDefinition>>,
    /// Run verification layers even when the task still has unchecked `- [ ]` criteria.
    pub allow_incomplete: bool,
}

/// Consolidated outcome of running the gauntlet pipeline.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GauntletExecutionOutcome {
    pub success: bool,
    pub is_self_mutated: bool,
    pub report: VerificationReport,
    pub gauntlet_report: GauntletReport,
}

/// Computes a deterministic SHA-256 digest over the configured verification layers.
pub fn compute_check_definitions_digest(layers: &[LayerDefinition]) -> String {
    use sha2::{Digest, Sha256};
    let mut check_defs_hasher = Sha256::new();
    for layer in layers {
        let cmd_str = layer.command.join(" ");
        check_defs_hasher
            .update(format!("{}:{}:{}\n", layer.name, cmd_str, layer.optional).as_bytes());
    }
    format!("{:x}", check_defs_hasher.finalize())
}

fn build_execution_metadata(
    started_iso: String,
    start_instant: std::time::Instant,
) -> ExecutionMetadata {
    let mut env_map = BTreeMap::new();
    env_map.insert("platform".to_string(), std::env::consts::OS.to_string());
    env_map.insert("arch".to_string(), std::env::consts::ARCH.to_string());
    env_map.insert("engine".to_string(), "xgauntlet-core".to_string());
    env_map.insert("version".to_string(), env!("CARGO_PKG_VERSION").to_string());

    ExecutionMetadata {
        started_at: started_iso,
        finished_at: current_iso_utc(),
        total_duration_seconds: start_instant.elapsed().as_secs_f64(),
        environment: env_map,
    }
}

fn build_fail_fast_incomplete_outcome(
    workspace: &Path,
    task_contract: crate::features::tasks::TaskContract,
    manifest: &crate::features::evidence::CanonicalWorkspaceManifest,
    layers: &[LayerDefinition],
    started_iso: String,
    start_instant: std::time::Instant,
) -> GauntletExecutionOutcome {
    let existing_report = load_verification_report(workspace).ok();
    let existing_lineage = existing_report.as_ref().and_then(|r| r.lineage.clone());
    let existing_report_task_id = existing_report
        .as_ref()
        .map(|r| r.task_contract.task_id.as_str())
        .unwrap_or("");
    let existing_provenance = crate::features::checkpoint::provenance::merge_task_test_provenance(
        &task_contract.task_id,
        existing_report_task_id,
        existing_report
            .as_ref()
            .and_then(|r| r.test_provenance.clone()),
        Vec::new(),
        true,
    );
    let check_definitions_digest = compute_check_definitions_digest(layers);

    let report = VerificationReport {
        schema: "https://xgauntlet.dev/schemas/v2/verification-report.json".to_string(),
        schema_version: "2.0.0".to_string(),
        execution_origin: ExecutionOrigin::Local,
        verdict: VerificationVerdict::Incomplete,
        task_contract: TaskContractSummary {
            task_id: task_contract.task_id,
            task_title: task_contract.task_title,
            task_digest: manifest.task_digest.clone(),
            acceptance_criteria: task_contract.acceptance_criteria,
            unresolved_criteria: task_contract.unresolved_criteria,
        },
        workspace_state: WorkspaceState {
            manifest_version: "1.0".to_string(),
            source_content_digest: manifest.source_content_digest.clone(),
            source_manifest_digest_pre: manifest.source_manifest_digest.clone(),
            source_manifest_digest_post: manifest.source_manifest_digest.clone(),
            config_digest: manifest.config_digest.clone(),
            task_digest: manifest.task_digest.clone(),
            policy_digest: manifest.policy_digest.clone(),
            check_definitions_digest,
            included_files_count: manifest.included_files_count,
            vcs: manifest.vcs.clone(),
        },
        execution_metadata: build_execution_metadata(started_iso, start_instant),
        checks: Vec::new(),
        diagnostics: Vec::new(),
        lineage: existing_lineage,
        test_provenance: existing_provenance,
        proof_mode: None,
        attestation: None,
    };

    GauntletExecutionOutcome {
        success: false,
        is_self_mutated: false,
        report,
        gauntlet_report: GauntletReport::new(true, Vec::new(), 0.0),
    }
}

/// Executes the full multi-layer gauntlet verification pipeline.
pub async fn execute_gauntlet_pipeline(
    workspace: &Path,
    options: &GauntletOptions,
) -> Result<GauntletExecutionOutcome, GauntletPipelineError> {
    let started_iso = current_iso_utc();
    let start_instant = std::time::Instant::now();

    // 1. Resolve Active Task Contract
    let (task_contract, task_error_finding) = match resolve_task_contract(
        workspace,
        options.task_id.as_deref(),
    ) {
        Ok(tc) => (Some(tc), None),
        Err(e) => {
            let finding = DiagnosticFinding::new(
                FindingType::InvariantViolation,
                "xgauntlet-task-resolution",
                options.task_id.clone().unwrap_or_else(|| "tasks".to_string()),
                format!("Failed to resolve task contract: {e}"),
                "Ensure a valid active task exists in tasks/ or specify an existing task via --task.",
            );
            (None, Some(finding))
        }
    };

    // 2. Load Configuration & Resolve Verification Layers
    let (layers, diagram_file) = match &options.layers {
        Some(l) => {
            let diagram = GauntletConfig::load(workspace)
                .map(|c| c.paths.diagram_file)
                .unwrap_or_else(|_| GauntletConfig::default().paths.diagram_file);
            (l.clone(), diagram)
        }
        None => {
            let config = GauntletConfig::load(workspace)?;
            let diagram = config.paths.diagram_file.clone();
            (config.to_layer_definitions(), diagram)
        }
    };

    // 3. AC3: Fail fast on unresolved acceptance criteria unless --allow-incomplete is set
    if !options.allow_incomplete {
        if let Some(ref tc) = task_contract {
            if !tc.unresolved_criteria.is_empty() {
                let manifest_pre = compute_workspace_manifest(workspace, None)?;
                return Ok(build_fail_fast_incomplete_outcome(
                    workspace,
                    tc.clone(),
                    &manifest_pre,
                    &layers,
                    started_iso,
                    start_instant,
                ));
            }
        }
    }

    // 4. AC2: Sync architecture diagrams BEFORE computing manifest_pre so verify never stales its own evidence
    if options.save_evidence {
        crate::features::topology::sync_workspace_diagrams(workspace, &diagram_file);
    }

    // 5. Compute Pre-Verification Workspace Manifest
    let manifest_pre = compute_workspace_manifest(workspace, None)?;

    // 6. Run Sequential Gauntlet with Fail-Closed Semantics
    let gauntlet_report = run_gauntlet(&layers, workspace).await;

    // 7. Compute Post-Verification Workspace Manifest
    let manifest_post = compute_workspace_manifest(workspace, None)?;

    // 6. Enforce Self-Mutation Invariant
    let self_mutation_check = verify_self_mutation(&manifest_pre, &manifest_post);
    let is_self_mutated = self_mutation_check.is_err();

    // 7. Extract Diagnostic Findings
    let parser = DiagnosticParser::new();
    let mut all_findings = Vec::new();

    for layer_res in &gauntlet_report.layers {
        if !layer_res.passed {
            let cmd_slice: Vec<String> = layers
                .iter()
                .find(|l| l.name == layer_res.name)
                .map(|l| l.command.clone())
                .unwrap_or_else(|| vec![layer_res.name.clone()]);
            let layer_findings = parser.extract_findings(
                &layer_res.name,
                &cmd_slice,
                layer_res.exit_code,
                &layer_res.output,
            );
            all_findings.extend(layer_findings);
        }
    }

    if let Err(violation) = &self_mutation_check {
        all_findings.push(violation.to_diagnostic_finding());
    }

    if let Some(finding) = task_error_finding {
        all_findings.push(finding);
    }

    // 8. Compute Check Summaries
    let checks: Vec<CheckSummary> = gauntlet_report
        .layers
        .iter()
        .map(|layer| {
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            hasher.update(layer.output.as_bytes());
            let log_digest = format!("{:x}", hasher.finalize());

            CheckSummary {
                name: layer.name.clone(),
                status: match layer.status {
                    LayerExecutionStatus::Passed => CheckStatus::Passed,
                    LayerExecutionStatus::Failed => CheckStatus::Failed,
                    LayerExecutionStatus::Error
                    | LayerExecutionStatus::Unavailable
                    | LayerExecutionStatus::TimedOut => CheckStatus::Error,
                    LayerExecutionStatus::Skipped => CheckStatus::Skipped,
                },
                exit_code: layer.exit_code,
                duration_seconds: layer.duration_seconds,
                optional: layer.requirement == LayerRequirement::Optional,
                passed: layer.passed,
                log_digest,
            }
        })
        .collect();

    // 9. Compute Check Definitions Digest
    let check_definitions_digest = compute_check_definitions_digest(&layers);

    // 10. Workspace State and Metadata
    let workspace_state = WorkspaceState {
        manifest_version: "1.0".to_string(),
        source_content_digest: manifest_post.source_content_digest.clone(),
        source_manifest_digest_pre: manifest_pre.source_manifest_digest.clone(),
        source_manifest_digest_post: manifest_post.source_manifest_digest.clone(),
        config_digest: manifest_post.config_digest.clone(),
        task_digest: manifest_post.task_digest.clone(),
        policy_digest: manifest_post.policy_digest.clone(),
        check_definitions_digest,
        included_files_count: manifest_post.included_files_count,
        vcs: manifest_post.vcs.clone(),
    };

    let execution_metadata = build_execution_metadata(started_iso, start_instant);

    // 10. Fast-Track 2-step (RED -> DONE) & TDD Phase Provenance verification
    let mut proof_mode = None;
    if let Some(ref tc) = task_contract {
        if let Some(info) =
            crate::features::checkpoint::engine::load_task_package_info(workspace, &tc.task_id)
        {
            let has_red_commit =
                crate::features::checkpoint::preflight::has_task_red_commit(workspace, &tc.task_id);
            let changed =
                crate::features::checkpoint::preflight::get_working_tree_changed_files(workspace)
                    .unwrap_or_default();
            let fast_track =
                crate::features::checkpoint::provenance::is_fast_track_eligible(&info, &changed);

            if !has_red_commit && !info.test_refs.is_empty() {
                let (message, hint) = if fast_track {
                    (
                        format!(
                            "Fast-Track bugfix task '{}' has no preceding RED commit (2-step flow: RED -> DONE).",
                            tc.task_id
                        ),
                        "Run 'xgauntlet checkpoint -p red' first to prove the regression test fails against baseline before verification.".to_string(),
                    )
                } else {
                    (
                        format!(
                            "Task '{}' has no preceding RED commit and is not eligible for Fast-Track Bugfix Lane (intent: {:?}, scope.len(): {}).",
                            tc.task_id, info.intent, info.scope.len()
                        ),
                        "Follow standard TDD protocol: commit failing acceptance test in RED phase ('xgauntlet checkpoint --phase red') before implementation.".to_string(),
                    )
                };
                all_findings.push(DiagnosticFinding::new(
                    FindingType::InvariantViolation,
                    "tdd-phase-provenance",
                    "checkpoint",
                    message,
                    hint,
                ));
            } else if has_red_commit && fast_track {
                proof_mode = Some("fast_track_red_to_done".to_string());
            }
        }
    }

    // 11. Determine Final Verification Verdict
    let has_mandatory_failures = checks
        .iter()
        .any(|c| !c.optional && (!c.passed || c.exit_code != 0));
    let has_optional_failures = checks
        .iter()
        .any(|c| c.optional && (!c.passed || c.exit_code != 0));
    let has_invariant_violations = all_findings
        .iter()
        .any(|f| f.finding_type == FindingType::InvariantViolation);
    let is_task_invalid = task_contract.is_none();
    let has_unresolved_criteria = task_contract
        .as_ref()
        .map(|tc| !tc.unresolved_criteria.is_empty())
        .unwrap_or(true);

    let verdict = if is_self_mutated
        || has_mandatory_failures
        || has_invariant_violations
        || !gauntlet_report.success
        || checks.is_empty()
        || is_task_invalid
    {
        VerificationVerdict::Failed
    } else if has_unresolved_criteria {
        VerificationVerdict::Incomplete
    } else if has_optional_failures {
        VerificationVerdict::Partial
    } else {
        VerificationVerdict::Passed
    };

    let (task_id, task_title, acceptance_criteria, unresolved_criteria) = match task_contract {
        Some(tc) => (
            tc.task_id,
            tc.task_title,
            tc.acceptance_criteria,
            tc.unresolved_criteria,
        ),
        None => (
            "UNRESOLVED".to_string(),
            "Task contract could not be resolved".to_string(),
            Vec::new(),
            Vec::new(),
        ),
    };

    let existing_report = load_verification_report(workspace).ok();
    let existing_lineage = existing_report.as_ref().and_then(|r| r.lineage.clone());
    let existing_report_task_id = existing_report
        .as_ref()
        .map(|r| r.task_contract.task_id.as_str())
        .unwrap_or("");
    let existing_provenance = existing_report
        .as_ref()
        .and_then(|r| r.test_provenance.clone());

    let test_provenance = if !task_id.is_empty() {
        match crate::features::checkpoint::provenance::collect_task_test_provenance(
            workspace, &task_id,
        ) {
            Ok(list) => crate::features::checkpoint::provenance::merge_task_test_provenance(
                &task_id,
                existing_report_task_id,
                existing_provenance,
                list,
                false,
            ),
            Err(_) => crate::features::checkpoint::provenance::merge_task_test_provenance(
                &task_id,
                existing_report_task_id,
                existing_provenance,
                Vec::new(),
                true,
            ),
        }
    } else {
        None
    };

    let report = VerificationReport {
        schema: "https://xgauntlet.dev/schemas/v2/verification-report.json".to_string(),
        schema_version: "2.0.0".to_string(),
        execution_origin: ExecutionOrigin::Local,
        verdict,
        task_contract: TaskContractSummary {
            task_id,
            task_title,
            task_digest: manifest_post.task_digest.clone(),
            acceptance_criteria,
            unresolved_criteria,
        },
        workspace_state,
        execution_metadata,
        checks,
        diagnostics: all_findings,
        lineage: existing_lineage,
        test_provenance,
        proof_mode,
        attestation: None,
    };

    // 12. Save Evidence Artifacts if requested (diagrams were synced before manifest_pre)
    if options.save_evidence {
        save_verification_report(workspace, &report)?;
    }

    Ok(GauntletExecutionOutcome {
        success: verdict == VerificationVerdict::Passed || verdict == VerificationVerdict::Partial,
        is_self_mutated,
        report,
        gauntlet_report,
    })
}
