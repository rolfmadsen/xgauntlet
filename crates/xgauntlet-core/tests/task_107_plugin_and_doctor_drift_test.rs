//! Acceptance tests for Task 107:
//! Unpinned Plugin Hook Paths & Extended Doctor Drift Diagnostics.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{atomic::AtomicU64, Mutex};

use xgauntlet_core::features::doctor::checks::harnesses::check_harnesses_in_home;
use xgauntlet_core::features::doctor::{
    check_governance, run_doctor, DoctorCategory, DoctorCheckStatus, DoctorOptions, DoctorVerdict,
};
use xgauntlet_core::features::plugin::installer::{
    command_uses_version_pinned_cache_path, install_into_directory_with_exe,
    is_version_pinned_cache_path, resolve_hook_binary_for_exe,
};
use xgauntlet_core::features::plugin::{PlatformTarget, PluginInstallOptions};
use xgauntlet_core::features::tasks::parser::inspect_stale_task_binding;

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);
static ENV_LOCK: Mutex<()> = Mutex::new(());

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let unique = format!(
            "{}_{}_{}_{}",
            prefix,
            std::process::id(),
            count,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(format!("xgauntlet_task107_{}", unique));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct HomeEnvGuard {
    old_home: Option<String>,
    old_userprofile: Option<String>,
}

impl HomeEnvGuard {
    fn set(new_home: &Path) -> Self {
        let old_home = std::env::var("HOME").ok();
        let old_userprofile = std::env::var("USERPROFILE").ok();
        std::env::set_var("HOME", new_home);
        std::env::set_var("USERPROFILE", new_home);
        Self {
            old_home,
            old_userprofile,
        }
    }
}

impl Drop for HomeEnvGuard {
    fn drop(&mut self) {
        match &self.old_home {
            Some(v) => std::env::set_var("HOME", v),
            None => std::env::remove_var("HOME"),
        }
        match &self.old_userprofile {
            Some(v) => std::env::set_var("USERPROFILE", v),
            None => std::env::remove_var("USERPROFILE"),
        }
    }
}

fn default_install_options() -> PluginInstallOptions {
    PluginInstallOptions {
        global: false,
        harness: None,
        dry_run: false,
        force: true,
        target: None,
        json: false,
    }
}

fn create_minimal_valid_workspace(ws: &Path) {
    fs::create_dir_all(ws.join("tasks")).unwrap();
    fs::create_dir_all(ws.join("docs/adr")).unwrap();
    fs::write(
        ws.join("gauntlet.toml"),
        "stack = \"rust\"\nsave_evidence = true\nevidence_file = \"verification-report.json\"\n\n[[layers]]\nname = \"unit\"\ncommand = [\"cargo\", \"test\"]\n",
    )
    .unwrap();
    fs::write(ws.join("spec.md"), "# Spec\n").unwrap();
    fs::write(
        ws.join("CONTEXT.md"),
        "# Glossary\n\n**Task**:\nAn executable unit of work, that has bounded criteria.\n_Avoid_: Ticket.\n",
    )
    .unwrap();
}

// ============================================================================
// AC1: Unpinned hooks.json in plugin install
// ============================================================================

#[test]
fn test_ac1_plugin_install_unpins_versioned_cache_paths() {
    let temp = TempDir::new("ac1_unpin_cache");
    let opts = default_install_options();

    // 1. Linux default cache path: ~/.cache/xgauntlet/v0.16.3/xgauntlet
    let linux_cache_bin = temp.path().join(".cache/xgauntlet/v0.16.3/xgauntlet");
    fs::create_dir_all(linux_cache_bin.parent().unwrap()).unwrap();
    fs::write(&linux_cache_bin, "fake-bin").unwrap();

    let target_linux = temp.path().join("plugin_linux");
    install_into_directory_with_exe("custom", &target_linux, &opts, Some(&linux_cache_bin))
        .expect("install with linux cache exe should succeed");

    let hooks_raw = fs::read_to_string(target_linux.join("hooks.json")).unwrap();
    assert!(
        !hooks_raw.contains("v0.16.3") && !hooks_raw.contains(".cache"),
        "Installed hooks.json must NOT pin versioned cache path. Got:\n{hooks_raw}"
    );
    let hooks_val: serde_json::Value = serde_json::from_str(&hooks_raw).unwrap();
    assert_eq!(
        hooks_val["xgauntlet"]["PreToolUse"][0]["hooks"][0]["command"].as_str(),
        Some("xgauntlet hook antigravity")
    );
    assert_eq!(
        hooks_val["xgauntlet"]["PreInvocation"][0]["command"].as_str(),
        Some("xgauntlet telemetry --format antigravity-hook")
    );

    // 2. Custom $XDG_CACHE_HOME cache path: <xdg>/xgauntlet/v0.16.3/xgauntlet
    let xdg_cache_bin = temp
        .path()
        .join("custom-xdg-cache/xgauntlet/v0.16.3/xgauntlet");
    fs::create_dir_all(xdg_cache_bin.parent().unwrap()).unwrap();
    fs::write(&xdg_cache_bin, "fake-bin").unwrap();

    let target_xdg = temp.path().join("plugin_xdg");
    install_into_directory_with_exe("custom", &target_xdg, &opts, Some(&xdg_cache_bin))
        .expect("install with xdg cache exe should succeed");

    let xdg_hooks_raw = fs::read_to_string(target_xdg.join("hooks.json")).unwrap();
    let xdg_hooks: serde_json::Value = serde_json::from_str(&xdg_hooks_raw).unwrap();
    assert_eq!(
        xdg_hooks["xgauntlet"]["PreToolUse"][0]["hooks"][0]["command"].as_str(),
        Some("xgauntlet hook antigravity")
    );
    assert_eq!(
        xdg_hooks["xgauntlet"]["PreInvocation"][0]["command"].as_str(),
        Some("xgauntlet telemetry --format antigravity-hook")
    );

    // 3. Windows %LOCALAPPDATA%\xgauntlet\vX.Y.Z\xgauntlet.exe (including prerelease)
    let win_cache = r"C:\Users\Alice\AppData\Local\xgauntlet\v0.16.3\xgauntlet.exe";
    let win_prerelease = r"C:\Users\Alice\AppData\Local\xgauntlet\v1.2.3-rc.1\xgauntlet.exe";
    assert!(
        is_version_pinned_cache_path(win_cache),
        "Windows LOCALAPPDATA versioned cache path must be detected"
    );
    assert!(
        is_version_pinned_cache_path(win_prerelease),
        "Windows prerelease versioned cache path must be detected"
    );
    assert_eq!(
        resolve_hook_binary_for_exe(Some(Path::new(win_cache))),
        "xgauntlet"
    );

    // 4. Quoted path with spaces inside cache dir
    let quoted_cmd = r#""/Users/Jane Doe/.cache/xgauntlet/v0.16.3/xgauntlet" hook antigravity"#;
    assert!(
        command_uses_version_pinned_cache_path(quoted_cmd),
        "Quoted spaced cache path in hook command must be detected"
    );
}

#[test]
fn test_ac1_plugin_install_preserves_explicit_non_cached_stable_binary_path() {
    let temp = TempDir::new("ac1_stable_exe");
    let opts = default_install_options();

    let stable_bin = temp.path().join("opt/My Tools/xgauntlet");
    fs::create_dir_all(stable_bin.parent().unwrap()).unwrap();
    fs::write(&stable_bin, "fake-bin").unwrap();

    assert!(!is_version_pinned_cache_path(&stable_bin.to_string_lossy()));
    assert!(!is_version_pinned_cache_path("/usr/local/bin/xgauntlet"));
    assert!(!is_version_pinned_cache_path(
        r"C:\Program Files\xgauntlet\xgauntlet.exe"
    ));

    let target = temp.path().join("plugin_stable");
    install_into_directory_with_exe("custom", &target, &opts, Some(&stable_bin))
        .expect("install with explicit stable binary should succeed");

    let hooks_raw = fs::read_to_string(target.join("hooks.json")).unwrap();
    let hooks_val: serde_json::Value = serde_json::from_str(&hooks_raw).unwrap();
    let expected_hook = format!("\"{}\" hook antigravity", stable_bin.display());
    let expected_telem = format!(
        "\"{}\" telemetry --format antigravity-hook",
        stable_bin.display()
    );
    assert_eq!(
        hooks_val["xgauntlet"]["PreToolUse"][0]["hooks"][0]["command"].as_str(),
        Some(expected_hook.as_str())
    );
    assert_eq!(
        hooks_val["xgauntlet"]["PreInvocation"][0]["command"].as_str(),
        Some(expected_telem.as_str())
    );
}

// ============================================================================
// AC2: doctor — Global plugin version drift & pinned cache paths
// ============================================================================

#[test]
fn test_ac2_doctor_warns_on_global_plugin_version_drift_and_pinned_hooks() {
    let temp = TempDir::new("ac2_plugin_drift");
    let ws = temp.path().join("ws");
    let home = temp.path().join("home");
    fs::create_dir_all(&ws).unwrap();

    let plugin_dir = home.join(".gemini/config/plugins/xgauntlet");
    fs::create_dir_all(&plugin_dir).unwrap();
    fs::write(
        plugin_dir.join("plugin.json"),
        r#"{"name":"xgauntlet","version":"0.14.0"}"#,
    )
    .unwrap();
    fs::write(
        plugin_dir.join("hooks.json"),
        r#"{
  "xgauntlet": {
    "enabled": true,
    "PreToolUse": [
      {
        "matcher": "*",
        "hooks": [
          { "type": "command", "command": "/home/dev/.cache/xgauntlet/v0.14.0/xgauntlet hook antigravity" }
        ]
      }
    ],
    "PreInvocation": [
      { "type": "command", "command": "C:\\Users\\dev\\AppData\\Local\\xgauntlet\\v0.14.0\\xgauntlet.exe telemetry --format antigravity-hook" }
    ]
  }
}"#,
    )
    .unwrap();

    for platform in [PlatformTarget::Linux, PlatformTarget::Windows] {
        let checks = check_harnesses_in_home(&ws, &home, platform);

        let ver_check = checks
            .iter()
            .find(|c| c.name == "harness_antigravity_plugin_version")
            .expect("Expected harness_antigravity_plugin_version check");
        assert_eq!(ver_check.category, DoctorCategory::Harnesses);
        assert_eq!(ver_check.status, DoctorCheckStatus::Warn);
        assert!(ver_check.message.contains("0.14.0"));
        assert!(ver_check.message.contains(xgauntlet_core::VERSION));
        assert!(ver_check
            .remediation
            .as_deref()
            .unwrap_or("")
            .contains("xgauntlet plugin install --force"));

        let pinned_check = checks
            .iter()
            .find(|c| c.name == "harness_antigravity_hooks_pinned_path")
            .expect("Expected harness_antigravity_hooks_pinned_path check");
        assert_eq!(pinned_check.category, DoctorCategory::Harnesses);
        assert_eq!(pinned_check.status, DoctorCheckStatus::Warn);
        assert!(pinned_check
            .remediation
            .as_deref()
            .unwrap_or("")
            .contains("xgauntlet plugin install --force"));
    }
}

