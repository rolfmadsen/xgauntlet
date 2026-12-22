use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

fn probe_cmd_toml(args: &[&str]) -> String {
    let probe = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/ directory")
        .join("xgauntlet-core/tests/fixtures/test_probe.mjs")
        .to_string_lossy()
        .replace('\\', "/");
    let mut cmd = Vec::with_capacity(args.len() + 2);
    cmd.push("node".to_string());
    cmd.push(probe);
    cmd.extend(args.iter().map(|s| (*s).to_string()));
    serde_json::to_string(&cmd).expect("valid JSON/TOML array")
}

#[test]
fn test_cli_task_id_alias_supported_on_verify() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let output = Command::new(bin)
        .args(["verify", "--help"])
        .output()
        .expect("failed to execute xgauntlet verify --help");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("--task-id") || stdout.contains("-t, --task"),
        "verify --help should recognize --task-id alias"
    );

    // Running with invalid task-id should not fail on unrecognized option
    let run_output = Command::new(bin)
        .args(["verify", "--task-id", "036", "--help"])
        .output()
        .expect("failed to run xgauntlet");
    assert!(run_output.status.success());
}

#[test]
fn test_cli_task_id_alias_supported_on_check_spec() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let run_output = Command::new(bin)
        .args(["check-spec", "--task-id", "036", "--help"])
        .output()
        .expect("failed to run xgauntlet");
    assert!(run_output.status.success());
}

#[test]
fn test_cli_task_id_alias_supported_on_handoff() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let run_output = Command::new(bin)
        .args(["handoff", "--task-id", "036", "--help"])
        .output()
        .expect("failed to run xgauntlet");
    assert!(run_output.status.success());
}

