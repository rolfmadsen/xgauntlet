//! Compact workspace status renderer for `xgauntlet status`.

use xgauntlet_core::features::tasks::CockpitSnapshot;

/// Prints engine/platform identity followed by a compact cockpit summary.
pub fn render_workspace_status_summary(
    engine_name: &str,
    engine_version: &str,
    snapshot: Option<&CockpitSnapshot>,
) {
    println!("xGauntlet engine: {engine_name} v{engine_version}");
    println!(
        "Platform target: {}-{}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let Some(snap) = snapshot else {
        return;
    };
    match snap {
        CockpitSnapshot::Active(t) => {
            let phase = t.phase.as_deref().unwrap_or("SPEC");
            let gauntlet = t
                .cockpit
                .as_ref()
                .map(|c| c.verification.freshness.as_str())
                .unwrap_or("NONE");
            let git_state = if t.git.is_clean {
                "clean".to_string()
            } else {
                format!("dirty: {} files", t.git.dirty_count)
            };
            let ahead = t
                .cockpit
                .as_ref()
                .and_then(|c| c.commits_ahead)
                .filter(|&n| n > 0)
                .map(|n| format!(" +{n}"))
                .unwrap_or_default();
            let oos = t
                .cockpit
                .as_ref()
                .filter(|c| c.scope_hygiene.dirty_out_of_scope > 0)
                .map(|c| format!(" (OOS: {})", c.scope_hygiene.dirty_out_of_scope))
                .unwrap_or_default();
            println!(
                "Task: {} | Phase: {phase} | Criteria: {}/{} | Gauntlet: {gauntlet}",
                t.task_id, t.criteria.completed, t.criteria.total
            );
            println!(
                "Git: {}@{}{ahead} ({git_state}){oos}",
                t.git.branch, t.git.head_oid
            );
            if let Some(ref scope) = t.scope {
                println!("Scope: {scope}");
            }
            if let Some(ref sh) = t.session_health {
                println!("Session: {}", sh.format_hud_summary());
            }
        }
        CockpitSnapshot::Idle(i) => {
            let git_state = if i.git.is_clean {
                "clean".to_string()
            } else {
                format!("dirty: {} files", i.git.dirty_count)
            };
            let ahead = i
                .commits_ahead
                .filter(|&n| n > 0)
                .map(|n| format!(" +{n}"))
                .unwrap_or_default();
            let draft_hint = i
                .latest_draft_id
                .as_deref()
                .map(|id| format!(" (seneste: {id})"))
                .unwrap_or_default();
            println!(
                "Task: NONE ({}) | Gauntlet: {}",
                i.policy_mode,
                i.verification.freshness.as_str()
            );
            println!(
                "Git: {}@{}{ahead} ({git_state})",
                i.git.branch, i.git.head_oid
            );
            println!(
                "Backlog: {} draft{draft_hint}, {} done",
                i.draft_tasks, i.done_tasks
            );
            if let Some(ref stale) = i.stale_binding {
                println!(
                    "Stale binding: .xgauntlet/active_task -> {} ({})",
                    stale.bound_id,
                    stale.status_label()
                );
            }
        }
    }
}