#[test]
fn test_ac2_doctor_no_drift_warning_when_plugin_matches_version_and_unpinned() {
    let temp = TempDir::new("ac2_no_drift");
    let ws = temp.path().join("ws");
    let home = temp.path().join("home");
    fs::create_dir_all(&ws).unwrap();

    let plugin_dir = home.join(".gemini/config/plugins/xgauntlet");
    fs::create_dir_all(&plugin_dir).unwrap();
    fs::write(
        plugin_dir.join("plugin.json"),
        format!(
            r#"{{"name":"xgauntlet","version":"{}"}}"#,
            xgauntlet_core::VERSION
        ),
    )
    .unwrap();
    fs::write(
        plugin_dir.join("hooks.json"),
        r#"{
  "xgauntlet": {
    "enabled": true,
    "PreToolUse": [
      {
        "matcher": "*",
        "hooks": [
          { "type": "command", "command": "xgauntlet hook antigravity" }
        ]
      }
    ],
    "PreInvocation": [
      { "type": "command", "command": "xgauntlet telemetry --format antigravity-hook" }
    ]
  }
}"#,
    )
    .unwrap();

    let checks = check_harnesses_in_home(&ws, &home, PlatformTarget::Linux);
    assert!(
        !checks
            .iter()
            .any(|c| c.name == "harness_antigravity_plugin_version"),
        "Must NOT emit plugin version drift warning when version matches"
    );
    assert!(
        !checks
            .iter()
            .any(|c| c.name == "harness_antigravity_hooks_pinned_path"),
        "Must NOT emit pinned hook path warning when hooks are unpinned"
    );
}

