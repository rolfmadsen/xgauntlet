//! Workspace resolution and path traversal logic for Google Antigravity.

use serde_json::Value;
use std::path::{Path, PathBuf};

use crate::features::adapters::models::HarnessAdapter;
use crate::features::policy::ToolActionType;

fn is_pre_invocation_event(payload: &Value) -> bool {
    payload
        .get("hookEventName")
        .or_else(|| payload.get("event"))
        .or_else(|| payload.get("eventName"))
        .and_then(|v| v.as_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("PreInvocation"))
}

fn extract_antigravity_file_target(payload: &Value) -> Option<String> {
    if is_pre_invocation_event(payload) {
        return None;
    }
    let normalized = super::AntigravityAdapter::new().normalize_tool_call(payload);
    if matches!(
        normalized.action_type,
        ToolActionType::ReadFile | ToolActionType::WriteFile
    ) && !normalized.target_resource.trim().is_empty()
    {
        Some(normalized.target_resource)
    } else {
        None
    }
}

/// Resolves the true workspace directory from stdin hook payload, honoring verified sibling/linked git worktrees
/// and target-matched multi-root `workspacePaths` entries while rejecting unrelated/unanchored repositories (ADR 0006 & ADR 0014).
pub fn resolve_effective_workspace(workspace: &Path, payload: &Value) -> PathBuf {
    let target = extract_antigravity_file_target(payload);
    crate::features::adapters::workspace::resolve_effective_workspace_for_target(
        workspace,
        payload,
        target.as_deref(),
    )
}
