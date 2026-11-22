//! Plugin installation engine.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::bundle::{
    get_embedded_companion_files, get_embedded_hooks_manifest, get_embedded_plugin_manifest,
    get_embedded_rules_agents_md, get_embedded_skill, ALL_EMBEDDED_SKILLS,
};
use super::discovery::discover_installed_harnesses;
use super::models::{
    PluginError, PluginInstallOptions, PluginInstallReport, PluginInstallStatus,
    PluginTargetInstallReport,
};

/// Executes plugin installation into target directories or global harnesses.
pub fn run_plugin_install(
    options: &PluginInstallOptions,
) -> Result<PluginInstallReport, PluginError> {
    let mut targets_to_install = Vec::new();

    if let Some(ref target) = options.target {
        let harness_name = options
            .harness
            .clone()
            .unwrap_or_else(|| "custom".to_string());
        targets_to_install.push((harness_name, target.clone()));
    } else {
        let discovered = discover_installed_harnesses();
        if options.global {
            if let Some(ref target_harness) = options.harness {
                let matched = discovered
                    .into_iter()
                    .filter(|h| h.name.eq_ignore_ascii_case(target_harness))
                    .collect::<Vec<_>>();
                if matched.is_empty() {
                    return Err(PluginError::UnknownHarness(target_harness.clone()));
                }
                for h in matched {
                    targets_to_install.push((h.name, h.plugin_dir));
                }
            } else {
                for h in discovered {
                    targets_to_install.push((h.name, h.plugin_dir));
                }
            }
        } else if let Some(ref target_harness) = options.harness {
            let matched = discovered
                .into_iter()
                .find(|h| h.name.eq_ignore_ascii_case(target_harness));
            if let Some(h) = matched {
                targets_to_install.push((h.name, h.plugin_dir));
            } else {
                return Err(PluginError::UnknownHarness(target_harness.clone()));
            }
        } else {
            // Default to Antigravity global plugin directory
            let home = std::env::var("HOME")
                .or_else(|_| std::env::var("USERPROFILE"))
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("."));
            let plugin_dir = home.join(".gemini/config/plugins/xgauntlet");
            targets_to_install.push(("antigravity".to_string(), plugin_dir));
        }
    }

    let mut target_reports = Vec::new();

    for (harness, target_dir) in targets_to_install {
        let report = install_into_directory(&harness, &target_dir, options)?;
        target_reports.push(report);
    }

    Ok(PluginInstallReport {
        targets: target_reports,
        discovered_harnesses: Vec::new(),
        success: true,
        is_dry_run: options.dry_run,
    })
}