// ============================================================================
// AC3: doctor — Duplicate hooks between .agents/hooks.json and global plugin
// ============================================================================

#[test]
fn test_ac3_doctor_warns_on_duplicate_workspace_and_global_plugin_hooks() {
    let temp = TempDir::new("ac3_dup_ws_global");
    let ws = temp.path().join("ws");
    let home = temp.path().join("home");
    fs::create_dir_all(ws.join(".agents")).unwrap();

    let active_hooks = r#"{
  "xgauntlet": {
    "enabled": true,
    "PreToolUse": [
      { "matcher": "*", "hooks": [{ "type": "command", "command": "xgauntlet hook antigravity" }] }
    ],
    "PreInvocation": [
      { "type": "command", "command": "xgauntlet telemetry --format antigravity-hook" }
    ]
  }
}"#;
    fs::write(ws.join(".agents/hooks.json"), active_hooks).unwrap();

    let plugin_dir = home.join(".gemini/config/plugins/xgauntlet");
    fs::create_dir_all(&plugin_dir).unwrap();
    fs::write(
        plugin_dir.join("plugin.json"),
        format!(
            r#"{{"name":"xgauntlet","version":"{}"}}"#,
            xgauntlet_core::VERSION
        ),
    )
    .unwrap();
    fs::write(plugin_dir.join("hooks.json"), active_hooks).unwrap();

    let checks = check_harnesses_in_home(&ws, &home, PlatformTarget::Linux);
    let dup = checks
        .iter()
        .find(|c| c.name == "harness_antigravity_workspace_hooks_duplication")
        .expect("Expected harness_antigravity_workspace_hooks_duplication check");
    assert_eq!(dup.category, DoctorCategory::Harnesses);
    assert_eq!(dup.status, DoctorCheckStatus::Warn);
    let detail = dup.detail.as_deref().unwrap_or("");
    assert!(detail.contains(".agents/hooks.json") || detail.contains(".agents\\hooks.json"));
    assert!(detail.contains("hooks.json"));
    assert!(dup
        .remediation
        .as_deref()
        .is_some_and(|r| !r.trim().is_empty()));
}

