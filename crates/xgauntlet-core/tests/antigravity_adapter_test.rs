//! Tests for Google Antigravity 2.6.0 adapter protocol, tool normalization, and workspace resolution.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use xgauntlet_core::features::adapters::antigravity::AntigravityAdapter;
use xgauntlet_core::features::adapters::get_adapter;
use xgauntlet_core::features::policy::{EnforcementContext, ToolActionType};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "xg_ag_test_{name}_{}_{seq}_{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn test_antigravity_2_6_tools_normalization() {
    let adapter = get_adapter("antigravity").expect("antigravity adapter");

    // Antigravity 2.6 write tools
    for (tool, key) in [("write_file", "Path"), ("edit_file", "Path")] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": tool,
                "args": { key: "crates/xgauntlet-core/src/lib.rs" }
            }
        });
        let n = adapter.normalize_tool_call(&payload);
        assert_eq!(n.action_type, ToolActionType::WriteFile);
        assert_eq!(n.target_resource, "crates/xgauntlet-core/src/lib.rs");
    }

    // Truly passive/interactive read, UI, and dialog tools without file path -> ReadFile
    for tool in [
        "ask_question",
        "list_plugin_accounts",
        "search_marketplace",
        "search_web",
        "update_focus",
        "update_steps",
    ] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": tool,
                "args": { "query": "test query" }
            }
        });
        let n = adapter.normalize_tool_call(&payload);
        assert_eq!(
            n.action_type,
            ToolActionType::ReadFile,
            "tool {tool} should map to ReadFile"
        );
        assert_eq!(n.target_resource, "");
    }

    // manage_task strictly with Action: "list", "status", or "kill" (case-insensitive) -> ReadFile
    for action in ["list", "status", "kill", "LIST", "Status", "KILL"] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": "manage_task",
                "args": { "Action": action }
            }
        });
        let n = adapter.normalize_tool_call(&payload);
        assert_eq!(
            n.action_type,
            ToolActionType::ReadFile,
            "manage_task with action '{action}' should map to ReadFile"
        );
        assert_eq!(n.target_resource, "");
    }

    // Daemon/cron schedule remains Other (fail-closed)
    let schedule_payload = serde_json::json!({
        "toolCall": {
            "name": "schedule",
            "args": { "DurationSeconds": 60, "Prompt": "check" }
        }
    });
    assert_eq!(
        adapter.normalize_tool_call(&schedule_payload).action_type,
        ToolActionType::Other,
        "tool schedule must map to Other"
    );

    // Delegation & subagent coordination tools -> ToolActionType::Delegate (ADR 0014)
    for tool in [
        "invoke_subagent",
        "define_subagent",
        "manage_subagents",
        "send_message",
    ] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": tool,
                "args": { "Role": "subagent", "Prompt": "do work" }
            }
        });
        let n = adapter.normalize_tool_call(&payload);
        assert_eq!(
            n.action_type,
            ToolActionType::Delegate,
            "tool {tool} must map to Delegate"
        );
    }

    // manage_task with send_input or missing/unknown action -> Other (fail-closed)
    for bad_args in [
        serde_json::json!({ "Action": "send_input", "TaskId": "task_1", "Input": "yes" }),
        serde_json::json!({ "Action": "destroy" }),
        serde_json::json!({ "question": "Are you ready?" }),
        serde_json::json!({}),
    ] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": "manage_task",
                "args": bad_args
            }
        });
        let n = adapter.normalize_tool_call(&payload);
        assert_eq!(
            n.action_type,
            ToolActionType::Other,
            "mutating or invalid manage_task must map to Other"
        );
    }
}

#[test]
fn test_antigravity_2_6_hook_handler_protocol() {
    let adapter = get_adapter("antigravity").expect("antigravity adapter");
    let temp = TempDir::new("antigravity_hook_2_6");
    let ws = &temp.path;

    // Antigravity 2.6 read_file with absolute path inside workspace
    let abs_read = ws.join("README.md").display().to_string();
    let read_file_json = serde_json::json!({
        "toolCall": {
            "name": "read_file",
            "args": { "Path": abs_read }
        }
    })
    .to_string();
    let (code_rf, out_rf) = adapter.handle_hook(ws, &read_file_json);
    assert_eq!(code_rf, 0);
    assert!(
        out_rf.contains("\"decision\":\"allow\"") || out_rf.contains("\"decision\": \"allow\"")
    );

    // Antigravity 2.6 interactive metadata tool (ask_question)
    let ask_json = serde_json::json!({
        "toolCall": {
            "name": "ask_question",
            "args": { "questions": [] }
        }
    })
    .to_string();
    let (code_ask, out_ask) = adapter.handle_hook(ws, &ask_json);
    assert_eq!(code_ask, 0);
    assert!(
        out_ask.contains("\"decision\":\"allow\"") || out_ask.contains("\"decision\": \"allow\"")
    );
}