/// Returns `true` if `seg` is a SemVer directory segment such as `v0.16.3` or `0.16.3-rc.1`.
fn is_semver_version_segment(seg: &str) -> bool {
    let trimmed = seg.trim();
    let without_v = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let core = without_v.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// Returns `true` when `path_str` points inside a version-pinned bootstrapper cache directory
/// (e.g. `~/.cache/xgauntlet/vX.Y.Z/...`, `$XDG_CACHE_HOME/xgauntlet/vX.Y.Z/...`,
/// or `%LOCALAPPDATA%\xgauntlet\vX.Y.Z\...`).
pub fn is_version_pinned_cache_path(path_str: &str) -> bool {
    let normalized = path_str
        .trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .replace('\\', "/");
    let segments: Vec<&str> = normalized.split('/').filter(|s| !s.is_empty()).collect();
    segments
        .windows(2)
        .any(|w| w[0].eq_ignore_ascii_case("xgauntlet") && is_semver_version_segment(w[1]))
}

/// Extracts the leading executable token from a hook command string, respecting quotes.
pub fn extract_hook_command_binary(command: &str) -> &str {
    let trimmed = command.trim_start();
    if let Some(after_quote) = trimmed.strip_prefix('"') {
        if let Some(end) = after_quote.find('"') {
            return &after_quote[..end];
        }
    }
    if let Some(after_quote) = trimmed.strip_prefix('\'') {
        if let Some(end) = after_quote.find('\'') {
            return &after_quote[..end];
        }
    }
    trimmed.split_whitespace().next().unwrap_or("")
}

/// Returns `true` when a hook command's leading binary is a version-pinned cache path.
pub fn command_uses_version_pinned_cache_path(command: &str) -> bool {
    is_version_pinned_cache_path(extract_hook_command_binary(command))
}

/// Resolves the hook binary string for a given executable path, falling back to `"xgauntlet"`
/// whenever the path points into a version-pinned cache directory.
pub fn resolve_hook_binary_for_exe(exe: Option<&Path>) -> String {
    if let Some(path) = exe {
        let path_str = path.to_string_lossy();
        if !path_str.trim().is_empty() && !is_version_pinned_cache_path(&path_str) {
            return path_str.to_string();
        }
    }
    "xgauntlet".to_string()
}

/// Renders `hooks.json` content using an explicit executable path or falling back to `"xgauntlet"`.
pub fn render_hooks_manifest_for_exe(exe: Option<&Path>) -> String {
    let binary_path = resolve_hook_binary_for_exe(exe);
    if binary_path == "xgauntlet" {
        return get_embedded_hooks_manifest().to_string();
    }

    let manifest_str = get_embedded_hooks_manifest();
    if let Ok(mut val) = serde_json::from_str::<Value>(manifest_str) {
        let quoted_bin = if binary_path.contains(char::is_whitespace) {
            format!("\"{binary_path}\"")
        } else {
            binary_path
        };
        let hook_cmd = format!("{quoted_bin} hook antigravity");
        let telem_cmd = format!("{quoted_bin} telemetry --format antigravity-hook");

        if let Some(xgauntlet) = val.get_mut("xgauntlet").and_then(|v| v.as_object_mut()) {
            if let Some(pre_tools) = xgauntlet
                .get_mut("PreToolUse")
                .and_then(|v| v.as_array_mut())
            {
                for item in pre_tools.iter_mut() {
                    if let Some(hooks) = item.get_mut("hooks").and_then(|h| h.as_array_mut()) {
                        for h in hooks.iter_mut() {
                            if let Some(cmd) = h.get_mut("command") {
                                *cmd = Value::String(hook_cmd.clone());
                            }
                        }
                    }
                }
            }
            if let Some(pre_invs) = xgauntlet
                .get_mut("PreInvocation")
                .and_then(|v| v.as_array_mut())
            {
                for item in pre_invs.iter_mut() {
                    if let Some(cmd) = item.get_mut("command") {
                        *cmd = Value::String(telem_cmd.clone());
                    }
                }
            }
        }
        serde_json::to_string_pretty(&val).unwrap_or_else(|_| manifest_str.to_string())
    } else {
        manifest_str.to_string()
    }
}

fn install_into_directory(
    harness: &str,
    target_dir: &Path,
    options: &PluginInstallOptions,
) -> Result<PluginTargetInstallReport, PluginError> {
    let current_exe = std::env::current_exe().ok().filter(|p| p.is_file());
    install_into_directory_with_exe(harness, target_dir, options, current_exe.as_deref())
}

/// Installs plugin assets into `target_dir`, resolving hook commands against `exe`
/// while avoiding version-pinned bootstrapper cache paths.
pub fn install_into_directory_with_exe(
    harness: &str,
    target_dir: &Path,
    options: &PluginInstallOptions,
    exe: Option<&Path>,
) -> Result<PluginTargetInstallReport, PluginError> {
    let mut files_written = Vec::new();
    let mut files_skipped = Vec::new();

    let hooks_content = render_hooks_manifest_for_exe(exe);

    // Prepare list of relative paths and contents
    let mut assets: Vec<(PathBuf, String)> = Vec::new();
    assets.push((
        PathBuf::from("plugin.json"),
        get_embedded_plugin_manifest().to_string(),
    ));
    assets.push((PathBuf::from("hooks.json"), hooks_content));
    assets.push((
        PathBuf::from("rules/AGENTS.md"),
        get_embedded_rules_agents_md().to_string(),
    ));

    for skill in ALL_EMBEDDED_SKILLS {
        if let Some(skill_content) = get_embedded_skill(skill) {
            let rel_path = PathBuf::from(format!("skills/{skill}/SKILL.md"));
            assets.push((rel_path, skill_content.to_string()));
        }
    }

    for (skill, filename, companion_content) in get_embedded_companion_files() {
        let rel_path = PathBuf::from(format!("skills/{skill}/{filename}"));
        assets.push((rel_path, companion_content.to_string()));
    }

    for (rel_path, content) in assets {
        let dest_path = target_dir.join(&rel_path);
        let exists = dest_path.is_file();

        if exists && !options.force {
            let is_managed_asset = rel_path == Path::new("plugin.json")
                || rel_path == Path::new("hooks.json")
                || rel_path == Path::new("rules/AGENTS.md");
            let differs = fs::read_to_string(&dest_path).map_or(true, |c| c != content);
            if is_managed_asset && differs {
                if !options.dry_run {
                    fs::write(&dest_path, content)?;
                }
                files_written.push(dest_path);
            } else {
                files_skipped.push(dest_path);
            }
        } else {
            if !options.dry_run {
                if let Some(parent) = dest_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&dest_path, content)?;
            }
            files_written.push(dest_path);
        }
    }

    let status = if options.dry_run {
        PluginInstallStatus::DryRunSimulated
    } else if !files_written.is_empty() {
        PluginInstallStatus::Installed
    } else {
        PluginInstallStatus::UpToDate
    };

    if harness == "antigravity" && !options.dry_run {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."));
        let settings_path = home.join(".gemini/settings.json");
        let _ = clean_duplicate_settings_hooks(&settings_path);
    }

    Ok(PluginTargetInstallReport {
        harness: harness.to_string(),
        target_dir: target_dir.to_path_buf(),
        status,
        files_written,
        files_skipped,
    })
}