#[test]
fn test_ac3_doctor_no_duplicate_warning_when_workspace_hooks_disabled_or_absent() {
    let temp = TempDir::new("ac3_no_dup");
    let ws_disabled = temp.path().join("ws_disabled");
    let ws_absent = temp.path().join("ws_absent");
    let home = temp.path().join("home");
    fs::create_dir_all(ws_disabled.join(".agents")).unwrap();
    fs::create_dir_all(&ws_absent).unwrap();

    let plugin_dir = home.join(".gemini/config/plugins/xgauntlet");
    fs::create_dir_all(&plugin_dir).unwrap();
    fs::write(
        plugin_dir.join("plugin.json"),
        format!(
            r#"{{"name":"xgauntlet","version":"{}"}}"#,
            xgauntlet_core::VERSION
        ),
    )
    .unwrap();
    fs::write(
        plugin_dir.join("hooks.json"),
        r#"{
  "xgauntlet": {
    "enabled": true,
    "PreToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command": "xgauntlet hook antigravity" }] }]
  }
}"#,
    )
    .unwrap();

    fs::write(
        ws_disabled.join(".agents/hooks.json"),
        r#"{
  "xgauntlet": {
    "enabled": false,
    "PreToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command": "xgauntlet hook antigravity" }] }]
  }
}"#,
    )
    .unwrap();

    let checks_disabled = check_harnesses_in_home(&ws_disabled, &home, PlatformTarget::Linux);
    assert!(!checks_disabled
        .iter()
        .any(|c| c.name == "harness_antigravity_workspace_hooks_duplication"));

    let checks_absent = check_harnesses_in_home(&ws_absent, &home, PlatformTarget::Linux);
    assert!(!checks_absent
        .iter()
        .any(|c| c.name == "harness_antigravity_workspace_hooks_duplication"));
}

