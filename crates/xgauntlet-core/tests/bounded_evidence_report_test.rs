//! Acceptance tests for Task 124: Bounded Evidence Reports & PreToolUse Matcher Hygiene.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};
use xgauntlet_core::features::adapters::{AntigravityAdapter, HarnessAdapter};
use xgauntlet_core::features::checkpoint::provenance::{
    summarize_failure_output, verify_inverse_test_failure, TestProvenanceEvidence,
    TestProvenanceStatus, MAX_PROVENANCE_SUMMARY_CHARS,
};
use xgauntlet_core::features::evidence::{
    load_verification_report, save_verification_report, CheckStatus, CheckSummary,
    SessionLineageTrail, VerificationReport, MAX_MARKDOWN_LINEAGE_ENTRIES,
    MAX_MARKDOWN_PROVENANCE_ENTRIES,
};
use xgauntlet_core::features::gauntlet::{
    execute_gauntlet_pipeline, GauntletOptions, LayerDefinition,
};
use xgauntlet_core::features::plugin::get_embedded_hooks_manifest;

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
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
        let path = std::env::temp_dir().join(format!("xgauntlet_t124_{unique}"));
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

fn init_git_repo(path: &Path) {
    let _ = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(path)
        .output()
        .or_else(|_| {
            Command::new("git")
                .args(["init"])
                .current_dir(path)
                .output()
        });
    let _ = Command::new("git")
        .args(["config", "user.name", "Test Craftsman"])
        .current_dir(path)
        .output();
    let _ = Command::new("git")
        .args(["config", "user.email", "craftsman@xgauntlet.dev"])
        .current_dir(path)
        .output();
    let _ = Command::new("git")
        .args(["config", "core.autocrlf", "false"])
        .current_dir(path)
        .output();
}

fn git_commit_all(path: &Path, msg: &str) {
    assert!(Command::new("git")
        .args(["add", "-A"])
        .current_dir(path)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["commit", "-m", msg])
        .current_dir(path)
        .status()
        .unwrap()
        .success());
}

#[test]
fn test_ac1_summarize_failure_output_compacts_raw_cargo_logs() {
    let mut lines = Vec::new();
    for i in 0..195 {
        lines.push(format!(
            "   Compiling crate_{i} v0.1.0 (/path/to/crate_{i})"
        ));
    }
    lines.push("   Checking xgauntlet-core v0.1.0".to_string());
    lines.push("error[E0425]: cannot find value `missing_symbol` in this scope".to_string());
    for i in 0..203 {
        lines.push(format!("   note: noisy compiler trace line {i}"));
    }
    let raw_log = lines.join("\n");
    assert!(raw_log.lines().count() >= 400);

    let summary = summarize_failure_output(&raw_log, Some(101));

    assert!(!summary.is_empty());
    assert!(
        !summary.contains('\n'),
        "summary must be single-line: {summary}"
    );
    assert!(
        !summary.contains('\r'),
        "summary must not contain CR: {summary}"
    );
    assert!(
        summary.chars().count() <= MAX_PROVENANCE_SUMMARY_CHARS,
        "summary length {} exceeds {}: {summary}",
        summary.chars().count(),
        MAX_PROVENANCE_SUMMARY_CHARS
    );
    assert!(
        summary.contains("error[E0425]"),
        "summary must preserve diagnostic code: {summary}"
    );
    assert!(
        !summary.contains("Compiling crate_"),
        "summary must strip Compiling noise: {summary}"
    );
}