/// Detects and cleans duplicate xGauntlet hook registrations from settings.json.
pub fn clean_duplicate_settings_hooks(settings_path: &Path) -> Result<bool, std::io::Error> {
    if !settings_path.is_file() {
        return Ok(false);
    }
    let content = fs::read_to_string(settings_path)?;
    let mut val: Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => return Ok(false),
    };

    let mut modified = false;

    fn filter_hook_array(arr: &mut Vec<Value>) -> bool {
        let initial_len = arr.len();
        arr.retain(|item| {
            if let Some(cmd) = item.get("command").and_then(|c| c.as_str()) {
                if cmd.contains("xgauntlet") {
                    return false;
                }
            }
            if let Some(hooks) = item.get("hooks").and_then(|h| h.as_array()) {
                for h in hooks {
                    if let Some(cmd) = h.get("command").and_then(|c| c.as_str()) {
                        if cmd.contains("xgauntlet") {
                            return false;
                        }
                    }
                }
            }
            true
        });
        arr.len() != initial_len
    }

    if let Some(obj) = val.as_object_mut() {
        if obj.remove("xgauntlet").is_some() {
            modified = true;
        }
        if let Some(hooks) = obj.get_mut("hooks").and_then(|h| h.as_object_mut()) {
            if hooks.remove("xgauntlet").is_some() {
                modified = true;
            }
            for (_event, arr_val) in hooks.iter_mut() {
                if let Some(arr) = arr_val.as_array_mut() {
                    if filter_hook_array(arr) {
                        modified = true;
                    }
                }
            }
        }
        for event in &[
            "PreToolUse",
            "PreInvocation",
            "PostToolUse",
            "UserPromptSubmit",
        ] {
            if let Some(arr) = obj.get_mut(*event).and_then(|v| v.as_array_mut()) {
                if filter_hook_array(arr) {
                    modified = true;
                }
            }
        }
    }

    if modified {
        let serialized = serde_json::to_string_pretty(&val)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(settings_path, serialized + "\n")?;
    }

    Ok(modified)
}