#[test]
fn test_cli_task_new_bugfix_one_liner_with_scope_and_test() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let ws = std::env::temp_dir().join(format!(
        "xgauntlet_cli_task_new_bug_{}_{count}_{nanos}",
        std::process::id(),
    ));
    std::fs::create_dir_all(ws.join("specs")).unwrap();
    std::fs::write(
        ws.join("CONTEXT.md"),
        "**Task**:\nAn executable unit of work.\n_Avoid_: Ticket.\n",
    )
    .unwrap();
    std::fs::write(
        ws.join("gauntlet.toml"),
        "stack = \"rust\"\n[architecture]\nfeature_root = \"src/features\"\nisolate_features = true\n",
    )
    .unwrap();

    // 1. Repeated --scope and --test flags
    let out1 = Command::new(bin)
        .args([
            "task",
            "new",
            "fix-parser-panic",
            "--intent",
            "bug",
            "--scope",
            "src/features/parser.rs",
            "--scope",
            "src/features/lexer.rs",
            "--test",
            "tests/parser_test.rs",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to execute xgauntlet task new");
    assert!(
        out1.status.success(),
        "task new with --scope/--test must succeed: stderr={}",
        String::from_utf8_lossy(&out1.stderr)
    );

    let task1_path = ws.join("tasks/001-fix-parser-panic.md");
    assert!(task1_path.is_file(), "Expected scaffolded task 001");
    let content1 = std::fs::read_to_string(&task1_path).unwrap();
    assert!(content1.contains("status: active"));
    assert!(content1.contains("**Status**: `ACTIVE`"));
    assert!(content1.contains("intent: bug"));
    assert!(content1.contains("\"src/features/parser.rs\""));
    assert!(content1.contains("\"src/features/lexer.rs\""));
    assert!(!content1.contains("\"src/**\""));
    assert!(content1.contains("\"tests/parser_test.rs\""));
    assert!(!content1.contains("\"tests/**\""));

    // Immediately passes check-spec
    let check1 = Command::new(bin)
        .args([
            "check-spec",
            "-t",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run check-spec");
    assert!(
        check1.status.success(),
        "One-liner bugfix task must immediately pass check-spec: stdout={} stderr={}",
        String::from_utf8_lossy(&check1.stdout),
        String::from_utf8_lossy(&check1.stderr)
    );

    // 2. Comma-separated --scope and --test flags
    let out2 = Command::new(bin)
        .args([
            "task",
            "new",
            "fix-comma-flags",
            "--intent",
            "bug",
            "--scope",
            "src/features/a.rs,src/features/b.rs",
            "--test",
            "tests/a_test.rs,tests/b_test.rs",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to execute xgauntlet task new with comma args");
    assert!(
        out2.status.success(),
        "task new with comma-separated --scope/--test must succeed: stderr={}",
        String::from_utf8_lossy(&out2.stderr)
    );
    let content2 = std::fs::read_to_string(ws.join("tasks/002-fix-comma-flags.md")).unwrap();
    assert!(content2.contains("\"src/features/a.rs\""));
    assert!(content2.contains("\"src/features/b.rs\""));
    assert!(content2.contains("\"tests/a_test.rs\""));
    assert!(content2.contains("\"tests/b_test.rs\""));

    let _ = std::fs::remove_dir_all(&ws);
}

fn create_verify_test_workspace(
    label: &str,
    gauntlet_toml: &str,
    criteria_lines: &str,
) -> std::path::PathBuf {
    let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let ws = std::env::temp_dir().join(format!(
        "xgauntlet_cli_{label}_{}_{count}_{nanos}",
        std::process::id(),
    ));
    std::fs::create_dir_all(ws.join("tasks")).unwrap();
    std::fs::write(
        ws.join("CONTEXT.md"),
        "**Task**:\nAn executable unit of work.\n_Avoid_: Ticket.\n",
    )
    .unwrap();
    std::fs::write(ws.join("gauntlet.toml"), gauntlet_toml).unwrap();
    std::fs::write(
        ws.join("tasks/001-demo.md"),
        format!(
            "---\n\
             type: Task Package\n\
             title: \"Task 001: Demo\"\n\
             description: \"CLI verify diagnostics test\"\n\
             status: active\n\
             intent: enhancement\n\
             generated: {{ by: process:test, at: \"2026-11-28T17:00:00Z\" }}\n\
             tags: [verify]\n\
             ---\n\n\
             # Task 001: Demo\n\n\
             **Status**: `ACTIVE`\n\n\
             ## 📋 Acceptance Criteria\n{criteria_lines}\n\
             ## 🚫 Must NOT\n- Never break stdout.\n"
        ),
    )
    .unwrap();
    ws
}

#[test]
fn test_verify_incomplete_prints_unresolved_criteria_and_early_warning() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let ok_cmd = probe_cmd_toml(&["ok"]);
    let toml = format!(
        "stack = \"rust\"\n[[layers]]\nname = \"ok\"\ncommand = {ok_cmd}\ntimeout_seconds = 10.0\n"
    );
    let ws = create_verify_test_workspace(
        "verify_incomplete",
        &toml,
        "- [ ] Must print exact unresolved reason\n- [x] Already done\n",
    );

    let out = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to execute xgauntlet verify");
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stdout.contains("[INCOMPLETE]") && stdout.contains("Must print exact unresolved reason"),
        "stdout must explain [INCOMPLETE] with unresolved_criteria, got:\n{stdout}"
    );
    assert!(
        stderr.contains("Must print exact unresolved reason"),
        "stderr must emit early warning for unresolved criteria, got:\n{stderr}"
    );

    let json_out = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("failed to execute xgauntlet verify --json");
    assert!(!json_out.status.success());
    let json_stdout = String::from_utf8_lossy(&json_out.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&json_stdout)
        .unwrap_or_else(|e| panic!("--json stdout must remain valid JSON ({e}):\n{json_stdout}"));
    assert_eq!(parsed["verdict"], "INCOMPLETE");

    let _ = std::fs::remove_dir_all(&ws);
}

#[test]
fn test_verify_failed_layer_prints_tail_lines_and_log_file_path() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let fail_cmd = probe_cmd_toml(&["lines", "40", "--prefix", "TAIL_LINE_", "--exit", "1"]);
    let toml = format!(
        "stack = \"rust\"\n[[layers]]\nname = \"noisy-fail\"\ncommand = {fail_cmd}\ntimeout_seconds = 10.0\n"
    );
    let ws = create_verify_test_workspace("verify_tail", &toml, "- [x] Done\n");

    let out = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to execute xgauntlet verify");
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("TAIL_LINE_40"),
        "stdout must include last lines of failed layer output, got:\n{stdout}"
    );
    assert!(
        !stdout.contains("TAIL_LINE_01\n") && !stdout.contains("TAIL_LINE_1\n"),
        "stdout must truncate earlier output to tail (~30 lines), got:\n{stdout}"
    );
    assert!(
        stdout.contains(".xgauntlet/logs/"),
        "stdout must print saved log file path, got:\n{stdout}"
    );

    let _ = std::fs::remove_dir_all(&ws);
}

#[test]
fn test_verify_timeout_margin_warning_at_85_percent() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let sleep_cmd = probe_cmd_toml(&["sleep", "2650"]);
    let toml = format!(
        "stack = \"rust\"\n[[layers]]\nname = \"near-timeout\"\ncommand = {sleep_cmd}\ntimeout_seconds = 3.00\n"
    );
    let ws = create_verify_test_workspace("verify_margin", &toml, "- [x] Done\n");

    let out = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to execute xgauntlet verify");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "near-timeout layer should pass; stdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("[PASSED]") && stdout.contains("\x1b[33m") && stdout.contains("timeout"),
        "passing layer at >=85% timeout must display yellow timeout margin warning, got:\n{stdout}"
    );

    let _ = std::fs::remove_dir_all(&ws);
}