#[test]
fn test_antigravity_resolve_effective_workspace_and_containment() {
    let temp = TempDir::new("effective_ws_test");
    let empty_dir = temp.path.join("empty_dir");
    let true_ws = temp.path.join("project");
    fs::create_dir_all(&empty_dir).unwrap();
    fs::create_dir_all(&true_ws).unwrap();
    fs::create_dir_all(true_ws.join("tasks")).unwrap();

    // 1. From workspacePaths payload field when incoming ws is not a valid workspace
    let payload1 = serde_json::json!({
        "workspacePaths": [true_ws.to_str().unwrap()]
    });
    let resolved = AntigravityAdapter::resolve_effective_workspace(&empty_dir, &payload1);
    assert_eq!(resolved, true_ws);

    // 2. Incoming ws is ALREADY a valid workspace: MUST be preserved unchanged!
    let payload_override = serde_json::json!({
        "workspacePaths": [empty_dir.to_str().unwrap()]
    });
    let resolved_preserved =
        AntigravityAdapter::resolve_effective_workspace(&true_ws, &payload_override);
    assert_eq!(resolved_preserved, true_ws);

    // 3. toolCall Path traversal is REMOVED: does NOT change workspace
    let external_repo = temp.path.join("other_repo");
    let subfile = external_repo.join("src").join("ui").join("app.rs");
    fs::create_dir_all(subfile.parent().unwrap()).unwrap();
    fs::write(&subfile, "// external file").unwrap();
    fs::create_dir_all(external_repo.join("tasks")).unwrap();

    let payload_traversal = serde_json::json!({
        "toolCall": {
            "name": "edit_file",
            "args": {
                "Path": subfile.to_str().unwrap()
            }
        }
    });
    let resolved_no_traversal =
        AntigravityAdapter::resolve_effective_workspace(&true_ws, &payload_traversal);
    assert_eq!(
        resolved_no_traversal, true_ws,
        "toolCall.args.Path must never override valid workspace"
    );

    // 4. Fallback when no metadata present
    let payload_empty = serde_json::json!({});
    let resolved_fallback =
        AntigravityAdapter::resolve_effective_workspace(&empty_dir, &payload_empty);
    assert_eq!(resolved_fallback, empty_dir);
}

#[test]
fn test_antigravity_workspace_containment_denies_outside_repo() {
    let adapter = get_adapter("antigravity").expect("antigravity adapter");
    let temp = TempDir::new("containment_test");
    let repo_a = temp.path.join("repo_a");
    let repo_b = temp.path.join("repo_b");
    fs::create_dir_all(&repo_a).unwrap();
    fs::create_dir_all(&repo_b).unwrap();

    // Mark repo_a as a valid workspace
    fs::create_dir_all(repo_a.join("tasks")).unwrap();
    fs::write(repo_a.join("gauntlet.toml"), "[project]\nname=\"repo_a\"").unwrap();

    // File in external repo_b
    let ext_file = repo_b.join("secret.txt");
    fs::write(&ext_file, "secret data").unwrap();

    // PreToolUse attempting to write to external file in repo_b
    let write_payload = serde_json::json!({
        "toolCall": {
            "name": "write_file",
            "args": {
                "Path": ext_file.to_str().unwrap(),
                "Content": "compromised"
            }
        }
    })
    .to_string();

    let (code, output) = adapter.handle_hook(&repo_a, &write_payload);
    assert_eq!(
        code, 1,
        "Attempt to write outside workspace repo must be denied"
    );
    assert!(
        output.contains("\"decision\":\"deny\"") || output.contains("\"decision\": \"deny\""),
        "Expected deny decision, got: {output}"
    );
}