#[test]
fn test_ac1_inverse_preflight_stores_compact_summary_and_full_failure_digest() {
    let temp = TempDir::new("inverse_compact");
    let ws = temp.path();
    init_git_repo(ws);

    fs::create_dir_all(ws.join("src")).unwrap();
    fs::create_dir_all(ws.join("tests")).unwrap();

    let mut noise = String::new();
    for i in 0..199 {
        noise.push_str(&format!("Compiling dep_{i}\n"));
    }
    noise.push_str("error[E0308]: mismatched types in baseline check\n");
    let script_path = ws.join("fail_script.txt");
    fs::write(&script_path, &noise).unwrap();

    let toml_content = if cfg!(windows) {
        r#"
stack = "custom"

[[layers]]
name = "test"
command = ["cmd", "/C", "type fail_script.txt && exit /B 1"]
"#
    } else {
        r#"
stack = "custom"

[[layers]]
name = "test"
command = ["sh", "-c", "cat fail_script.txt >&2; exit 1"]
"#
    };
    fs::write(ws.join("gauntlet.toml"), toml_content).unwrap();
    fs::write(ws.join("src/lib.rs"), "pub fn v() -> i32 { 1 }\n").unwrap();
    git_commit_all(ws, "chore: baseline");

    fs::write(ws.join("src/lib.rs"), "pub fn v() -> i32 { 2 }\n").unwrap();
    fs::write(
        ws.join("tests/sample_test.rs"),
        "#[test]\nfn test_compact() { assert_eq!(2, 2); }\n",
    )
    .unwrap();

    let evidences = verify_inverse_test_failure(ws, &["test_compact".to_string()])
        .expect("inverse preflight should confirm failure");
    assert_eq!(evidences.len(), 1);
    let ev = &evidences[0];
    assert_eq!(ev.status, TestProvenanceStatus::InversePreflightVerified);
    assert!(
        !ev.failure_output.contains('\n'),
        "got: {}",
        ev.failure_output
    );
    assert!(
        !ev.failure_output.contains('\r'),
        "got: {}",
        ev.failure_output
    );
    assert!(
        ev.failure_output.chars().count() <= MAX_PROVENANCE_SUMMARY_CHARS,
        "summary too long: {}",
        ev.failure_output
    );
    let expected_digest = format!("{:x}", Sha256::digest(noise.trim().as_bytes()));
    assert_eq!(ev.failure_digest.len(), 64);
    assert_eq!(ev.failure_digest, expected_digest);
}

#[tokio::test]
async fn test_ac1_pipeline_and_checkpoint_scope_test_provenance_to_current_task() {
    let temp = TempDir::new("pipeline_scope");
    let ws = temp.path();
    init_git_repo(ws);

    fs::create_dir_all(ws.join("tasks")).unwrap();
    fs::create_dir_all(ws.join("tests")).unwrap();
    fs::write(ws.join("gauntlet.toml"), "stack = \"custom\"\n").unwrap();

    // Seed previous task 123 report with 80 historical entries including a 10 KB raw log
    let mut old_report = VerificationReport::new_local("123-previous-task");
    let mut old_prov = Vec::new();
    let big_log = format!(
        "Compiling old\nerror: big failure\n{}",
        "noisy line content\n".repeat(600)
    );
    assert!(big_log.len() > 10_000);
    for i in 0..80 {
        old_prov.push(TestProvenanceEvidence {
            test_identifier: format!("test_old_task_123_{i}"),
            failure_output: if i == 0 {
                big_log.clone()
            } else {
                "Verified in RED checkpoint commit 1234567".to_string()
            },
            failure_digest: format!("{:064x}", i + 1),
            verified_at: "2026-12-21T10:00:00Z".to_string(),
            status: TestProvenanceStatus::RedCheckpointVerified,
            task_id: None,
        });
    }
    // Also add an oversized InversePreflightVerified entry tagged for task 124
    let t124_big_log = format!(
        "Compiling t124\nerror[E0001]: baseline fail\n{}",
        "detail line\n".repeat(300)
    );
    old_prov.push(TestProvenanceEvidence {
        test_identifier: "test_current_task_inverse".to_string(),
        failure_output: t124_big_log,
        failure_digest: String::new(),
        verified_at: "2026-12-22T09:00:00Z".to_string(),
        status: TestProvenanceStatus::InversePreflightVerified,
        task_id: Some("124-current-task".to_string()),
    });
    old_report.test_provenance = Some(old_prov);
    save_verification_report(ws, &old_report).unwrap();

    // Active task 124 with a RED commit
    fs::write(
        ws.join("tasks/124-current-task.md"),
        r#"---
type: Task Package
title: "Task 124: Current"
description: "Scoped provenance test"
status: active
generated: { by: process:test, at: "2026-12-22T00:00:00Z" }
tags: [test]
scope: ["tests/**"]
test_refs: ["tests/current_test.rs"]
---
# Task 124: Current

**Status**: `ACTIVE`

## 🎯 Formål
Test
## 📋 Acceptance Criteria
- [x] AC1
## 🚫 Must NOT
- None
"#,
    )
    .unwrap();
    fs::write(
        ws.join("tests/current_test.rs"),
        "#[test]\nfn test_current_task_feature() { assert!(true); }\n",
    )
    .unwrap();
    git_commit_all(ws, "test(124): add failing test [RED]");

    let opts = GauntletOptions {
        task_id: Some("124-current-task".to_string()),
        save_evidence: true,
        layers: Some(vec![LayerDefinition::new(
            "check",
            vec![
                "git".to_string(),
                "rev-parse".to_string(),
                "HEAD".to_string(),
            ],
        )]),
        allow_incomplete: false,
    };
    let outcome = execute_gauntlet_pipeline(ws, &opts).await.unwrap();
    let prov = outcome
        .report
        .test_provenance
        .expect("task 124 provenance must be present");

    assert!(prov
        .iter()
        .any(|p| p.test_identifier == "test_current_task_feature"
            && p.status == TestProvenanceStatus::RedCheckpointVerified));
    assert!(
        prov.iter()
            .all(|p| !p.test_identifier.starts_with("test_old_task_123_")),
        "historical task 123 provenance must be excluded from task 124 report"
    );
    let inv = prov
        .iter()
        .find(|p| p.test_identifier == "test_current_task_inverse")
        .expect("task 124 inverse preflight entry must be preserved");
    assert!(!inv.failure_output.contains('\n'));
    assert!(inv.failure_output.chars().count() <= MAX_PROVENANCE_SUMMARY_CHARS);
    assert_eq!(inv.failure_digest.len(), 64);
}