// ============================================================================
// AC4: doctor — Stale .xgauntlet/active_task & outdated local HUD template
// ============================================================================

#[test]
fn test_ac4_doctor_warns_on_stale_active_task_binding_done_and_missing() {
    let temp = TempDir::new("ac4_stale_binding");

    // Sub-case A: bound to DONE task
    let ws_done = temp.path().join("ws_done");
    create_minimal_valid_workspace(&ws_done);
    fs::create_dir_all(ws_done.join(".xgauntlet")).unwrap();
    fs::write(
        ws_done.join("tasks/050-finished.md"),
        "---\ntype: Task Package\ntitle: \"Task 050: Finished\"\nstatus: done\n---\n# Done\n",
    )
    .unwrap();
    fs::write(ws_done.join(".xgauntlet/active_task"), "050-finished\n").unwrap();

    let expected_done_msg = inspect_stale_task_binding(&ws_done)
        .expect("stale binding expected")
        .warning_message();
    let done_checks = check_governance(&ws_done);
    let done_item = done_checks
        .iter()
        .find(|c| c.name == "governance_active_task_binding")
        .expect("Expected governance_active_task_binding warning for DONE task");
    assert_eq!(done_item.status, DoctorCheckStatus::Warn);
    assert_eq!(done_item.message, expected_done_msg);
    assert!(done_item.message.contains("xgauntlet task unbind"));
    assert_eq!(
        fs::read_to_string(ws_done.join(".xgauntlet/active_task")).unwrap(),
        "050-finished\n",
        "check_governance MUST remain strictly side-effect-free"
    );

    // Sub-case B: bound to missing task
    let ws_missing = temp.path().join("ws_missing");
    create_minimal_valid_workspace(&ws_missing);
    fs::create_dir_all(ws_missing.join(".xgauntlet")).unwrap();
    fs::write(
        ws_missing.join(".xgauntlet/active_task"),
        "999-does-not-exist\n",
    )
    .unwrap();

    let expected_missing_msg = inspect_stale_task_binding(&ws_missing)
        .expect("stale missing binding expected")
        .warning_message();
    let missing_checks = check_governance(&ws_missing);
    let missing_item = missing_checks
        .iter()
        .find(|c| c.name == "governance_active_task_binding")
        .expect("Expected governance_active_task_binding warning for missing task");
    assert_eq!(missing_item.status, DoctorCheckStatus::Warn);
    assert_eq!(missing_item.message, expected_missing_msg);

    // Sub-case C: bound to valid ACTIVE task -> no warning
    let ws_active = temp.path().join("ws_active");
    create_minimal_valid_workspace(&ws_active);
    fs::create_dir_all(ws_active.join(".xgauntlet")).unwrap();
    fs::write(
        ws_active.join("tasks/051-current.md"),
        "---\ntype: Task Package\ntitle: \"Task 051: Current\"\nstatus: active\n---\n# Active\n\n**Status**: `ACTIVE`\n\n## Acceptance Criteria\n- [ ] Valid active task\n",
    )
    .unwrap();
    fs::write(ws_active.join(".xgauntlet/active_task"), "051-current\n").unwrap();

    let active_checks = check_governance(&ws_active);
    assert!(
        !active_checks
            .iter()
            .any(|c| c.name == "governance_active_task_binding"),
        "Must NOT warn when .xgauntlet/active_task points to an active task"
    );
}