#[test]
fn test_antigravity_exit_plan_mode_whitelist_and_fail_closed_other() {
    let adapter = get_adapter("antigravity").expect("antigravity adapter");
    let temp = TempDir::new("exit_plan_mode_test");
    let ws = &temp.path;

    // 1. exit_plan_mode normalizes to ReadFile with empty target_resource
    for tool_name in ["exit_plan_mode", "Exit_Plan_Mode"] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": tool_name,
                "args": {}
            }
        });
        let normalized = adapter.normalize_tool_call(&payload);
        assert_eq!(
            normalized.action_type,
            ToolActionType::ReadFile,
            "{tool_name} must normalize to ToolActionType::ReadFile"
        );
        assert_eq!(normalized.target_resource, "");

        // 2. Full hook evaluation must allow exit_plan_mode
        let hook_payload = payload.to_string();
        let (code, output) = adapter.handle_hook(ws, &hook_payload);
        assert_eq!(
            code, 0,
            "{tool_name} must be allowed by PreToolUse hook policy, got: {output}"
        );
        assert!(
            output.contains("\"decision\":\"allow\"") || output.contains("\"decision\": \"allow\""),
            "Expected allow decision for {tool_name}, got: {output}"
        );
    }

    // 3. Unknown Other tools must still normalize to Other and remain blocked fail-closed
    let unknown_payload = serde_json::json!({
        "toolCall": {
            "name": "unknown_control_tool",
            "args": {}
        }
    });
    let unknown_norm = adapter.normalize_tool_call(&unknown_payload);
    assert_eq!(unknown_norm.action_type, ToolActionType::Other);

    let (bad_code, bad_output) = adapter.handle_hook(ws, &unknown_payload.to_string());
    assert_eq!(bad_code, 1, "Unknown Other tools must remain denied");
    assert!(
        bad_output.contains("\"decision\":\"deny\"")
            || bad_output.contains("\"decision\": \"deny\""),
        "Expected deny decision for unknown tool, got: {bad_output}"
    );
}

#[test]
fn test_antigravity_enter_plan_mode_whitelist_and_fail_closed_other() {
    let adapter = get_adapter("antigravity").expect("antigravity adapter");

    let temp_none = TempDir::new("enter_plan_mode_none");
    let ws_none = &temp_none.path;
    assert!(
        !EnforcementContext::from_workspace(ws_none, false).has_active_task,
        "temp_none fixture must represent Task: NONE"
    );

    let temp_active = TempDir::new("enter_plan_mode_active");
    let ws_active = &temp_active.path;
    fs::create_dir_all(ws_active.join("tasks")).unwrap();
    fs::write(
        ws_active.join("tasks/001-active-task.md"),
        r#"---
type: Task Package
title: "Task 001: Active Task"
description: "Active task fixture"
status: active
scope:
  - "src/lib.rs"
test_refs:
  - "tests/lib_test.rs"
---

# Task 001: Active Task

**Status**: `ACTIVE`

## Acceptance Criteria
- [ ] Active task criterion
"#,
    )
    .unwrap();
    assert!(
        EnforcementContext::from_workspace(ws_active, false).has_active_task,
        "temp_active fixture must resolve an active task"
    );

    // 1. enter_plan_mode normalizes to ReadFile with empty target_resource and is allowed
    for tool_name in ["enter_plan_mode", "Enter_Plan_Mode"] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": tool_name,
                "args": {}
            }
        });
        let normalized = adapter.normalize_tool_call(&payload);
        assert_eq!(
            normalized.action_type,
            ToolActionType::ReadFile,
            "{tool_name} must normalize to ToolActionType::ReadFile"
        );
        assert_eq!(normalized.target_resource, "");

        let hook_payload = payload.to_string();
        for (label, ws) in [("Task: NONE", ws_none), ("active task", ws_active)] {
            let (code, output) = adapter.handle_hook(ws, &hook_payload);
            assert_eq!(
                code, 0,
                "{tool_name} must be allowed under {label}, got: {output}"
            );
            assert!(
                output.contains("\"decision\":\"allow\"")
                    || output.contains("\"decision\": \"allow\""),
                "Expected allow decision for {tool_name} under {label}, got: {output}"
            );
        }
    }

    // 2. Unknown Other tools must still normalize to Other and remain blocked fail-closed (4038)
    let unknown_payload = serde_json::json!({
        "toolCall": {
            "name": "unknown_control_tool",
            "args": {}
        }
    });
    let unknown_norm = adapter.normalize_tool_call(&unknown_payload);
    assert_eq!(unknown_norm.action_type, ToolActionType::Other);

    for (label, ws) in [("Task: NONE", ws_none), ("active task", ws_active)] {
        let verdict = adapter.evaluate_invocation(ws, &unknown_payload);
        assert!(
            !verdict.allowed,
            "Unknown tool must be denied under {label}"
        );
        assert_eq!(
            verdict.reason_code,
            Some(4038),
            "Unknown tool must fail closed with 4038 under {label}"
        );

        let (bad_code, bad_output) = adapter.handle_hook(ws, &unknown_payload.to_string());
        assert_eq!(
            bad_code, 1,
            "Unknown Other tools must remain denied under {label}"
        );
        assert!(
            bad_output.contains("\"decision\":\"deny\"")
                || bad_output.contains("\"decision\": \"deny\""),
            "Expected deny decision for unknown tool under {label}, got: {bad_output}"
        );
    }
}

