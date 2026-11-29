//! Fail-closed verification report reuse check for `checkpoint --phase done`.

use std::path::Path;

use crate::features::config::GauntletConfig;
use crate::features::diagnostics::FindingType;
use crate::features::evidence::{
    compute_workspace_manifest, load_verification_report, verify_workspace_state_match,
    CheckStatus, VerificationVerdict,
};
use crate::features::gauntlet::{compute_check_definitions_digest, LayerRequirement};
use crate::features::tasks::resolve_task_contract;

/// Returns `true` only when an existing `verification-report.json` is strictly valid,
/// non-self-mutated, covers all configured verification layers with all mandatory checks passing,
/// has zero unresolved acceptance criteria, and matches the current workspace manifests, task,
/// config, policy, and check-definitions digests.
pub fn can_reuse_verified_report(workspace: &Path, task_id: &str) -> bool {
    let Ok(report) = load_verification_report(workspace) else {
        return false;
    };

    if !matches!(
        report.verdict,
        VerificationVerdict::Passed | VerificationVerdict::Partial
    ) {
        return false;
    }

    let Ok(contract) = resolve_task_contract(workspace, Some(task_id)) else {
        return false;
    };
    if contract.task_id.is_empty()
        || contract.task_id == "UNRESOLVED"
        || report.task_contract.task_id != contract.task_id
        || !contract.unresolved_criteria.is_empty()
        || !report.task_contract.unresolved_criteria.is_empty()
    {
        return false;
    }

    let Ok(config) = GauntletConfig::load(workspace) else {
        return false;
    };
    let expected_layers = config.to_layer_definitions();
    if expected_layers.is_empty() || report.checks.len() != expected_layers.len() {
        return false;
    }

    for (idx, expected) in expected_layers.iter().enumerate() {
        let Some(check) = report.checks.get(idx) else {
            return false;
        };
        if check.name != expected.name {
            return false;
        }
        let is_optional = expected.optional || expected.requirement == LayerRequirement::Optional;
        if check.optional != is_optional {
            return false;
        }
        if !is_optional
            && (!check.passed || check.exit_code != 0 || check.status != CheckStatus::Passed)
        {
            return false;
        }
    }

    if report
        .diagnostics
        .iter()
        .any(|d| d.finding_type == FindingType::InvariantViolation)
    {
        return false;
    }

    if let Some(ref lineage) = report.lineage {
        if lineage.verify_integrity().is_err() {
            return false;
        }
    }

    let ws = &report.workspace_state;
    if ws.source_manifest_digest_pre.is_empty()
        || ws.source_manifest_digest_post.is_empty()
        || ws.source_manifest_digest_pre != ws.source_manifest_digest_post
    {
        return false;
    }

    let expected_check_defs = compute_check_definitions_digest(&expected_layers);
    if ws.check_definitions_digest.is_empty()
        || ws.check_definitions_digest != expected_check_defs
    {
        return false;
    }

    let Ok(current_manifest) = compute_workspace_manifest(workspace, None) else {
        return false;
    };

    if verify_workspace_state_match(&report, &current_manifest).is_err() {
        return false;
    }

    !ws.config_digest.is_empty()
        && ws.config_digest == current_manifest.config_digest
        && !ws.policy_digest.is_empty()
        && ws.policy_digest == current_manifest.policy_digest
        && !ws.task_digest.is_empty()
        && ws.task_digest == current_manifest.task_digest
        && !report.task_contract.task_digest.is_empty()
        && report.task_contract.task_digest == current_manifest.task_digest
}