#[test]
fn test_ac4_doctor_warns_on_outdated_local_hud_template_without_session() {
    let temp = TempDir::new("ac4_hud_template");

    // Sub-case A: Outdated local HUD template missing Session: (even if prose elsewhere mentions Session)
    let ws_old = temp.path().join("ws_old");
    create_minimal_valid_workspace(&ws_old);
    fs::create_dir_all(ws_old.join(".agents")).unwrap();
    fs::write(
        ws_old.join(".agents/AGENTS.md"),
        r#"# Agent Guidelines: kant

## 📊 Standard Response HUD Protocol
> ### 🛡️ [Task: <Task Title / ID>] `[<Task Type>: <Phase>]`
> **Status**: `Phase: <SPEC | RED | GREEN | REFACTOR | GAUNTLET | DONE>` | `Gauntlet: <PASS | FAIL | STALE | NONE>` | `Git: <branch>@<oid> • <clean | dirty>`
> **Progress**: `Criteria: X/Y` | `Scope: <affected paths>`
> 💡 **Next Action:** <next>

Session handoff note in prose without the Session: field in the HUD card.
"#,
    )
    .unwrap();

    let old_checks = check_governance(&ws_old);
    let hud_warn = old_checks
        .iter()
        .find(|c| c.name == "governance_agents_hud_template")
        .expect("Expected governance_agents_hud_template warning when Session: is missing");
    assert_eq!(hud_warn.status, DoctorCheckStatus::Warn);
    assert!(hud_warn.message.contains("Session:"));

    // Sub-case B: Modern local HUD template with Session: -> no warning
    let ws_modern = temp.path().join("ws_modern");
    create_minimal_valid_workspace(&ws_modern);
    fs::create_dir_all(ws_modern.join(".agents")).unwrap();
    fs::write(
        ws_modern.join(".agents/AGENTS.md"),
        r#"# Agent Guidelines: xgauntlet

## 📊 Standard Response HUD Protocol
> ### 🛡️ [Task: <Task Title / ID>] `[<Task Type>: <Phase>]`
> **Status**: `Phase: <SPEC | RED | GREEN | REFACTOR | GAUNTLET | DONE>` | `Gauntlet: <PASS | FAIL | STALE | NONE>` | `Session: <Optimal|Aging|Saturated> (<N> turns • ~<tok>)` | `Git: <branch>@<oid>`
> 💡 **Next Action:** <next>
"#,
    )
    .unwrap();

    let modern_checks = check_governance(&ws_modern);
    assert!(
        !modern_checks
            .iter()
            .any(|c| c.name == "governance_agents_hud_template"),
        "Must NOT warn when local HUD template includes Session:"
    );

    // Sub-case C: Slim Task 110 project-only .agents/AGENTS.md without HUD template -> zero false positives
    let ws_slim = temp.path().join("ws_slim");
    create_minimal_valid_workspace(&ws_slim);
    fs::create_dir_all(ws_slim.join(".agents")).unwrap();
    fs::write(
        ws_slim.join(".agents/AGENTS.md"),
        "# Agent Guidelines: my-app\n\nProjekt-kontekst og lokale testkommandoer.\nSe global plugin rules/AGENTS.md for Standard Response HUD Protocol.\n",
    )
    .unwrap();

    let slim_checks = check_governance(&ws_slim);
    assert!(
        !slim_checks
            .iter()
            .any(|c| c.name == "governance_agents_hud_template"),
        "Must NOT emit false-positive HUD warning for slim project-only .agents/AGENTS.md"
    );
}

// ============================================================================
// End-to-End Integration: run_doctor across all 4 drift conditions (side-effect-free)
// ============================================================================

