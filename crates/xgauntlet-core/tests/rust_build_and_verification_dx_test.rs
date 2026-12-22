use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xgauntlet_core::features::architecture::{run_architecture_check, ArchitectureConfig};
use xgauntlet_core::features::checkpoint::preflight::{
    resolve_scoped_test_command, RustTestTarget,
};
use xgauntlet_core::features::checkpoint::{run_checkpoint, CheckpointOptions, CheckpointPhase};
use xgauntlet_core::features::diagnostics::DiagnosticParser;
use xgauntlet_core::features::evidence::{
    compute_workspace_manifest, load_verification_report, save_verification_report,
    verify_workspace_state_match, VerificationVerdict,
};
use xgauntlet_core::features::gauntlet::{
    execute_gauntlet_pipeline, GauntletOptions, LayerDefinition,
};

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
            "xgauntlet_t118_{label}_{}_{seq}_{nanos}",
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

fn counter_layer_toml(counter_file: &Path, include_optional_failing: bool) -> String {
    let cmd_toml = if cfg!(windows) {
        let script = counter_file.with_file_name("bump.cmd");
        fs::write(&script, "@echo x>>\"%~dp0runs.txt\"\r\n").unwrap();
        let script_str = script.to_string_lossy();
        format!("['cmd', '/C', 'call', '{script_str}']")
    } else {
        let p = counter_file.to_string_lossy().replace('\\', "/");
        format!("[\"sh\", \"-c\", \"printf x >> '{p}'\"]")
    };
    let mut toml = format!(
        "stack = \"rust\"\nsave_evidence = true\n\n[[layers]]\nname = \"unit\"\ncommand = {cmd_toml}\noptional = false\n"
    );
    if include_optional_failing {
        let fail_cmd = if cfg!(windows) {
            "[\"cmd\", \"/C\", \"exit /b 1\"]"
        } else {
            "[\"false\"]"
        };
        toml.push_str(&format!(
            "\n[[layers]]\nname = \"mutation-testing-gauntlet\"\ncommand = {fail_cmd}\noptional = true\n"
        ));
    }
    toml
}

fn read_counter(counter_file: &Path) -> usize {
    fs::read_to_string(counter_file)
        .map(|s| s.matches('x').count())
        .unwrap_or(0)
}

