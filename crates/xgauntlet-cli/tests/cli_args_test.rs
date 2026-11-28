use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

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
    let toml = if cfg!(windows) {
        "stack = \"rust\"\n[[layers]]\nname = \"ok\"\ncommand = [\"cmd\", \"/C\", \"echo ok\"]\ntimeout_seconds = 10.0\n"
    } else {
        "stack = \"rust\"\n[[layers]]\nname = \"ok\"\ncommand = [\"echo\", \"ok\"]\ntimeout_seconds = 10.0\n"
    };
    let ws = create_verify_test_workspace(
        "verify_incomplete",
        toml,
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
    let toml = if cfg!(windows) {
        "stack = \"rust\"\n[[layers]]\nname = \"noisy-fail\"\ncommand = [\"cmd\", \"/C\", \"for /L %i in (1,1,40) do @echo TAIL_LINE_%i & exit /b 1\"]\ntimeout_seconds = 10.0\n"
    } else {
        "stack = \"rust\"\n[[layers]]\nname = \"noisy-fail\"\ncommand = [\"sh\", \"-c\", \"i=1; while [ $i -le 40 ]; do printf 'TAIL_LINE_%02d\\n' $i; i=$((i+1)); done; exit 1\"]\ntimeout_seconds = 10.0\n"
    };
    let ws = create_verify_test_workspace("verify_tail", toml, "- [x] Done\n");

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
    let toml = if cfg!(windows) {
        "stack = \"rust\"\n[[layers]]\nname = \"near-timeout\"\ncommand = [\"powershell\", \"-NoProfile\", \"-Command\", \"Start-Sleep -Milliseconds 450\"]\ntimeout_seconds = 0.50\n"
    } else {
        "stack = \"rust\"\n[[layers]]\nname = \"near-timeout\"\ncommand = [\"sleep\", \"0.45\"]\ntimeout_seconds = 0.50\n"
    };
    let ws = create_verify_test_workspace("verify_margin", toml, "- [x] Done\n");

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