#[test]
fn test_ac2_evidence_markdown_bounds_lineage_and_stays_under_150_lines_while_preserving_json_chain()
{
    let temp = TempDir::new("bounded_md");
    let ws = temp.path();

    let mut report = VerificationReport::new_local("124-bounded");
    report.task_contract.task_title = "Bounded Evidence Report".to_string();
    report.task_contract.acceptance_criteria = vec![
        "AC1".to_string(),
        "AC2".to_string(),
        "AC3".to_string(),
        "AC4".to_string(),
    ];
    for i in 0..6 {
        report.checks.push(CheckSummary {
            name: format!("layer-{i}"),
            status: CheckStatus::Passed,
            exit_code: 0,
            duration_seconds: 0.123,
            optional: false,
            passed: true,
            log_digest: format!("{:064x}", i),
        });
    }

    let mut trail = SessionLineageTrail::new();
    for i in 0..350 {
        trail.append(
            format!("sess-{i:03}"),
            "TDD Craftsman",
            "GREEN",
            format!("{i:040x}"),
            Some("2026-12-22T10:00:00Z".to_string()),
        );
    }
    let anchor_idx = 350 - MAX_MARKDOWN_LINEAGE_ENTRIES - 1;
    let anchor_prefix = trail.entries()[anchor_idx].digest[..16].to_string();
    report.lineage = Some(trail);

    let mut prov = Vec::new();
    for i in 0..60 {
        prov.push(TestProvenanceEvidence {
            test_identifier: format!("test_prov_{i:02}"),
            failure_output: "Verified in RED checkpoint commit abcdef1".to_string(),
            failure_digest: format!("{:064x}", i + 100),
            verified_at: "2026-12-22T10:00:00Z".to_string(),
            status: TestProvenanceStatus::RedCheckpointVerified,
            task_id: Some("124-bounded".to_string()),
        });
    }
    report.test_provenance = Some(prov);

    save_verification_report(ws, &report).unwrap();
    let md = fs::read_to_string(ws.join("evidence.md")).unwrap();
    let line_count = md.lines().count();
    assert!(
        line_count < 150,
        "evidence.md must remain <150 lines, got {line_count}"
    );

    assert!(
        md.contains("`sess-349`"),
        "latest lineage entry must appear"
    );
    assert!(
        !md.contains("`sess-000`"),
        "oldest lineage entry must be omitted from markdown"
    );
    assert!(
        md.contains("350"),
        "markdown must mention total lineage entry count (350)"
    );
    assert!(
        md.contains(&anchor_prefix),
        "markdown must include preceding chain anchor digest prefix '{anchor_prefix}'"
    );

    assert!(
        md.contains("`test_prov_59`"),
        "latest provenance entry must appear"
    );
    assert!(
        !md.contains("`test_prov_00`"),
        "oldest provenance entry must be omitted when exceeding {MAX_MARKDOWN_PROVENANCE_ENTRIES}"
    );

    let reloaded = load_verification_report(ws).unwrap();
    let reloaded_trail = reloaded.lineage.expect("full lineage retained in JSON");
    assert_eq!(reloaded_trail.len(), 350);
    assert!(reloaded_trail.verify_integrity().is_ok());
}