#[test]
fn test_verify_respects_save_evidence_default_and_no_save_override() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let ok_cmd = probe_cmd_toml(&["ok"]);
    let toml = format!(
        "stack = \"rust\"\nsave_evidence = true\n[[layers]]\nname = \"ok\"\ncommand = {ok_cmd}\ntimeout_seconds = 10.0\n"
    );

    // 1. Full verify without --save must save when save_evidence = true in gauntlet.toml
    let ws_default = create_verify_test_workspace("verify_default_save", &toml, "- [x] Done\n");
    let out_default = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws_default.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run xgauntlet verify");
    assert!(
        out_default.status.success(),
        "verify should pass: stderr={}",
        String::from_utf8_lossy(&out_default.stderr)
    );
    assert!(
        ws_default.join("verification-report.json").is_file(),
        "full verify must save verification-report.json by default when save_evidence = true"
    );
    assert!(
        ws_default.join("evidence.md").is_file(),
        "full verify must save evidence.md by default when save_evidence = true"
    );
    let _ = std::fs::remove_dir_all(&ws_default);

    // 2. --no-save overrides save_evidence = true
    let ws_nosave = create_verify_test_workspace("verify_no_save", &toml, "- [x] Done\n");
    let out_nosave = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws_nosave.to_str().unwrap(),
            "--no-save",
        ])
        .output()
        .expect("failed to run xgauntlet verify --no-save");
    assert!(
        out_nosave.status.success(),
        "verify --no-save should succeed: stderr={}",
        String::from_utf8_lossy(&out_nosave.stderr)
    );
    assert!(
        !ws_nosave.join("verification-report.json").exists(),
        "--no-save must prevent writing verification-report.json"
    );
    let _ = std::fs::remove_dir_all(&ws_nosave);

    // 3. Partial --layer run must NOT auto-save unless --save is explicitly passed
    let ws_layer = create_verify_test_workspace("verify_layer_nosave", &toml, "- [x] Done\n");
    let out_layer = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws_layer.to_str().unwrap(),
            "--layer",
            "ok",
        ])
        .output()
        .expect("failed to run xgauntlet verify --layer ok");
    assert!(out_layer.status.success());
    assert!(
        !ws_layer.join("verification-report.json").exists(),
        "--layer verify must not auto-save verification-report.json without --save"
    );
    let _ = std::fs::remove_dir_all(&ws_layer);
}