#[test]
fn test_task_111_antigravity_ui_control_and_manage_task_kill_allowlist() {
    let adapter = get_adapter("antigravity").expect("antigravity adapter");

    let temp_none = TempDir::new("task_111_none");
    let ws_none = &temp_none.path;
    assert!(
        !EnforcementContext::from_workspace(ws_none, false).has_active_task,
        "temp_none fixture must represent Task: NONE"
    );

    let temp_active = TempDir::new("task_111_active");
    let ws_active = &temp_active.path;
    fs::create_dir_all(ws_active.join("tasks")).unwrap();
    fs::write(
        ws_active.join("tasks/001-active-task.md"),
        r#"---
type: Task Package
title: "Task 001: Active Task"
description: "Active task fixture"
status: active
scope:
  - "src/lib.rs"
test_refs:
  - "tests/lib_test.rs"
---

# Task 001: Active Task

**Status**: `ACTIVE`

## Acceptance Criteria
- [ ] Active task criterion
"#,
    )
    .unwrap();
    assert!(
        EnforcementContext::from_workspace(ws_active, false).has_active_task,
        "temp_active fixture must resolve an active task"
    );

    // 1. update_focus & update_steps are allowed across both Task: NONE and active task
    for (tool_name, args) in [
        (
            "update_focus",
            serde_json::json!({ "focus": "Running tests" }),
        ),
        (
            "Update_Focus",
            serde_json::json!({ "focus": "Inspecting code" }),
        ),
        ("update_steps", serde_json::json!({ "steps": [] })),
        ("Update_Steps", serde_json::json!({ "steps": [] })),
    ] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": tool_name,
                "args": args
            }
        });
        let norm = adapter.normalize_tool_call(&payload);
        assert_eq!(norm.action_type, ToolActionType::ReadFile);
        assert_eq!(norm.target_resource, "");

        let hook_payload = payload.to_string();
        for (label, ws) in [("Task: NONE", ws_none), ("active task", ws_active)] {
            let (code, output) = adapter.handle_hook(ws, &hook_payload);
            assert_eq!(
                code, 0,
                "{tool_name} must be allowed under {label}, got: {output}"
            );
            assert!(
                output.contains("\"decision\":\"allow\"")
                    || output.contains("\"decision\": \"allow\""),
                "Expected allow decision for {tool_name} under {label}, got: {output}"
            );
        }
    }

    // 2. manage_task(Action: "kill") is allowed across phases; send_input stays denied (4038)
    for kill_args in [
        serde_json::json!({ "Action": "kill", "TaskId": "task_1" }),
        serde_json::json!({ "action": "kill", "TaskId": "task_2" }),
    ] {
        let payload = serde_json::json!({
            "toolCall": {
                "name": "manage_task",
                "args": kill_args
            }
        });
        let norm = adapter.normalize_tool_call(&payload);
        assert_eq!(norm.action_type, ToolActionType::ReadFile);

        let hook_payload = payload.to_string();
        for (label, ws) in [("Task: NONE", ws_none), ("active task", ws_active)] {
            let (code, output) = adapter.handle_hook(ws, &hook_payload);
            assert_eq!(
                code, 0,
                "manage_task kill must be allowed under {label}, got: {output}"
            );
        }
    }

    let send_input_payload = serde_json::json!({
        "toolCall": {
            "name": "manage_task",
            "args": { "Action": "send_input", "TaskId": "task_1", "Input": "echo hi" }
        }
    });
    assert_eq!(
        adapter.normalize_tool_call(&send_input_payload).action_type,
        ToolActionType::Other
    );
    for (label, ws) in [("Task: NONE", ws_none), ("active task", ws_active)] {
        let verdict = adapter.evaluate_invocation(ws, &send_input_payload);
        assert!(
            !verdict.allowed,
            "manage_task send_input must stay denied under {label}"
        );
        assert_eq!(verdict.reason_code, Some(4038));

        let (code, output) = adapter.handle_hook(ws, &send_input_payload.to_string());
        assert_eq!(
            code, 1,
            "manage_task send_input must fail closed under {label}"
        );
        assert!(
            output.contains("\"decision\":\"deny\"") || output.contains("\"decision\": \"deny\"")
        );
    }

    // 3. Custom read-only subagent check recognizes update_focus & update_steps as read-only
    fs::create_dir_all(ws_active.join(".agents/agents")).unwrap();
    fs::write(
        ws_active.join(".agents/agents/focus-reader.md"),
        "---\ntools: [read_file, update_focus, update_steps]\n---\nReader agent.\n",
    )
    .unwrap();
    assert!(
        xgauntlet_core::features::adapters::delegation::is_custom_read_only_subagent(
            ws_active,
            "focus-reader"
        ),
        "custom subagent using update_focus/update_steps must still classify as read-only"
    );
}
