//! Diagnostic checks for installed AI agent harnesses and xGauntlet plugin status.

use crate::features::doctor::models::{DoctorCategory, DoctorCheckItem, DoctorCheckStatus};
use crate::features::plugin::installer::command_uses_version_pinned_cache_path;
use crate::features::plugin::{
    discover_harnesses_in, discover_installed_harnesses, DiscoveredHarness, PlatformTarget,
};
use serde_json::Value;
use std::path::Path;

fn collect_commands_from_event_array(arr: &[Value], out: &mut Vec<String>) {
    for item in arr {
        if let Some(cmd) = item.get("command").and_then(|c| c.as_str()) {
            out.push(cmd.to_string());
        }
        if let Some(hooks) = item.get("hooks").and_then(|h| h.as_array()) {
            for h in hooks {
                if let Some(cmd) = h.get("command").and_then(|c| c.as_str()) {
                    out.push(cmd.to_string());
                }
            }
        }
    }
}

fn collect_hook_commands(val: &Value, active_only: bool) -> Vec<String> {
    let mut commands = Vec::new();
    let Some(obj) = val.as_object() else {
        return commands;
    };

    for (_key, entry) in obj {
        if let Some(group) = entry.as_object() {
            if active_only && group.get("enabled").and_then(|e| e.as_bool()) == Some(false) {
                continue;
            }
            for (_ev, arr_val) in group {
                if let Some(arr) = arr_val.as_array() {
                    collect_commands_from_event_array(arr, &mut commands);
                }
            }
        } else if let Some(arr) = entry.as_array() {
            collect_commands_from_event_array(arr, &mut commands);
        }
    }

    commands
}

fn is_xgauntlet_hook_command(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    (lower.contains("xgauntlet") || lower.contains("agent_gauntlet"))
        && (lower.contains(" hook") || lower.contains(" telemetry"))
}

fn has_active_xgauntlet_hooks(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Ok(content) = std::fs::read_to_string(path) else {
        return false;
    };
    let Ok(val) = serde_json::from_str::<Value>(&content) else {
        return false;
    };
    collect_hook_commands(&val, true)
        .iter()
        .any(|c| is_xgauntlet_hook_command(c))
}

fn check_plugin_version_drift(h: &DiscoveredHarness) -> Option<DoctorCheckItem> {
    let manifest_path = h.plugin_dir.join("plugin.json");
    if !manifest_path.is_file() {
        return None;
    }

    let current = crate::VERSION.trim().trim_start_matches('v');
    let parsed_ver = std::fs::read_to_string(&manifest_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|val| {
            val.get("version")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().trim_start_matches('v').to_string())
        })
        .filter(|s| !s.is_empty());

    match parsed_ver {
        Some(ref installed) if installed == current => None,
        Some(installed) => Some(DoctorCheckItem {
            name: format!("harness_{}_plugin_version", h.name),
            category: DoctorCategory::Harnesses,
            status: DoctorCheckStatus::Warn,
            message: format!(
                "Global '{}' plugin version drift detected: installed v{} != running v{}",
                h.name, installed, current
            ),
            detail: Some(format!(
                "Manifest '{}' declares version '{}', while engine is '{}'",
                manifest_path.display(),
                installed,
                crate::VERSION
            )),
            remediation: Some(
                "Run 'xgauntlet plugin install --force' to synchronize the global plugin with the current engine version."
                    .to_string(),
            ),
            duration_ms: 1,
        }),
        None => Some(DoctorCheckItem {
            name: format!("harness_{}_plugin_version", h.name),
            category: DoctorCategory::Harnesses,
            status: DoctorCheckStatus::Warn,
            message: format!(
                "Global '{}' plugin manifest '{}' is missing a valid 'version' field (expected v{})",
                h.name,
                manifest_path.display(),
                current
            ),
            detail: None,
            remediation: Some(
                "Run 'xgauntlet plugin install --force' to regenerate plugin.json.".to_string(),
            ),
            duration_ms: 1,
        }),
    }
}

fn check_pinned_plugin_hook_paths(h: &DiscoveredHarness) -> Option<DoctorCheckItem> {
    let hooks_path = h.plugin_dir.join("hooks.json");
    if !hooks_path.is_file() {
        return None;
    }
    let content = std::fs::read_to_string(&hooks_path).ok()?;
    let val = serde_json::from_str::<Value>(&content).ok()?;
    let pinned: Vec<String> = collect_hook_commands(&val, false)
        .into_iter()
        .filter(|cmd| command_uses_version_pinned_cache_path(cmd))
        .collect();

    if pinned.is_empty() {
        return None;
    }

    Some(DoctorCheckItem {
        name: format!("harness_{}_hooks_pinned_path", h.name),
        category: DoctorCategory::Harnesses,
        status: DoctorCheckStatus::Warn,
        message: format!(
            "Global '{}' plugin hooks.json pins a versioned cache binary path ({} command(s))",
            h.name,
            pinned.len()
        ),
        detail: Some(format!(
            "File '{}' embeds version-pinned command(s): {}",
            hooks_path.display(),
            pinned.join("; ")
        )),
        remediation: Some(
            "Run 'xgauntlet plugin install --force' to replace pinned cache paths with unpinned 'xgauntlet' commands."
                .to_string(),
        ),
        duration_ms: 1,
    })
}