fn setup_ac1_repo(
    label: &str,
    include_optional_failing: bool,
    with_red_commit: bool,
) -> (TempWorkspace, TempWorkspace, PathBuf) {
    let ws = TempWorkspace::new(label);
    let sidecar = TempWorkspace::new(&format!("{label}_counter"));
    let counter_file = sidecar.path().join("runs.txt");
    init_git_repo(ws.path());

    fs::write(
        ws.path().join("CONTEXT.md"),
        "**Task**:\nAn executable unit of work.\n_Avoid_: Ticket.\n",
    )
    .unwrap();
    fs::write(
        ws.path().join("gauntlet.toml"),
        counter_layer_toml(&counter_file, include_optional_failing),
    )
    .unwrap();
    fs::create_dir_all(ws.path().join("tasks")).unwrap();
    fs::write(
        ws.path().join("tasks/001-demo.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Demo\"\ndescription: \"AC1 reuse test\"\nstatus: active\nintent: enhancement\nscope:\n  - \"crates/**\"\ntest_refs:\n  - \"tests/**\"\n---\n\n# Task 001: Demo\n\n**Status**: `ACTIVE`\n\n## 🎯 Formål\nTest reuse.\n\n## 📋 Acceptance Criteria\n- [x] Criterion satisfied\n\n## 🚫 Must NOT\n- Never reuse stale evidence.\n",
    )
    .unwrap();
    fs::create_dir_all(ws.path().join("crates")).unwrap();
    fs::write(
        ws.path().join("crates/lib.rs"),
        "pub fn val() -> i32 { 1 }\n",
    )
    .unwrap();
    fs::create_dir_all(ws.path().join("tests")).unwrap();
    fs::write(ws.path().join("tests/demo_test.rs"), "// red\n").unwrap();

    let commit_msg = if with_red_commit {
        "test(001): add failing test [RED]"
    } else {
        "chore(001): initial setup"
    };
    git_commit_all(ws.path(), commit_msg);
    fs::write(
        ws.path().join("crates/lib.rs"),
        "pub fn val() -> i32 { 2 }\n",
    )
    .unwrap();

    (ws, sidecar, counter_file)
}

#[tokio::test]
async fn test_ac1_done_reuses_passed_and_partial_without_reexecuting_pipeline() {
    // Case 1: PASSED report matches working tree -> DONE reuses without re-running pipeline
    let (ws, _sidecar, counter) = setup_ac1_repo("ac1_passed", false, true);
    let outcome = execute_gauntlet_pipeline(
        ws.path(),
        &GauntletOptions {
            task_id: Some("001".to_string()),
            save_evidence: true,
            layers: None,
            allow_incomplete: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(outcome.report.verdict, VerificationVerdict::Passed);
    assert_eq!(read_counter(&counter), 1);

    let cp_res = run_checkpoint(&CheckpointOptions::new(CheckpointPhase::Done, ws.path()))
        .await
        .expect("DONE checkpoint should succeed by reusing PASSED report");
    assert!(cp_res.commit_oid.is_some());
    assert_eq!(
        read_counter(&counter),
        1,
        "checkpoint --phase done must reuse matching PASSED verification-report.json instead of re-running verify"
    );

    let final_report = load_verification_report(ws.path()).unwrap();
    let final_manifest = compute_workspace_manifest(ws.path(), None).unwrap();
    verify_workspace_state_match(&final_report, &final_manifest)
        .expect("post-DONE report must stay zero-drift");

    // Case 2: PARTIAL report (all required layers passed, optional failed) -> DONE reuses too (Decision 3A)
    let (ws_p, _sidecar_p, counter_p) = setup_ac1_repo("ac1_partial", true, true);
    let outcome_p = execute_gauntlet_pipeline(
        ws_p.path(),
        &GauntletOptions {
            task_id: Some("001".to_string()),
            save_evidence: true,
            layers: None,
            allow_incomplete: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(outcome_p.report.verdict, VerificationVerdict::Partial);
    assert_eq!(read_counter(&counter_p), 1);

    run_checkpoint(&CheckpointOptions::new(CheckpointPhase::Done, ws_p.path()))
        .await
        .expect(
            "DONE checkpoint must reuse matching PARTIAL report when all required layers passed",
        );
    assert_eq!(
        read_counter(&counter_p),
        1,
        "checkpoint --phase done must reuse matching PARTIAL verification-report.json"
    );
}

#[tokio::test]
async fn test_ac1_done_rejects_reuse_on_source_task_config_partial_layer_or_invalid_report() {
    // Case 3: Source drift forces full pipeline re-run
    let (ws_src, _sc1, ctr_src) = setup_ac1_repo("ac1_src_drift", false, true);
    execute_gauntlet_pipeline(
        ws_src.path(),
        &GauntletOptions {
            task_id: Some("001".to_string()),
            save_evidence: true,
            layers: None,
            allow_incomplete: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(read_counter(&ctr_src), 1);
    fs::write(
        ws_src.path().join("crates/lib.rs"),
        "pub fn val() -> i32 { 3 }\n",
    )
    .unwrap();
    run_checkpoint(&CheckpointOptions::new(
        CheckpointPhase::Done,
        ws_src.path(),
    ))
    .await
    .unwrap();
    assert_eq!(
        read_counter(&ctr_src),
        2,
        "Source change after verify must invalidate reuse and re-run pipeline"
    );

    // Case 4: Strict task_digest drift forces re-run (Decision 2A: zero task-file exceptions)
    let (ws_task, _sc2, ctr_task) = setup_ac1_repo("ac1_task_drift", false, true);
    execute_gauntlet_pipeline(
        ws_task.path(),
        &GauntletOptions {
            task_id: Some("001".to_string()),
            save_evidence: true,
            layers: None,
            allow_incomplete: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(read_counter(&ctr_task), 1);
    let existing_task = fs::read_to_string(ws_task.path().join("tasks/001-demo.md")).unwrap();
    fs::write(
        ws_task.path().join("tasks/001-demo.md"),
        format!("{existing_task}\n- Edited after verify\n"),
    )
    .unwrap();
    run_checkpoint(&CheckpointOptions::new(
        CheckpointPhase::Done,
        ws_task.path(),
    ))
    .await
    .unwrap();
    assert_eq!(
        read_counter(&ctr_task),
        2,
        "Task file change after verify must invalidate reuse under strict task_digest match"
    );

    // Case 5: Partial --layer run must NOT be reused by checkpoint --phase done
    let (ws_layer, _sc3, ctr_layer) = setup_ac1_repo("ac1_layer_partial", true, true);
    let only_first = LayerDefinition::new(
        "unit",
        if cfg!(windows) {
            let script = ctr_layer.with_file_name("bump.cmd");
            fs::write(&script, "@echo x>>\"%~dp0runs.txt\"\r\n").unwrap();
            vec![
                "cmd".to_string(),
                "/C".to_string(),
                "call".to_string(),
                script.to_string_lossy().into_owned(),
            ]
        } else {
            vec![
                "sh".to_string(),
                "-c".to_string(),
                format!(
                    "printf x >> '{}'",
                    ctr_layer.to_string_lossy().replace('\\', "/")
                ),
            ]
        },
    );
    execute_gauntlet_pipeline(
        ws_layer.path(),
        &GauntletOptions {
            task_id: Some("001".to_string()),
            save_evidence: true,
            layers: Some(vec![only_first]),
            allow_incomplete: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(read_counter(&ctr_layer), 1);
    run_checkpoint(&CheckpointOptions::new(
        CheckpointPhase::Done,
        ws_layer.path(),
    ))
    .await
    .unwrap();
    assert_eq!(
        read_counter(&ctr_layer),
        2,
        "Partial --layer verification report must not be reused as full gauntlet evidence"
    );

    // Case 6: Self-mutated saved report must be rejected and trigger re-run
    let (ws_mut, _sc4, ctr_mut) = setup_ac1_repo("ac1_self_mut", false, true);
    let mut rep = execute_gauntlet_pipeline(
        ws_mut.path(),
        &GauntletOptions {
            task_id: Some("001".to_string()),
            save_evidence: true,
            layers: None,
            allow_incomplete: false,
        },
    )
    .await
    .unwrap()
    .report;
    rep.workspace_state.source_manifest_digest_pre = "tampered_pre_digest".to_string();
    save_verification_report(ws_mut.path(), &rep).unwrap();
    run_checkpoint(&CheckpointOptions::new(
        CheckpointPhase::Done,
        ws_mut.path(),
    ))
    .await
    .unwrap();
    assert_eq!(
        read_counter(&ctr_mut),
        2,
        "Self-mutated report (pre != post) must never be reused"
    );

    // Case 7: Missing RED commit must still fail closed even when verification-report.json is PASSED
    let (ws_nored, _sc5, _ctr_nored) = setup_ac1_repo("ac1_no_red", false, false);
    let mut rep_nored = execute_gauntlet_pipeline(
        ws_nored.path(),
        &GauntletOptions {
            task_id: Some("001".to_string()),
            save_evidence: true,
            layers: None,
            allow_incomplete: false,
        },
    )
    .await
    .unwrap()
    .report;
    rep_nored.verdict = VerificationVerdict::Passed;
    rep_nored.diagnostics.clear();
    save_verification_report(ws_nored.path(), &rep_nored).unwrap();
    let err = run_checkpoint(&CheckpointOptions::new(
        CheckpointPhase::Done,
        ws_nored.path(),
    ))
    .await
    .unwrap_err();
    assert!(
        err.to_string().contains("RED"),
        "DONE without preceding RED commit must still fail closed, got: {err}"
    );
}

#[test]
fn test_ac2_single_binary_harness_scoped_test_discovery_and_explicit_test_priority() {
    // 1. tests/features.rs + tests/features/billing.rs -> ["cargo", "test", "--test", "features", "billing::"]
    let ws1 = TempWorkspace::new("ac2_features_rs");
    fs::create_dir_all(ws1.path().join("tests/features")).unwrap();
    fs::write(ws1.path().join("tests/features.rs"), "mod billing;").unwrap();
    fs::write(ws1.path().join("tests/features/billing.rs"), "// test").unwrap();
    assert_eq!(
        resolve_scoped_test_command(ws1.path(), "tests/features/billing.rs"),
        RustTestTarget::HarnessSubmodule {
            package: None,
            harness_name: "features".to_string(),
            submodule: "billing".to_string(),
            command: vec![
                "cargo".to_string(),
                "test".to_string(),
                "--test".to_string(),
                "features".to_string(),
                "billing::".to_string(),
            ],
        }
    );

    // 2. tests/features/main.rs + tests/features/billing.rs -> ["cargo", "test", "--test", "features", "billing::"]
    let ws2 = TempWorkspace::new("ac2_main_rs");
    fs::create_dir_all(ws2.path().join("tests/features/billing")).unwrap();
    fs::write(ws2.path().join("tests/features/main.rs"), "mod billing;").unwrap();
    fs::write(ws2.path().join("tests/features/billing.rs"), "// test").unwrap();
    fs::write(
        ws2.path().join("tests/features/billing/invoice.rs"),
        "// deep",
    )
    .unwrap();
    fs::write(
        ws2.path().join("tests/features/billing/mod.rs"),
        "pub mod invoice;",
    )
    .unwrap();

    assert_eq!(
        resolve_scoped_test_command(ws2.path(), "tests/features/billing.rs"),
        RustTestTarget::HarnessSubmodule {
            package: None,
            harness_name: "features".to_string(),
            submodule: "billing".to_string(),
            command: vec![
                "cargo".to_string(),
                "test".to_string(),
                "--test".to_string(),
                "features".to_string(),
                "billing::".to_string(),
            ],
        }
    );

    // 3. Deeper submodule tests/features/billing/invoice.rs -> billing::invoice::
    assert_eq!(
        resolve_scoped_test_command(ws2.path(), "tests/features/billing/invoice.rs"),
        RustTestTarget::HarnessSubmodule {
            package: None,
            harness_name: "features".to_string(),
            submodule: "billing::invoice".to_string(),
            command: vec![
                "cargo".to_string(),
                "test".to_string(),
                "--test".to_string(),
                "features".to_string(),
                "billing::invoice::".to_string(),
            ],
        }
    );

    // 4. tests/features/billing/mod.rs -> billing::
    assert_eq!(
        resolve_scoped_test_command(ws2.path(), "tests/features/billing/mod.rs"),
        RustTestTarget::HarnessSubmodule {
            package: None,
            harness_name: "features".to_string(),
            submodule: "billing".to_string(),
            command: vec![
                "cargo".to_string(),
                "test".to_string(),
                "--test".to_string(),
                "features".to_string(),
                "billing::".to_string(),
            ],
        }
    );

    // 5. tests/features/main.rs itself -> --test features (no main:: filter)
    assert_eq!(
        resolve_scoped_test_command(ws2.path(), "tests/features/main.rs"),
        RustTestTarget::IntegrationTest {
            package: None,
            target_name: "features".to_string(),
            filter: None,
            command: vec![
                "cargo".to_string(),
                "test".to_string(),
                "--test".to_string(),
                "features".to_string(),
            ],
        }
    );

    // 6. Workspace crate crates/my-app/tests/features/main.rs
    let ws3 = TempWorkspace::new("ac2_crate_main");
    let crate_dir = ws3.path().join("crates/my-app");
    fs::create_dir_all(crate_dir.join("tests/features")).unwrap();
    fs::write(
        crate_dir.join("Cargo.toml"),
        "[package]\nname = \"my-app\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(crate_dir.join("tests/features/main.rs"), "mod billing;").unwrap();
    fs::write(crate_dir.join("tests/features/billing.rs"), "// test").unwrap();
    assert_eq!(
        resolve_scoped_test_command(ws3.path(), "crates/my-app/tests/features/billing.rs"),
        RustTestTarget::HarnessSubmodule {
            package: Some("my-app".to_string()),
            harness_name: "features".to_string(),
            submodule: "billing".to_string(),
            command: vec![
                "cargo".to_string(),
                "test".to_string(),
                "-p".to_string(),
                "my-app".to_string(),
                "--test".to_string(),
                "features".to_string(),
                "billing::".to_string(),
            ],
        }
    );

    // 7. Hybrid layout: explicit [[test]] in Cargo.toml takes priority over harness discovery
    let ws4 = TempWorkspace::new("ac2_hybrid_explicit");
    fs::create_dir_all(ws4.path().join("tests/features")).unwrap();
    fs::write(
        ws4.path().join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[[test]]\nname = \"custom_billing\"\npath = \"tests/features/billing.rs\"\n",
    )
    .unwrap();
    fs::write(ws4.path().join("tests/features/main.rs"), "// harness").unwrap();
    fs::write(ws4.path().join("tests/features/billing.rs"), "// test").unwrap();
    assert_eq!(
        resolve_scoped_test_command(ws4.path(), "tests/features/billing.rs"),
        RustTestTarget::IntegrationTest {
            package: None,
            target_name: "custom_billing".to_string(),
            filter: None,
            command: vec![
                "cargo".to_string(),
                "test".to_string(),
                "--test".to_string(),
                "custom_billing".to_string(),
            ],
        }
    );
}

#[test]
fn test_ac3_build_rs_guard_detects_unguarded_and_ignores_guarded_scripts() {
    // 1. Root build.rs without rerun-if-changed -> non-blocking notice
    let ws1 = TempWorkspace::new("ac3_root_unguarded");
    fs::write(
        ws1.path().join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(ws1.path().join("build.rs"), "fn main() {}\n").unwrap();

    let rep1 = run_architecture_check(ws1.path(), &ArchitectureConfig::default()).unwrap();
    assert!(
        rep1.is_valid,
        "build.rs guard must remain a non-blocking notice"
    );
    assert!(
        rep1.notices.iter().any(|n| {
            n.contains("build.rs")
                && n.contains("rerun-if-changed")
                && n.contains("evidence.md")
                && n.contains("verification-report.json")
        }),
        "Expected actionable build.rs notice, got: {:?}",
        rep1.notices
    );

    // 2. Workspace crate with rerun-if-changed ONLY inside comments -> still flagged
    let ws2 = TempWorkspace::new("ac3_comment_only");
    fs::create_dir_all(ws2.path().join("crates/sub")).unwrap();
    fs::write(
        ws2.path().join("crates/sub/Cargo.toml"),
        "[package]\nname = \"sub\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        ws2.path().join("crates/sub/build.rs"),
        "// println!(\"cargo:rerun-if-changed=src/\");\nfn main() {}\n",
    )
    .unwrap();
    let rep2 = run_architecture_check(ws2.path(), &ArchitectureConfig::default()).unwrap();
    assert!(rep2.is_valid);
    assert!(
        rep2.notices
            .iter()
            .any(|n| n.contains("crates/sub/build.rs")),
        "Comment-only rerun-if-changed must still warn for crates/sub/build.rs: {:?}",
        rep2.notices
    );

    // 3. Guarded build.rs (both cargo: and cargo:: syntax) -> 0 notices
    let ws3 = TempWorkspace::new("ac3_guarded");
    fs::create_dir_all(ws3.path().join("crates/sub")).unwrap();
    fs::write(
        ws3.path().join("Cargo.toml"),
        "[package]\nname = \"root\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        ws3.path().join("build.rs"),
        "fn main() { println!(\"cargo:rerun-if-changed=build.rs\"); }\n",
    )
    .unwrap();
    fs::write(
        ws3.path().join("crates/sub/Cargo.toml"),
        "[package]\nname = \"sub\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        ws3.path().join("crates/sub/build.rs"),
        "fn main() { println!(\"cargo::rerun-if-changed=src/\"); }\n",
    )
    .unwrap();
    let rep3 = run_architecture_check(ws3.path(), &ArchitectureConfig::default()).unwrap();
    assert!(rep3.is_valid);
    assert!(
        !rep3.notices.iter().any(|n| n.contains("build.rs")),
        "Guarded build.rs scripts must produce zero build.rs notices, got: {:?}",
        rep3.notices
    );
}

#[test]
fn test_ac4_diagnostic_parser_distinguishes_compile_timeout_from_hanging_test_timeout() {
    let parser = DiagnosticParser::new();
    let cmd = vec![
        "cargo".to_string(),
        "test".to_string(),
        "--workspace".to_string(),
    ];

    // Case 1: Timed out during active compilation (even with prior compiler warnings!)
    let compile_out = "\
warning: unused variable: `x`\n\
  --> crates/core/src/lib.rs:4:9\n\
   Compiling big-crate v0.1.0\n\
   Checking other-crate v0.1.0\n\
   Linking tests/integration_test\n\
Layer 'unit' timed out after 120.00s";
    let compile_findings = parser.extract_findings("unit", &cmd, 124, compile_out);
    assert!(
        compile_findings.iter().any(|f| {
            let msg = f.message.to_ascii_lowercase();
            let hint = f.remediation_hint.to_ascii_lowercase();
            msg.contains("compil")
                && !msg.contains("hanging test")
                && hint.contains("timeout_seconds")
                && hint.contains("--no-run")
                && hint.contains("build.rs")
        }),
        "Expected compile-timeout finding with precompile/harness/build.rs hints, got: {compile_findings:#?}"
    );

    // Case 2: Timed out during Blocking waiting for file lock
    let lock_out = "\
    Blocking waiting for file lock on package cache\n\
Layer 'unit' timed out after 120.00s";
    let lock_findings = parser.extract_findings("unit", &cmd, 124, lock_out);
    assert!(
        lock_findings.iter().any(|f| {
            let msg = f.message.to_ascii_lowercase();
            msg.contains("compil") || msg.contains("file lock")
        }),
        "Expected file-lock/compile timeout finding, got: {lock_findings:#?}"
    );

    // Case 3: Timed out while running tests -> classified as test timeout, NOT compile timeout
    let test_out = "\
   Compiling app v0.1.0\n\
     Running unittests src/lib.rs\n\
running 12 tests\n\
test slow_hang ... has been running for over 60 seconds\n\
Layer 'unit' timed out after 120.00s";
    let test_findings = parser.extract_findings("unit", &cmd, 124, test_out);
    assert!(
        test_findings.iter().any(|f| {
            let msg = f.message.to_ascii_lowercase();
            msg.contains("test") && !msg.contains("compile timeout")
        }),
        "Expected test-execution timeout finding, got: {test_findings:#?}"
    );
}