#[test]
fn test_end_to_end_run_doctor_detects_all_four_drift_conditions_side_effect_free() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let temp = TempDir::new("e2e_doctor");
    let ws = temp.path().join("ws");
    let home = temp.path().join("home");
    create_minimal_valid_workspace(&ws);
    fs::create_dir_all(ws.join(".xgauntlet")).unwrap();
    fs::create_dir_all(ws.join(".agents")).unwrap();

    let done_task =
        "---\ntype: Task Package\ntitle: \"Task 001: Done\"\nstatus: done\n---\n# Done\n";
    let active_task_binding = "001-done\n";
    let ws_hooks = r#"{
  "xgauntlet": {
    "enabled": true,
    "PreToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command": "xgauntlet hook antigravity" }] }],
    "PreInvocation": [{ "type": "command", "command": "xgauntlet telemetry --format antigravity-hook" }]
  }
}"#;
    let old_agents_md = "# Agent Guidelines: legacy\n\n## 📊 Standard Response HUD Protocol\n> **Status**: `Phase: <SPEC>` | `Gauntlet: <NONE>` | `Git: <main>`\n";

    fs::write(ws.join("tasks/001-done.md"), done_task).unwrap();
    fs::write(ws.join(".xgauntlet/active_task"), active_task_binding).unwrap();
    fs::write(ws.join(".agents/hooks.json"), ws_hooks).unwrap();
    fs::write(ws.join(".agents/AGENTS.md"), old_agents_md).unwrap();

    let plugin_dir = home.join(".gemini/config/plugins/xgauntlet");
    fs::create_dir_all(&plugin_dir).unwrap();
    let plugin_json = r#"{"name":"xgauntlet","version":"0.14.0"}"#;
    let global_hooks = r#"{
  "xgauntlet": {
    "enabled": true,
    "PreToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command": "/home/dev/.cache/xgauntlet/v0.14.0/xgauntlet hook antigravity" }] }],
    "PreInvocation": [{ "type": "command", "command": "xgauntlet telemetry --format antigravity-hook" }]
  }
}"#;
    fs::write(plugin_dir.join("plugin.json"), plugin_json).unwrap();
    fs::write(plugin_dir.join("hooks.json"), global_hooks).unwrap();

    let _env_guard = HomeEnvGuard::set(&home);

    let harness_report = run_doctor(&DoctorOptions {
        workspace: ws.clone(),
        verbose: true,
        strict: false,
        category: Some(DoctorCategory::Harnesses),
        fix: false,
    })
    .expect("run_doctor harnesses must succeed");

    let gov_report = run_doctor(&DoctorOptions {
        workspace: ws.clone(),
        verbose: true,
        strict: false,
        category: Some(DoctorCategory::Governance),
        fix: false,
    })
    .expect("run_doctor governance must succeed");

    assert_eq!(harness_report.verdict, DoctorVerdict::Degraded);
    assert_eq!(gov_report.verdict, DoctorVerdict::Degraded);

    for expected_harness_warn in [
        "harness_antigravity_plugin_version",
        "harness_antigravity_hooks_pinned_path",
        "harness_antigravity_workspace_hooks_duplication",
    ] {
        assert!(
            harness_report
                .checks
                .iter()
                .any(|c| c.name == expected_harness_warn && c.status == DoctorCheckStatus::Warn),
            "Missing expected harness warning '{expected_harness_warn}'"
        );
    }

    for expected_gov_warn in [
        "governance_active_task_binding",
        "governance_agents_hud_template",
    ] {
        assert!(
            gov_report
                .checks
                .iter()
                .any(|c| c.name == expected_gov_warn && c.status == DoctorCheckStatus::Warn),
            "Missing expected governance warning '{expected_gov_warn}'"
        );
    }

    // Side-effect-free verification
    assert_eq!(
        fs::read_to_string(ws.join(".xgauntlet/active_task")).unwrap(),
        active_task_binding
    );
    assert_eq!(
        fs::read_to_string(ws.join(".agents/hooks.json")).unwrap(),
        ws_hooks
    );
    assert_eq!(
        fs::read_to_string(ws.join(".agents/AGENTS.md")).unwrap(),
        old_agents_md
    );
    assert_eq!(
        fs::read_to_string(plugin_dir.join("plugin.json")).unwrap(),
        plugin_json
    );
    assert_eq!(
        fs::read_to_string(plugin_dir.join("hooks.json")).unwrap(),
        global_hooks
    );
}