/// Evaluates detected harnesses and global xGauntlet plugin installations.
pub fn check_harnesses(workspace: &Path) -> Vec<DoctorCheckItem> {
    check_harnesses_with_discovered(workspace, discover_installed_harnesses())
}

/// Evaluates harness installations under an explicit home directory and target platform.
pub fn check_harnesses_in_home(
    workspace: &Path,
    home_dir: &Path,
    platform: PlatformTarget,
) -> Vec<DoctorCheckItem> {
    check_harnesses_with_discovered(workspace, discover_harnesses_in(home_dir, platform))
}

/// Evaluates a pre-discovered list of harnesses against the target workspace.
pub fn check_harnesses_with_discovered(
    workspace: &Path,
    harnesses: Vec<DiscoveredHarness>,
) -> Vec<DoctorCheckItem> {
    let mut checks = Vec::new();
    let workspace_hooks = workspace.join(".agents").join("hooks.json");
    let workspace_has_active_hooks = has_active_xgauntlet_hooks(&workspace_hooks);

    for h in harnesses {
        let check_name = format!("harness_{}", h.name);
        let (status, message, detail, remediation) = if h.detected && h.plugin_installed {
            (
                DoctorCheckStatus::Pass,
                format!(
                    "Harness '{}' detected with xGauntlet plugin installed",
                    h.name
                ),
                Some(format!(
                    "Config: {}, Plugin: {}",
                    h.config_dir.display(),
                    h.plugin_dir.display()
                )),
                None,
            )
        } else if h.detected {
            (
                DoctorCheckStatus::Info,
                format!(
                    "Harness '{}' detected but xGauntlet plugin is not installed",
                    h.name
                ),
                Some(format!("Target plugin path: {}", h.plugin_dir.display())),
                Some(format!(
                    "Run 'xgauntlet plugin install --harness {}' to install plugin",
                    h.name
                )),
            )
        } else {
            (
                DoctorCheckStatus::Info,
                format!("Harness '{}' not detected on host", h.name),
                Some(format!("Expected config path: {}", h.config_dir.display())),
                None,
            )
        };

        checks.push(DoctorCheckItem {
            name: check_name,
            category: DoctorCategory::Harnesses,
            status,
            message,
            detail,
            remediation,
            duration_ms: 1,
        });

        if h.detected && h.plugin_installed {
            if let Some(ver_item) = check_plugin_version_drift(&h) {
                checks.push(ver_item);
            }
            if let Some(pinned_item) = check_pinned_plugin_hook_paths(&h) {
                checks.push(pinned_item);
            }
        }

        // Detect duplicate hook registrations across settings.json, workspace .agents/hooks.json, and plugin hooks.json
        if h.name == "antigravity" && h.detected && h.plugin_installed {
            let settings_file = h.config_dir.join("settings.json");
            let plugin_hooks = h.plugin_dir.join("hooks.json");
            if settings_file.is_file() && plugin_hooks.is_file() {
                if let Ok(content) = std::fs::read_to_string(&settings_file) {
                    if content.contains("\"xgauntlet\"") || content.contains("xgauntlet hook") {
                        checks.push(DoctorCheckItem {
                            name: "harness_antigravity_hooks_deduplication".to_string(),
                            category: DoctorCategory::Harnesses,
                            status: DoctorCheckStatus::Warn,
                            message: "Duplicate xGauntlet hook registrations detected across settings.json and plugin hooks.json".to_string(),
                            detail: Some(format!("Both {} and {} register xgauntlet hooks", settings_file.display(), plugin_hooks.display())),
                            remediation: Some("Remove duplicate 'xgauntlet' hooks from ~/.gemini/settings.json to eliminate double cockpit emissions".to_string()),
                            duration_ms: 1,
                        });
                    }
                }
            }

            if workspace_has_active_hooks && has_active_xgauntlet_hooks(&plugin_hooks) {
                checks.push(DoctorCheckItem {
                    name: "harness_antigravity_workspace_hooks_duplication".to_string(),
                    category: DoctorCategory::Harnesses,
                    status: DoctorCheckStatus::Warn,
                    message: "Duplicate active xGauntlet hooks detected between workspace .agents/hooks.json and global plugin hooks.json".to_string(),
                    detail: Some(format!(
                        "Both {} and {} actively register xGauntlet hooks",
                        workspace_hooks.display(),
                        plugin_hooks.display()
                    )),
                    remediation: Some(
                        "Deduplicate by removing or disabling xGauntlet hooks in workspace .agents/hooks.json (recommended when using the global Antigravity plugin) or disabling the global plugin hooks."
                            .to_string(),
                    ),
                    duration_ms: 1,
                });
            }
        }
    }

    checks
}
