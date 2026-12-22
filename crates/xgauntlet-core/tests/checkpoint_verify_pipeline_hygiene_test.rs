//! Acceptance tests for Task 123:
//! Atomic Checkpoint Scope Check & Verify Pipeline Hygiene (AC1–AC4).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xgauntlet_core::features::checkpoint::reuse::can_reuse_verified_report;
use xgauntlet_core::features::checkpoint::{
    run_checkpoint, CheckpointError, CheckpointOptions, CheckpointPhase,
};
use xgauntlet_core::features::evidence::{
    compute_workspace_manifest, verify_workspace_state_match, VerificationVerdict,
};
use xgauntlet_core::features::gauntlet::{execute_gauntlet_pipeline, GauntletOptions};

static COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempWorkspace {
    root: PathBuf,
}

impl TempWorkspace {
    fn new(label: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "xgauntlet_t123_{label}_{}_{seq}_{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self { root: dir }
    }

    fn path(&self) -> &Path {
        &self.root
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn init_git_repo(ws: &Path) {
    assert!(Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(ws)
        .status()
        .unwrap()
        .success());
    Command::new("git")
        .args(["config", "user.name", "Tester"])
        .current_dir(ws)
        .status()
        .unwrap();
    Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(ws)
        .status()
        .unwrap();
}

fn git_commit_all(ws: &Path, msg: &str) {
    assert!(Command::new("git")
        .args(["add", "-A"])
        .current_dir(ws)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["commit", "-m", msg])
        .current_dir(ws)
        .status()
        .unwrap()
        .success());
}

fn git_staged_files(ws: &Path) -> Vec<String> {
    let out = Command::new("git")
        .args(["diff", "--cached", "--name-only"])
        .current_dir(ws)
        .output()
        .expect("git diff --cached");
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn git_status_non_empty(ws: &Path) -> bool {
    let out = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(ws)
        .output()
        .expect("git status --porcelain");
    assert!(out.status.success());
    !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

fn write_glossary(ws: &Path) {
    fs::write(
        ws.join("CONTEXT.md"),
        "**Task**:\nAn executable unit of work.\n_Avoid_: Ticket.\n",
    )
    .unwrap();
}

#[tokio::test]
async fn test_ac1_checkpoint_scope_violation_leaves_git_index_untouched() {
    let ws = TempWorkspace::new("ac1_index_clean");
    init_git_repo(ws.path());
    write_glossary(ws.path());

    fs::create_dir_all(ws.path().join("tasks")).unwrap();
    fs::write(
        ws.path().join("tasks/001-demo.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Demo\"\ndescription: \"AC1\"\nstatus: active\nintent: enhancement\nscope:\n  - \"crates/allowed/**\"\ntest_refs:\n  - \"tests/**\"\n---\n\n# Task 001: Demo\n\n**Status**: `ACTIVE`\n\n## 🎯 Formål\nTest AC1.\n\n## Acceptance Criteria\n- [x] Done\n\n## Must NOT\n- Dirty index.\n",
    )
    .unwrap();
    fs::write(
        ws.path().join("gauntlet.toml"),
        "stack = \"rust\"\n[[layers]]\nname = \"unit\"\ncommand = [\"true\"]\noptional = false\n",
    )
    .unwrap();
    fs::create_dir_all(ws.path().join("crates/allowed")).unwrap();
    fs::write(ws.path().join("crates/allowed/ok.rs"), "// baseline\n").unwrap();
    git_commit_all(ws.path(), "chore(001): baseline");

    // Case A: Empty index; in-scope edit + untracked nested out-of-scope file
    fs::write(ws.path().join("crates/allowed/ok.rs"), "// modified\n").unwrap();
    fs::create_dir_all(ws.path().join("crates/forbidden")).unwrap();
    fs::write(ws.path().join("crates/forbidden/secret.txt"), "secret\n").unwrap();

    let opts = CheckpointOptions::new(CheckpointPhase::Spec, ws.path()).with_task_id("001-demo");
    let err = run_checkpoint(&opts)
        .await
        .expect_err("checkpoint must fail on out-of-scope file");
    match err {
        CheckpointError::ScopeViolation { violations, .. } => {
            assert!(
                violations
                    .iter()
                    .any(|v| v == "crates/forbidden/secret.txt"),
                "expected exact nested out-of-scope file in violations, got: {violations:?}"
            );
        }
        other => panic!("expected ScopeViolation, got: {other:?}"),
    }
    assert!(
        git_staged_files(ws.path()).is_empty(),
        "Case A: .git/index must remain empty after ScopeViolation, got: {:?}",
        git_staged_files(ws.path())
    );

    // Case B: Pre-staged in-scope file; second in-scope edit + untracked out-of-scope file
    assert!(Command::new("git")
        .args(["add", "crates/allowed/ok.rs"])
        .current_dir(ws.path())
        .status()
        .unwrap()
        .success());
    fs::write(ws.path().join("crates/allowed/second.rs"), "// second\n").unwrap();

    let err_b = run_checkpoint(&opts)
        .await
        .expect_err("checkpoint must still fail on out-of-scope file");
    assert!(
        matches!(err_b, CheckpointError::ScopeViolation { .. }),
        "expected ScopeViolation in Case B, got: {err_b:?}"
    );
    assert_eq!(
        git_staged_files(ws.path()),
        vec!["crates/allowed/ok.rs".to_string()],
        "Case B: pre-existing .git/index entries must remain completely unchanged after ScopeViolation"
    );
}

#[tokio::test]
async fn test_ac2_verify_syncs_diagrams_before_manifest_pre_without_stale_evidence() {
    let ws = TempWorkspace::new("ac2_diagram_pre_sync");
    init_git_repo(ws.path());
    write_glossary(ws.path());

    fs::create_dir_all(ws.path().join("tasks")).unwrap();
    fs::write(
        ws.path().join("tasks/001-demo.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Demo\"\ndescription: \"AC2\"\nstatus: active\nintent: enhancement\nscope:\n  - \"src/**\"\n---\n\n# Task 001: Demo\n\n**Status**: `ACTIVE`\n\n## Acceptance Criteria\n- [x] Done\n\n## Must NOT\n- Stale evidence.\n",
    )
    .unwrap();
    fs::create_dir_all(ws.path().join("src/features/billing")).unwrap();
    fs::write(
        ws.path().join("src/features/billing/models.rs"),
        "/// @domain\npub struct CustomerInvoice {\n    pub id: String,\n}\n",
    )
    .unwrap();
    fs::write(ws.path().join("architecture.mermaid"), "// stale\n").unwrap();

    let check_cmd = if cfg!(windows) {
        "[\"cmd\", \"/C\", \"findstr /C:CustomerInvoice architecture.mermaid >NUL && if exist architecture.md (exit /b 0) else (exit /b 1)\"]"
    } else {
        "[\"sh\", \"-c\", \"grep -q CustomerInvoice architecture.mermaid && test -f architecture.md\"]"
    };
    fs::write(
        ws.path().join("gauntlet.toml"),
        format!(
            "stack = \"rust\"\nsave_evidence = true\n\n[paths]\ndiagram_file = \"architecture.mermaid\"\n\n[[layers]]\nname = \"diagram-ready\"\ncommand = {check_cmd}\noptional = false\ntimeout_seconds = 10.0\n"
        ),
    )
    .unwrap();

    git_commit_all(ws.path(), "test(001): add failing test [RED]");

    let opts = GauntletOptions {
        task_id: Some("001".to_string()),
        save_evidence: true,
        layers: None,
        ..Default::default()
    };

    let outcome = execute_gauntlet_pipeline(ws.path(), &opts)
        .await
        .expect("pipeline should succeed");

    assert!(
        outcome.success,
        "verify must sync diagrams before running layers; diagnostics={:?}",
        outcome.report.diagnostics
    );
    assert!(!outcome.is_self_mutated, "must not trigger self-mutation");
    assert_eq!(outcome.report.verdict, VerificationVerdict::Passed);

    let post_manifest = compute_workspace_manifest(ws.path(), None).unwrap();
    verify_workspace_state_match(&outcome.report, &post_manifest)
        .expect("evidence must match post-verify workspace manifest");
    assert!(
        can_reuse_verified_report(ws.path(), "001"),
        "saved verification report must be immediately reusable"
    );

    let recorded_dirty = outcome
        .report
        .workspace_state
        .vcs
        .as_ref()
        .expect("vcs metadata present")
        .is_dirty;
    assert_eq!(
        recorded_dirty,
        git_status_non_empty(ws.path()),
        "vcs.is_dirty recorded in manifest_post must match actual git status after verify"
    );
}

#[tokio::test]
async fn test_ac3_verify_fail_fast_on_unresolved_criteria_and_sets_verify_active_env() {
    // Subcase A: fail-fast on unchecked criteria without executing layers
    let ws_a = TempWorkspace::new("ac3_fail_fast");
    let sidecar = TempWorkspace::new("ac3_marker");
    let marker = sidecar.path().join("ran.txt");
    write_glossary(ws_a.path());
    fs::create_dir_all(ws_a.path().join("tasks")).unwrap();
    fs::write(
        ws_a.path().join("tasks/001-open.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Open\"\ndescription: \"AC3\"\nstatus: active\nintent: enhancement\n---\n\n# Task 001: Open\n\n## Acceptance Criteria\n- [ ] Still unfinished\n",
    )
    .unwrap();
    let touch_cmd = if cfg!(windows) {
        let script = sidecar.path().join("touch.cmd");
        fs::write(&script, "@echo off\r\n>\"%~dp0ran.txt\" echo ran\r\n").unwrap();
        let script_str = script.to_string_lossy();
        format!("['cmd', '/C', 'call', '{script_str}']")
    } else {
        let p = marker.to_string_lossy().replace('\\', "/");
        format!("[\"sh\", \"-c\", \"printf ran > '{p}'\"]")
    };
    fs::write(
        ws_a.path().join("gauntlet.toml"),
        format!(
            "stack = \"rust\"\nsave_evidence = false\n\n[[layers]]\nname = \"expensive\"\ncommand = {touch_cmd}\noptional = false\n"
        ),
    )
    .unwrap();

    let opts_a = GauntletOptions {
        task_id: Some("001".to_string()),
        save_evidence: false,
        layers: None,
        ..Default::default()
    };

    let outcome_a = execute_gauntlet_pipeline(ws_a.path(), &opts_a)
        .await
        .expect("fail-fast should return outcome");
    assert_eq!(outcome_a.report.verdict, VerificationVerdict::Incomplete);
    assert!(
        outcome_a.report.checks.is_empty(),
        "fail-fast must skip executing verification layers, got: {:?}",
        outcome_a.report.checks
    );
    assert!(!outcome_a.success);
    assert!(
        !marker.exists(),
        "marker file must not exist when verify fails fast on unresolved criteria"
    );

    // Subcase B: XGAUNTLET_VERIFY_ACTIVE=1 injected into layer environment
    let ws_b = TempWorkspace::new("ac3_verify_active");
    write_glossary(ws_b.path());
    fs::create_dir_all(ws_b.path().join("tasks")).unwrap();
    fs::write(
        ws_b.path().join("tasks/001-done.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Done\"\ndescription: \"AC3 env\"\nstatus: active\nintent: enhancement\n---\n\n# Task 001: Done\n\n## Acceptance Criteria\n- [x] Done\n",
    )
    .unwrap();
    let echo_env_cmd = if cfg!(windows) {
        "[\"cmd\", \"/C\", \"echo VERIFY_ACTIVE=%XGAUNTLET_VERIFY_ACTIVE%\"]"
    } else {
        "[\"sh\", \"-c\", \"printf VERIFY_ACTIVE=%s \\\"$XGAUNTLET_VERIFY_ACTIVE\\\"\"]"
    };
    fs::write(
        ws_b.path().join("gauntlet.toml"),
        format!(
            "stack = \"rust\"\nsave_evidence = false\n\n[[layers]]\nname = \"env-check\"\ncommand = {echo_env_cmd}\noptional = false\n"
        ),
    )
    .unwrap();

    let opts_b = GauntletOptions {
        task_id: Some("001".to_string()),
        save_evidence: false,
        layers: None,
        ..Default::default()
    };

    let outcome_b = execute_gauntlet_pipeline(ws_b.path(), &opts_b)
        .await
        .expect("pipeline should succeed");
    assert!(outcome_b.success);
    assert!(
        outcome_b.gauntlet_report.layers[0]
            .output
            .contains("VERIFY_ACTIVE=1"),
        "expected XGAUNTLET_VERIFY_ACTIVE=1 in layer env, got: {:?}",
        outcome_b.gauntlet_report.layers[0].output
    );
}

#[tokio::test]
async fn test_ac4_green_checkpoint_surfaces_structural_god_file_warning() {
    // 1. Repo with structural god-file -> GREEN succeeds with warning in details
    let ws = TempWorkspace::new("ac4_god_file");
    init_git_repo(ws.path());
    write_glossary(ws.path());

    fs::create_dir_all(ws.path().join("tasks")).unwrap();
    fs::write(
        ws.path().join("tasks/001-demo.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Demo\"\ndescription: \"AC4\"\nstatus: active\nintent: enhancement\nscope:\n  - \"src/**\"\n---\n\n# Task 001: Demo\n\n**Status**: `ACTIVE`\n\n## Acceptance Criteria\n- [x] Done\n\n## Must NOT\n- None.\n",
    )
    .unwrap();
    fs::write(
        ws.path().join("gauntlet.toml"),
        "stack = \"rust\"\n\n[architecture]\nmax_production_sloc = 400\nmax_internal_imports = 10\nmax_cohesion_clusters = 3\n\n[[layers]]\nname = \"unit\"\ncommand = [\"true\"]\noptional = false\n",
    )
    .unwrap();
    fs::create_dir_all(ws.path().join("src")).unwrap();
    fs::write(ws.path().join("src/lib.rs"), "// seed\n").unwrap();
    git_commit_all(ws.path(), "test(001): baseline [RED]");

    let mut god_src = String::new();
    for i in 1..=11 {
        god_src.push_str(&format!("use crate::m{i:02}::A{i:02};\n"));
    }
    for i in 1..=410 {
        god_src.push_str(&format!("pub fn f_{i:03}() -> usize {{ {i} }}\n"));
    }
    fs::write(ws.path().join("src/god_module.rs"), god_src).unwrap();

    let res = run_checkpoint(
        &CheckpointOptions::new(CheckpointPhase::Green, ws.path()).with_task_id("001-demo"),
    )
    .await
    .expect("GREEN checkpoint should warn rather than fail hard on structural god-file");
    let details = res
        .details
        .expect("GREEN checkpoint must surface shift-left architecture warning in details");
    assert!(
        details.contains("StructuralGodFileDetected") && details.contains("src/god_module.rs"),
        "expected StructuralGodFileDetected warning for src/god_module.rs, got: {details}"
    );

    // 2. Clean repo -> details must be None
    let ws_clean = TempWorkspace::new("ac4_clean");
    init_git_repo(ws_clean.path());
    write_glossary(ws_clean.path());
    fs::create_dir_all(ws_clean.path().join("tasks")).unwrap();
    fs::write(
        ws_clean.path().join("tasks/001-demo.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Demo\"\ndescription: \"AC4 clean\"\nstatus: active\nintent: enhancement\nscope:\n  - \"src/**\"\n---\n\n# Task 001: Demo\n\n**Status**: `ACTIVE`\n\n## Acceptance Criteria\n- [x] Done\n\n## Must NOT\n- None.\n",
    )
    .unwrap();
    fs::write(
        ws_clean.path().join("gauntlet.toml"),
        "stack = \"rust\"\n\n[architecture]\nmax_production_sloc = 400\nmax_internal_imports = 10\nmax_cohesion_clusters = 3\n\n[[layers]]\nname = \"unit\"\ncommand = [\"true\"]\noptional = false\n",
    )
    .unwrap();
    fs::create_dir_all(ws_clean.path().join("src")).unwrap();
    fs::write(
        ws_clean.path().join("src/clean.rs"),
        "pub fn ok() -> bool { true }\n",
    )
    .unwrap();
    git_commit_all(ws_clean.path(), "test(001): baseline [RED]");
    fs::write(
        ws_clean.path().join("src/clean.rs"),
        "pub fn ok() -> bool { !false }\n",
    )
    .unwrap();

    let clean_res = run_checkpoint(
        &CheckpointOptions::new(CheckpointPhase::Green, ws_clean.path()).with_task_id("001-demo"),
    )
    .await
    .expect("clean GREEN checkpoint should succeed");
    assert!(
        clean_res.details.is_none(),
        "clean repo must produce no shift-left architecture warning, got: {:?}",
        clean_res.details
    );
}
