//! Acceptance tests for Task 108: Human-Only `task bind`/`unbind` Policy (`4041`)
//! & Safe Primary Checkout Fallback.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;
use xgauntlet_core::features::adapters::antigravity::AntigravityAdapter;
use xgauntlet_core::features::adapters::models::HarnessAdapter;
use xgauntlet_core::features::policy::{
    CapabilityRequest, DecisionVerdict, EnforcementContext, PolicyEvaluator, ToolActionType,
    WasmPolicyEngine,
};
use xgauntlet_core::features::tasks::parser::inspect_stale_task_binding;
use xgauntlet_core::features::tasks::resolve_active_task_id;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempWorkspace {
    path: PathBuf,
}

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        let count = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "xgauntlet_task108_{prefix}_{}_{count}_{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        let canon = path.canonicalize().unwrap();
        let normalized = canon
            .to_str()
            .and_then(|s| s.strip_prefix(r"\\?\"))
            .map(PathBuf::from)
            .unwrap_or(canon);
        Self { path: normalized }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn no_task_ctx() -> EnforcementContext {
    EnforcementContext {
        workspace_id: "ws-108".into(),
        has_active_task: false,
        active_task_id: String::new(),
        read_only: false,
        ..Default::default()
    }
}

fn active_task_ctx() -> EnforcementContext {
    EnforcementContext {
        workspace_id: "ws-108".into(),
        has_active_task: true,
        active_task_id: "108-human-only-task-bind-and-safe-primary-fallback".into(),
        read_only: false,
        allowed_scopes: vec!["**".into()],
        allowed_test_targets: vec!["crates/**".into()],
    }
}

fn to_engine_req(req: &CapabilityRequest) -> gauntlet_policy_engine::CapabilityRequest {
    gauntlet_policy_engine::CapabilityRequest {
        action_type: match req.action_type {
            ToolActionType::ReadFile => gauntlet_policy_engine::ToolActionType::ReadFile,
            ToolActionType::WriteFile => gauntlet_policy_engine::ToolActionType::WriteFile,
            ToolActionType::ExecuteCommand => {
                gauntlet_policy_engine::ToolActionType::ExecuteCommand
            }
            ToolActionType::Delegate => gauntlet_policy_engine::ToolActionType::Delegate,
            ToolActionType::Other => gauntlet_policy_engine::ToolActionType::Other,
        },
        raw_tool_name: req.raw_tool_name.clone(),
        target_resource: req.target_resource.clone(),
        payload_json: req.payload_json.clone(),
    }
}

fn to_engine_ctx(ctx: &EnforcementContext) -> gauntlet_policy_engine::EnforcementContext {
    gauntlet_policy_engine::EnforcementContext {
        workspace_id: ctx.workspace_id.clone(),
        has_active_task: ctx.has_active_task,
        active_task_id: ctx.active_task_id.clone(),
        read_only: ctx.read_only,
        allowed_scopes: ctx.allowed_scopes.clone(),
        allowed_test_targets: ctx.allowed_test_targets.clone(),
    }
}

fn assert_both_engines_deny_4041(
    wasm: &mut WasmPolicyEngine,
    req: &CapabilityRequest,
    ctx: &EnforcementContext,
    label: &str,
) {
    let ref_dec = gauntlet_policy_engine::evaluate(&to_engine_req(req), &to_engine_ctx(ctx));
    assert_eq!(
        ref_dec.verdict,
        gauntlet_policy_engine::DecisionVerdict::Deny,
        "Ref engine must deny '{label}' (has_active_task={}): {:?}",
        ctx.has_active_task,
        ref_dec
    );
    assert_eq!(
        ref_dec.reason_code, 4041,
        "Ref engine must deny '{label}' with 4041 (got {}): {}",
        ref_dec.reason_code, ref_dec.reason
    );

    let wasm_dec = wasm.evaluate(req, ctx).unwrap();
    assert_eq!(
        wasm_dec.verdict,
        DecisionVerdict::Deny,
        "WASM engine must deny '{label}' (has_active_task={}): {:?}",
        ctx.has_active_task,
        wasm_dec
    );
    assert_eq!(
        wasm_dec.reason_code, 4041,
        "WASM engine must deny '{label}' with 4041 (got {}): {}",
        wasm_dec.reason_code, wasm_dec.reason
    );
}

fn assert_both_engines_allow(
    wasm: &mut WasmPolicyEngine,
    req: &CapabilityRequest,
    ctx: &EnforcementContext,
    expected_code: u32,
    label: &str,
) {
    let ref_dec = gauntlet_policy_engine::evaluate(&to_engine_req(req), &to_engine_ctx(ctx));
    assert_eq!(
        ref_dec.verdict,
        gauntlet_policy_engine::DecisionVerdict::Allow,
        "Ref engine must allow '{label}' (has_active_task={}): {:?}",
        ctx.has_active_task,
        ref_dec
    );
    assert_eq!(ref_dec.reason_code, expected_code);

    let wasm_dec = wasm.evaluate(req, ctx).unwrap();
    assert_eq!(
        wasm_dec.verdict,
        DecisionVerdict::Allow,
        "WASM engine must allow '{label}' (has_active_task={}): {:?}",
        ctx.has_active_task,
        wasm_dec
    );
    assert_eq!(wasm_dec.reason_code, expected_code);
}

fn init_git_repo(dir: &Path) {
    assert!(Command::new("git")
        .args(["init"])
        .current_dir(dir)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(dir)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["config", "user.name", "Tester"])
        .current_dir(dir)
        .status()
        .unwrap()
        .success());
}

fn write_task_with_status(ws: &Path, id: &str, status_upper: &str, status_lower: &str) {
    let tasks_dir = ws.join("tasks");
    fs::create_dir_all(&tasks_dir).unwrap();
    let content = format!(
        "---\n\
         type: Task Package\n\
         title: \"Task {id}\"\n\
         status: {status_lower}\n\
         generated: {{ by: process:test, at: \"2026-11-22T18:00:00Z\" }}\n\
         scope:\n\
           - \"crates/**\"\n\
         test_refs:\n\
           - \"crates/tests/test_{id}.rs\"\n\
         ---\n\n\
         # Task {id}\n\n\
         **Status**: `{status_upper}`\n\n\
         ## 🎯 Formål\nTest task.\n\n\
         ## 📋 Acceptance Criteria\n- [ ] AC1\n\n\
         ## 🚫 Must NOT\n- None.\n"
    );
    fs::write(tasks_dir.join(format!("{id}.md")), content).unwrap();
}

// ============================================================================
// AC1: Human-only task bind / unbind across both Task: NONE and ACTIVE tasks
// ============================================================================

#[test]
fn test_ac1_human_only_task_bind_unbind_denied_with_4041() {
    let mut wasm = WasmPolicyEngine::new().unwrap();
    let bind_cmds = [
        "xgauntlet task bind --task 089",
        "xgauntlet task unbind",
        "npx xgauntlet task bind --task 089",
        "npx -y xgauntlet task unbind",
        "npx --yes xgauntlet task bind -t 089",
        "cargo run -p xgauntlet-cli -- task bind --task 089",
        "cargo run --package=xgauntlet-cli -- task unbind",
        "cargo run --bin xgauntlet -- task bind -t 089",
        "node packages/cli/bin/xgauntlet.js task bind --task 089",
        "xgauntlet status && xgauntlet task bind --task 089",
        "echo ok; xgauntlet task unbind",
    ];

    for ctx in [no_task_ctx(), active_task_ctx()] {
        for cmd in bind_cmds {
            let req = CapabilityRequest {
                action_type: ToolActionType::ExecuteCommand,
                raw_tool_name: "run_command".into(),
                target_resource: cmd.into(),
                payload_json: "{}".into(),
            };
            assert_both_engines_deny_4041(&mut wasm, &req, &ctx, cmd);
        }
    }
}

// ============================================================================
// AC1: Direct .xgauntlet/active_task mutation blocked (4041) via WriteFile & shell
// ============================================================================

#[test]
fn test_ac1_direct_active_task_file_mutations_denied_with_4041() {
    let mut wasm = WasmPolicyEngine::new().unwrap();
    let broad_active_ctx = EnforcementContext {
        workspace_id: "ws-108".into(),
        has_active_task: true,
        active_task_id: "108-test".into(),
        read_only: false,
        allowed_scopes: vec!["**".into(), ".xgauntlet/**".into()],
        allowed_test_targets: vec!["crates/**".into()],
    };

    for target in [
        ".xgauntlet/active_task",
        "./.xgauntlet/active_task",
        r".xgauntlet\active_task",
    ] {
        let req = CapabilityRequest {
            action_type: ToolActionType::WriteFile,
            raw_tool_name: "write_to_file".into(),
            target_resource: target.into(),
            payload_json: "{}".into(),
        };
        assert_both_engines_deny_4041(&mut wasm, &req, &broad_active_ctx, target);
    }

    let mutating_cmds = [
        "echo 089 > .xgauntlet/active_task",
        "echo 089 >.xgauntlet/active_task",
        "rm .xgauntlet/active_task",
        "rm -f .xgauntlet/active_task",
        "cp foo .xgauntlet/active_task",
        "mv foo .xgauntlet/active_task",
        "touch .xgauntlet/active_task",
        "tee .xgauntlet/active_task",
        "python3 -c \"open('.xgauntlet/active_task','w').write('089')\"",
    ];

    for cmd in mutating_cmds {
        let req = CapabilityRequest {
            action_type: ToolActionType::ExecuteCommand,
            raw_tool_name: "run_command".into(),
            target_resource: cmd.into(),
            payload_json: "{}".into(),
        };
        assert_both_engines_deny_4041(&mut wasm, &req, &broad_active_ctx, cmd);
    }

    // Non-false-positive checks under active task
    let commit_req = CapabilityRequest {
        action_type: ToolActionType::ExecuteCommand,
        raw_tool_name: "run_command".into(),
        target_resource: "git commit -m \"protect .xgauntlet/active_task\"".into(),
        payload_json: "{}".into(),
    };
    assert_both_engines_allow(
        &mut wasm,
        &commit_req,
        &broad_active_ctx,
        2005,
        "git commit mentioning .xgauntlet/active_task",
    );

    let ls_req = CapabilityRequest {
        action_type: ToolActionType::ExecuteCommand,
        raw_tool_name: "run_command".into(),
        target_resource: "ls -la .xgauntlet/active_task".into(),
        payload_json: "{}".into(),
    };
    assert_both_engines_allow(
        &mut wasm,
        &ls_req,
        &broad_active_ctx,
        2004,
        "ls -la .xgauntlet/active_task",
    );
}

// ============================================================================
// AC1: Adapter hook recovery message does NOT self-contradict on stale binding
// ============================================================================

#[test]
fn test_ac1_adapter_hook_human_only_recovery_does_not_contradict_with_stale_binding() {
    let ws = TempWorkspace::new("hook_recovery");
    fs::write(ws.path().join("gauntlet.toml"), "stack = \"rust\"\n").unwrap();
    write_task_with_status(ws.path(), "157-done", "DONE", "done");
    fs::create_dir_all(ws.path().join(".xgauntlet")).unwrap();
    fs::write(ws.path().join(".xgauntlet/active_task"), "157-done\n").unwrap();

    let adapter = AntigravityAdapter;
    for cmd in ["xgauntlet task unbind", "xgauntlet task bind --task 158"] {
        let payload = json!({
            "hookEventName": "PreToolUse",
            "tool_name": "run_command",
            "parameters": { "CommandLine": cmd }
        });
        let (code, output) = adapter.handle_hook(ws.path(), &payload.to_string());
        assert_ne!(code, 0, "Command '{cmd}' must be denied: {output}");
        assert!(
            output.contains("[XGAUNTLET POLICY BLOCKED]"),
            "Expected structured denial for '{cmd}': {output}"
        );
        assert!(
            output.contains("human-only") && output.contains("terminal"),
            "Recovery hint for '{cmd}' must mention human-only and terminal: {output}"
        );
        assert!(
            !output.contains("Recovery: ⚠️ Stale .xgauntlet/active_task"),
            "Recovery hint for '{cmd}' must NOT contradict itself with stale-binding unbind advice: {output}"
        );
    }
}

// ============================================================================
// AC2: Read-only task list & task status remain allowed (2004)
// ============================================================================

#[test]
fn test_ac2_read_only_task_list_and_status_remain_allowed() {
    let mut wasm = WasmPolicyEngine::new().unwrap();
    let allowed_cmds = [
        "xgauntlet task list",
        "xgauntlet task status",
        "xgauntlet task status -t 108",
        "npx xgauntlet task list",
        "npx xgauntlet task status",
        "cargo run -p xgauntlet-cli -- task list",
        "cargo run -p xgauntlet-cli -- task status",
    ];

    for ctx in [no_task_ctx(), active_task_ctx()] {
        for cmd in allowed_cmds {
            let req = CapabilityRequest {
                action_type: ToolActionType::ExecuteCommand,
                raw_tool_name: "run_command".into(),
                target_resource: cmd.into(),
                payload_json: "{}".into(),
            };
            assert_both_engines_allow(&mut wasm, &req, &ctx, 2004, cmd);
        }
    }
}

// ============================================================================
// AC3: Safe deterministic primary-checkout fallback in resolve_active_task_path
// ============================================================================

#[test]
fn test_ac3_primary_checkout_fallback_terminal_and_fail_closed_boundaries() {
    // 1. Primary repo + terminal statuses + exact 1 ACTIVE task -> falls back deterministically
    for (status_upper, status_lower) in [
        ("DONE", "done"),
        ("COMPLETED", "completed"),
        ("DEPRECATED", "deprecated"),
        ("SUPERSEDED", "superseded"),
        ("REJECTED", "rejected"),
    ] {
        let ws = TempWorkspace::new(&format!("primary_{status_lower}"));
        init_git_repo(ws.path());
        fs::write(ws.path().join("gauntlet.toml"), "stack = \"rust\"\n").unwrap();
        write_task_with_status(ws.path(), "157-terminal", status_upper, status_lower);
        write_task_with_status(ws.path(), "158-only-active", "ACTIVE", "active");
        fs::create_dir_all(ws.path().join(".xgauntlet")).unwrap();
        fs::write(ws.path().join(".xgauntlet/active_task"), "157-terminal\n").unwrap();

        assert_eq!(
            resolve_active_task_id(ws.path()).as_deref(),
            Some("158-only-active"),
            "Primary checkout with terminal '{status_upper}' binding and 1 active task must fall back"
        );
        assert!(
            inspect_stale_task_binding(ws.path()).is_some(),
            "inspect_stale_task_binding must remain side-effect-free for doctor warnings"
        );
        assert_eq!(
            fs::read_to_string(ws.path().join(".xgauntlet/active_task")).unwrap(),
            "157-terminal\n",
            "Fallback must not mutate .xgauntlet/active_task on disk"
        );
    }

    // 2. Primary repo + terminal binding + 2 ACTIVE tasks -> fail-closed None
    let ws_two = TempWorkspace::new("primary_two_active");
    init_git_repo(ws_two.path());
    write_task_with_status(ws_two.path(), "157-done", "DONE", "done");
    write_task_with_status(ws_two.path(), "158-alpha", "ACTIVE", "active");
    write_task_with_status(ws_two.path(), "159-beta", "ACTIVE", "active");
    fs::create_dir_all(ws_two.path().join(".xgauntlet")).unwrap();
    fs::write(ws_two.path().join(".xgauntlet/active_task"), "157-done\n").unwrap();
    assert_eq!(resolve_active_task_id(ws_two.path()), None);

    // 3. Primary repo + terminal binding + 0 ACTIVE tasks -> None
    let ws_zero = TempWorkspace::new("primary_zero_active");
    init_git_repo(ws_zero.path());
    write_task_with_status(ws_zero.path(), "157-done", "DONE", "done");
    fs::create_dir_all(ws_zero.path().join(".xgauntlet")).unwrap();
    fs::write(ws_zero.path().join(".xgauntlet/active_task"), "157-done\n").unwrap();
    assert_eq!(resolve_active_task_id(ws_zero.path()), None);

    // 4. Primary repo + missing binding + 1 ACTIVE task -> fail-closed None
    let ws_missing = TempWorkspace::new("primary_missing_bind");
    init_git_repo(ws_missing.path());
    write_task_with_status(ws_missing.path(), "158-only-active", "ACTIVE", "active");
    fs::create_dir_all(ws_missing.path().join(".xgauntlet")).unwrap();
    fs::write(
        ws_missing.path().join(".xgauntlet/active_task"),
        "999-missing\n",
    )
    .unwrap();
    assert_eq!(resolve_active_task_id(ws_missing.path()), None);

    // 5. Primary repo + non-terminal DRAFT binding + 1 ACTIVE task -> fail-closed None
    let ws_draft = TempWorkspace::new("primary_draft_bind");
    init_git_repo(ws_draft.path());
    write_task_with_status(ws_draft.path(), "157-draft", "DRAFT", "draft");
    write_task_with_status(ws_draft.path(), "158-only-active", "ACTIVE", "active");
    fs::create_dir_all(ws_draft.path().join(".xgauntlet")).unwrap();
    fs::write(
        ws_draft.path().join(".xgauntlet/active_task"),
        "157-draft\n",
    )
    .unwrap();
    assert_eq!(resolve_active_task_id(ws_draft.path()), None);

    // 6. Linked git worktree + terminal binding + 1 ACTIVE task -> fail-closed None
    let wt_parent = TempWorkspace::new("linked_wt_parent");
    let repo = wt_parent.path().join("repo");
    let wt = wt_parent.path().join("wt-157");
    fs::create_dir_all(&repo).unwrap();
    init_git_repo(&repo);
    fs::write(repo.join("gauntlet.toml"), "stack = \"rust\"\n").unwrap();
    write_task_with_status(&repo, "157-done", "DONE", "done");
    write_task_with_status(&repo, "158-only-active", "ACTIVE", "active");
    assert!(Command::new("git")
        .args(["add", "."])
        .current_dir(&repo)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["commit", "-m", "init"])
        .current_dir(&repo)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["worktree", "add", "-b", "wt/157", wt.to_str().unwrap()])
        .current_dir(&repo)
        .status()
        .unwrap()
        .success());
    fs::create_dir_all(wt.join(".xgauntlet")).unwrap();
    fs::write(wt.join(".xgauntlet/active_task"), "157-done\n").unwrap();
    assert!(
        wt.join(".git").is_file(),
        "Linked worktree must have .git file"
    );
    assert_eq!(
        resolve_active_task_id(&wt),
        None,
        "Linked worktree must stay fail-closed even with 1 active task"
    );
}