#[test]
fn test_ac3_antigravity_pre_tool_use_fast_path_and_fail_closed_invariants() {
    let embedded: serde_json::Value =
        serde_json::from_str(get_embedded_hooks_manifest()).expect("valid embedded hooks.json");
    let generated = AntigravityAdapter::generate_hooks_json(None);

    for (label, doc) in [("embedded", &embedded), ("generated", &generated)] {
        let entry = &doc["xgauntlet"]["PreToolUse"][0];
        assert_eq!(entry["matcher"], "*", "{label} must remain fail-closed");
        let timeout = entry["hooks"][0]["timeout"]
            .as_u64()
            .expect("timeout must be integer seconds");
        assert_eq!(timeout, 10, "{label} timeout must be 10 seconds");
        assert!(timeout <= 30, "{label} timeout must be <= 30 seconds");
    }

    let make_payload = |name: &str, args: serde_json::Value| {
        serde_json::json!({
            "hookEventName": "PreToolUse",
            "toolCall": { "name": name, "args": args }
        })
    };

    for tool in [
        "update_focus",
        "update_steps",
        "ask_question",
        "enter_plan_mode",
        "exit_plan_mode",
        "list_plugin_accounts",
        "search_marketplace",
        "search_web",
    ] {
        let p = make_payload(tool, serde_json::json!({}));
        assert!(
            AntigravityAdapter::is_fast_path_ui_control_tool(&p),
            "{tool} must use fast-path"
        );
    }

    for action in ["list", "status", "kill", "STATUS"] {
        let p = make_payload("manage_task", serde_json::json!({ "Action": action }));
        assert!(
            AntigravityAdapter::is_fast_path_ui_control_tool(&p),
            "manage_task({action}) must use fast-path"
        );
    }

    for (tool, args) in [
        (
            "run_command",
            serde_json::json!({ "CommandLine": "rm -rf /" }),
        ),
        ("write_file", serde_json::json!({ "Path": "src/main.rs" })),
        ("edit_file", serde_json::json!({ "Path": "src/main.rs" })),
        ("write_to_file", serde_json::json!({ "TargetFile": "a.rs" })),
        ("read_file", serde_json::json!({ "Path": "/etc/passwd" })),
        (
            "view_file",
            serde_json::json!({ "AbsolutePath": "/etc/passwd" }),
        ),
        ("manage_task", serde_json::json!({ "Action": "send_input" })),
        ("manage_task", serde_json::json!({})),
        ("invoke_subagent", serde_json::json!({ "TypeName": "self" })),
        ("swarm", serde_json::json!({ "action": "add" })),
        ("unknown_mutating_tool", serde_json::json!({})),
    ] {
        let p = make_payload(tool, args);
        assert!(
            !AntigravityAdapter::is_fast_path_ui_control_tool(&p),
            "{tool} must NOT bypass policy via fast-path"
        );
    }

    let adapter = AntigravityAdapter::new();
    let missing_ws = Path::new("/nonexistent/xgauntlet/path");

    // Fast-path allows UI/control tools with zero workspace/WASM dependency
    let ui_payload = make_payload("update_focus", serde_json::json!({ "focus": "working" }));
    let (code, out) = adapter.handle_hook(missing_ws, &ui_payload.to_string());
    assert_eq!(code, 0, "fast-path handle_hook must allow: {out}");
    let out_json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(out_json["decision"], "allow");
    assert!(adapter.evaluate_invocation(missing_ws, &ui_payload).allowed);

    // Mutating, send_input, traversal read_file, and unknown tools remain denied (fail-closed)
    for denied in [
        make_payload("write_file", serde_json::json!({ "Path": "src/lib.rs" })),
        make_payload(
            "run_command",
            serde_json::json!({ "CommandLine": "rm -rf /" }),
        ),
        make_payload("manage_task", serde_json::json!({ "Action": "send_input" })),
        make_payload(
            "read_file",
            serde_json::json!({ "Path": "../../etc/passwd" }),
        ),
        make_payload("unknown_tool", serde_json::json!({})),
    ] {
        let (d_code, d_out) = adapter.handle_hook(missing_ws, &denied.to_string());
        assert_ne!(
            d_code, 0,
            "expected fail-closed deny for {denied}, got: {d_out}"
        );
        assert!(!adapter.evaluate_invocation(missing_ws, &denied).allowed);
    }
}