#[test]
fn test_checkpoint_done_force_verify_flag_forces_rerun() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let ws = std::env::temp_dir().join(format!(
        "xgauntlet_cli_force_verify_{}_{count}_{nanos}",
        std::process::id()
    ));
    let sidecar = std::env::temp_dir().join(format!(
        "xgauntlet_cli_force_verify_ctr_{}_{count}_{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(ws.join("tasks")).unwrap();
    std::fs::create_dir_all(ws.join("crates")).unwrap();
    std::fs::create_dir_all(&sidecar).unwrap();
    let counter_file = sidecar.join("runs.txt");
    let counter_s = counter_file.to_string_lossy().replace('\\', "/");
    let cmd_toml = probe_cmd_toml(&["append", &counter_s, "x"]);

    assert!(Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(&ws)
        .status()
        .unwrap()
        .success());
    Command::new("git")
        .args(["config", "user.name", "Tester"])
        .current_dir(&ws)
        .status()
        .unwrap();
    Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(&ws)
        .status()
        .unwrap();
    Command::new("git")
        .args(["config", "core.autocrlf", "false"])
        .current_dir(&ws)
        .status()
        .unwrap();

    std::fs::write(
        ws.join("CONTEXT.md"),
        "**Task**:\nAn executable unit of work.\n_Avoid_: Ticket.\n",
    )
    .unwrap();
    std::fs::write(
        ws.join("gauntlet.toml"),
        format!("stack = \"rust\"\nsave_evidence = true\n\n[[layers]]\nname = \"unit\"\ncommand = {cmd_toml}\noptional = false\n"),
    )
    .unwrap();
    std::fs::write(
        ws.join("tasks/001-demo.md"),
        "---\ntype: Task Package\ntitle: \"Task 001: Demo\"\nstatus: active\nintent: enhancement\nscope:\n  - \"crates/**\"\n---\n\n# Task 001: Demo\n\n**Status**: `ACTIVE`\n\n## 📋 Acceptance Criteria\n- [x] Done\n\n## 🚫 Must NOT\n- None.\n",
    )
    .unwrap();
    std::fs::write(ws.join("crates/lib.rs"), "// red\n").unwrap();
    assert!(Command::new("git")
        .args(["add", "-A"])
        .current_dir(&ws)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["commit", "-m", "test(001): add failing test [RED]"])
        .current_dir(&ws)
        .status()
        .unwrap()
        .success());
    std::fs::write(ws.join("crates/lib.rs"), "// green\n").unwrap();

    let v_out = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("verify failed");
    assert!(
        v_out.status.success(),
        "verify failed:\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&v_out.stdout),
        String::from_utf8_lossy(&v_out.stderr)
    );

    let cp_out = Command::new(bin)
        .args([
            "checkpoint",
            "--phase",
            "done",
            "--task",
            "001",
            "--force-verify",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("checkpoint --force-verify failed");
    assert!(
        cp_out.status.success(),
        "checkpoint --phase done --force-verify must succeed:\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&cp_out.stdout),
        String::from_utf8_lossy(&cp_out.stderr)
    );
    let runs = std::fs::read_to_string(&counter_file)
        .map(|s| s.matches('x').count())
        .unwrap_or(0);
    assert_eq!(
        runs, 2,
        "--force-verify must force a full re-execution of the verification pipeline"
    );

    let _ = std::fs::remove_dir_all(&ws);
    let _ = std::fs::remove_dir_all(&sidecar);
}

#[test]
fn test_check_architecture_renders_build_rs_notices_and_verify_warns_early() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let ok_cmd = probe_cmd_toml(&["ok"]);
    let toml = format!(
        "stack = \"rust\"\nsave_evidence = false\n[[layers]]\nname = \"ok\"\ncommand = {ok_cmd}\ntimeout_seconds = 10.0\n"
    );
    let ws = create_verify_test_workspace("build_rs_cli", &toml, "- [x] Done\n");
    std::fs::write(
        ws.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(ws.join("build.rs"), "fn main() {}\n").unwrap();

    // 1. check-architecture renders notice cleanly and exits 0
    let arch_out = Command::new(bin)
        .args(["check-architecture", "--workspace", ws.to_str().unwrap()])
        .output()
        .expect("check-architecture failed");
    assert!(arch_out.status.success());
    let arch_stdout = String::from_utf8_lossy(&arch_out.stdout);
    assert!(
        arch_stdout.contains("build.rs") && arch_stdout.contains("rerun-if-changed"),
        "check-architecture CLI output must render notices, got:\n{arch_stdout}"
    );

    // 2. check-architecture --json includes notices
    let arch_json = Command::new(bin)
        .args([
            "check-architecture",
            "--workspace",
            ws.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("check-architecture --json failed");
    assert!(arch_json.status.success());
    let parsed: serde_json::Value =
        serde_json::from_slice(&arch_json.stdout).expect("must be valid JSON");
    assert!(
        parsed["notices"]
            .as_array()
            .is_some_and(|arr| !arr.is_empty()),
        "JSON report must contain non-empty notices array: {parsed}"
    );

    // 3. verify emits early stderr warning while --json remains clean
    let verify_out = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("verify failed");
    assert!(verify_out.status.success());
    let verify_stderr = String::from_utf8_lossy(&verify_out.stderr);
    assert!(
        verify_stderr.contains("build.rs") && verify_stderr.contains("rerun-if-changed"),
        "verify must emit early build.rs warning on stderr, got:\n{verify_stderr}"
    );

    let verify_json = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("verify --json failed");
    assert!(verify_json.status.success());
    let parsed_v: serde_json::Value = serde_json::from_slice(&verify_json.stdout)
        .expect("verify --json stdout must be valid JSON");
    assert_eq!(parsed_v["verdict"], "PASSED");

    let _ = std::fs::remove_dir_all(&ws);
}

#[test]
fn test_status_command_prints_compact_cockpit_snapshot() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let toml = "stack = \"rust\"\n[[layers]]\nname = \"ok\"\ncommand = [\"echo\", \"ok\"]\n";
    let ws = create_verify_test_workspace("cli_status", toml, "- [ ] AC1\n");

    let out = Command::new(bin)
        .args(["status", "--workspace", ws.to_str().unwrap()])
        .output()
        .expect("failed to execute xgauntlet status");
    assert!(
        out.status.success(),
        "xgauntlet status --workspace must exit 0, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("xGauntlet engine:")
            && stdout.contains("Task:")
            && stdout.contains("Gauntlet:")
            && stdout.contains("Git:"),
        "status output must include engine and cockpit summary, got:\n{stdout}"
    );

    let json_out = Command::new(bin)
        .args(["status", "--workspace", ws.to_str().unwrap(), "--json"])
        .output()
        .expect("failed to execute xgauntlet status --json");
    assert!(json_out.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&json_out.stdout)
        .unwrap_or_else(|e| panic!("status --json must be valid JSON ({e})"));
    assert!(parsed.get("engine").is_some());
    assert!(parsed.get("cockpit").is_some());

    let _ = std::fs::remove_dir_all(&ws);
}

#[test]
fn test_verify_fail_fast_incomplete_allow_incomplete_opt_in_and_verify_active_env() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let sidecar = std::env::temp_dir().join(format!(
        "xgauntlet_cli_t123_sidecar_{}_{count}_{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&sidecar).unwrap();
    let marker = sidecar.join("ran.txt");
    let env_file = sidecar.join("env.txt");
    let marker_s = marker.to_string_lossy().replace('\\', "/");
    let env_s = env_file.to_string_lossy().replace('\\', "/");
    let probe_cmd = probe_cmd_toml(&["probe-env", &marker_s, "XGAUNTLET_VERIFY_ACTIVE", &env_s]);
    let toml = format!(
        "stack = \"rust\"\nsave_evidence = false\n[[layers]]\nname = \"probe\"\ncommand = {probe_cmd}\ntimeout_seconds = 10.0\n"
    );
    let ws =
        create_verify_test_workspace("t123_allow_incomplete", &toml, "- [ ] Pending criterion\n");

    // 1. Default verify must fail fast without running layers
    let out = Command::new(bin)
        .env_remove("XGAUNTLET_VERIFY_ACTIVE")
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run xgauntlet verify");
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("[INCOMPLETE]"),
        "expected [INCOMPLETE] on fail-fast verify, got:\n{stdout}"
    );
    assert!(
        !marker.exists(),
        "default verify must NOT run layers when task has unresolved criteria"
    );

    // 2. --allow-incomplete must run layers and inject XGAUNTLET_VERIFY_ACTIVE=1
    let out_allow = Command::new(bin)
        .env_remove("XGAUNTLET_VERIFY_ACTIVE")
        .args([
            "verify",
            "--task",
            "001",
            "--allow-incomplete",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run xgauntlet verify --allow-incomplete");
    assert!(!out_allow.status.success());
    let stdout_allow = String::from_utf8_lossy(&out_allow.stdout);
    assert!(
        stdout_allow.contains("[INCOMPLETE]"),
        "expected [INCOMPLETE] with --allow-incomplete when criteria remain unchecked, got:\n{stdout_allow}"
    );
    assert!(
        marker.exists(),
        "--allow-incomplete must execute verification layers"
    );
    let captured_env = std::fs::read_to_string(&env_file)
        .expect("env capture file should be written")
        .trim()
        .to_string();
    assert_eq!(
        captured_env, "1",
        "verify must inject XGAUNTLET_VERIFY_ACTIVE=1 into layer env"
    );

    let _ = std::fs::remove_dir_all(&ws);
    let _ = std::fs::remove_dir_all(&sidecar);
}

#[test]
fn test_verify_layer_runs_selected_layer_despite_unresolved_criteria() {
    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let sidecar = std::env::temp_dir().join(format!(
        "xgauntlet_cli_t132_sidecar_{}_{count}_{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&sidecar).unwrap();
    let marker_fast = sidecar.join("fast.txt");
    let marker_slow = sidecar.join("slow.txt");
    let fast_cmd = probe_cmd_toml(&[
        "touch",
        &marker_fast.to_string_lossy().replace('\\', "/"),
        "fast",
    ]);
    let slow_cmd = probe_cmd_toml(&[
        "touch",
        &marker_slow.to_string_lossy().replace('\\', "/"),
        "slow",
    ]);
    let toml = format!(
        "stack = \"rust\"\nsave_evidence = true\n\n[[layers]]\nname = \"fast\"\ncommand = {fast_cmd}\ntimeout_seconds = 10.0\n\n[[layers]]\nname = \"slow\"\ncommand = {slow_cmd}\ntimeout_seconds = 10.0\n"
    );
    let ws = create_verify_test_workspace("t132_verify_layer", &toml, "- [ ] Pending criterion\n");

    // 1. Full verify without --layer or --allow-incomplete must fail fast without running layers
    let out_full = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run full verify");
    assert!(!out_full.status.success());
    let stdout_full = String::from_utf8_lossy(&out_full.stdout);
    assert!(stdout_full.contains("[INCOMPLETE]"), "got:\n{stdout_full}");
    assert!(!marker_fast.exists(), "full verify must not run fast layer");
    assert!(!marker_slow.exists(), "full verify must not run slow layer");

    // 2. verify --layer fast must run selected layer despite unchecked - [ ], without saving evidence
    let out_layer = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--layer",
            "fast",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run verify --layer fast");
    let stdout_layer = String::from_utf8_lossy(&out_layer.stdout);
    let stderr_layer = String::from_utf8_lossy(&out_layer.stderr);
    assert!(
        marker_fast.exists(),
        "--layer fast must execute selected layer despite unchecked criteria; stdout:\n{stdout_layer}\nstderr:\n{stderr_layer}"
    );
    assert!(
        !marker_slow.exists(),
        "--layer fast must not run slow layer"
    );
    assert!(
        !ws.join("verification-report.json").exists(),
        "--layer fast must not auto-save verification-report.json"
    );
    assert!(
        stdout_layer.contains("fast")
            && stdout_layer.contains("[PASSED]")
            && stdout_layer.contains("[INCOMPLETE]"),
        "expected fast [PASSED] and task [INCOMPLETE] in stdout:\n{stdout_layer}"
    );
    assert!(
        !stderr_layer.contains("without running layers"),
        "stderr must not say 'without running layers' for --layer run:\n{stderr_layer}"
    );

    // 3. verify --layer fast --json returns valid JSON with INCOMPLETE verdict and 1 passing check
    let out_json = Command::new(bin)
        .args([
            "verify",
            "--task",
            "001",
            "--layer",
            "fast",
            "--json",
            "--workspace",
            ws.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run verify --layer fast --json");
    let parsed: serde_json::Value = serde_json::from_slice(&out_json.stdout).unwrap_or_else(|e| {
        panic!(
            "invalid JSON ({e}):\n{}",
            String::from_utf8_lossy(&out_json.stdout)
        )
    });
    assert_eq!(parsed["verdict"], "INCOMPLETE");
    let checks = parsed["checks"].as_array().expect("checks array");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["name"], "fast");
    assert_eq!(checks[0]["passed"], true);

    let _ = std::fs::remove_dir_all(&ws);
    let _ = std::fs::remove_dir_all(&sidecar);
}
