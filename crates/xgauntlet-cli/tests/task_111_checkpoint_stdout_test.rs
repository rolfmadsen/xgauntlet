//! Integration tests for Task 111: Checkpoint stdout hygiene (no leaked raw git SHA).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "xgauntlet_cli_task111_{name}_{}_{count}_{nanos}",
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

fn git_ok(ws: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(ws)
        .output()
        .expect("execute git");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn test_task_111_checkpoint_stdout_does_not_leak_raw_git_sha() {
    let temp = TempDir::new("stdout_hygiene");
    let ws = &temp.path;

    git_ok(ws, &["init", "-b", "main"]);
    git_ok(ws, &["config", "user.name", "Test User"]);
    git_ok(ws, &["config", "user.email", "test@example.com"]);

    fs::write(
        ws.join("CONTEXT.md"),
        r#"---
type: Knowledge Bundle Index
title: "Test Context"
description: "Glossary"
status: stable
---

# Glossary

**Task**:
An executable unit of engineering work.
_Avoid_: Ticket.
"#,
    )
    .unwrap();

    fs::create_dir_all(ws.join("tasks")).unwrap();
    let task_path = ws.join("tasks/001-stdout-hygiene.md");
    fs::write(
        &task_path,
        r#"---
type: Task Package
title: "Task 001: Stdout Hygiene"
description: "Verify checkpoint stdout starts cleanly"
status: active
scope:
  - "src/**"
test_refs:
  - "tests/**"
---

# Task 001: Stdout Hygiene

**Status**: `ACTIVE`

## 🎯 Formål
Verify clean checkpoint stdout.

## 📋 Acceptance Criteria
- [ ] First non-empty line is checkpoint engine header.

## 🚫 Must NOT
- Must not leak raw git rev-parse SHA.
"#,
    )
    .unwrap();

    // Commit initial state so HEAD exists when git rev-parse --verify --quiet HEAD runs
    git_ok(ws, &["add", "-A"]);
    git_ok(ws, &["commit", "-m", "chore: initial baseline"]);

    // Modify task file to trigger a real SPEC checkpoint commit
    let mut updated = fs::read_to_string(&task_path).unwrap();
    updated.push_str("\n## 📝 Revisions\n- 2026-11-28: Ready for spec checkpoint.\n");
    fs::write(&task_path, updated).unwrap();

    let bin = env!("CARGO_BIN_EXE_xgauntlet");
    let output = Command::new(bin)
        .args(["checkpoint", "--phase", "spec", "--task", "001"])
        .current_dir(ws)
        .output()
        .expect("run xgauntlet checkpoint");

    assert!(
        output.status.success(),
        "checkpoint --phase spec failed.\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");

    let is_40_hex_sha =
        first_line.len() == 40 && first_line.chars().all(|c| c.is_ascii_hexdigit());
    assert!(
        !is_40_hex_sha,
        "checkpoint stdout must not leak a raw 40-char git SHA on line 1, got: {stdout}"
    );
    assert_eq!(
        first_line, "=== xGauntlet Phase Checkpoint Engine ===",
        "checkpoint stdout must start with engine header, got: {stdout}"
    );
}
