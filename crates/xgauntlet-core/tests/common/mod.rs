//! Shared cross-platform helpers for `xgauntlet-core` integration tests.

use std::path::Path;
use std::process::Command;

/// Returns the normalized path to the shared zero-dependency Node.js test probe.
#[allow(dead_code)]
pub fn test_probe_path() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/test_probe.mjs")
        .to_string_lossy()
        .replace('\\', "/")
}

/// Builds a cross-platform command vector invoking `test_probe.mjs` via `node`.
#[allow(dead_code)]
pub fn probe_cmd(args: &[&str]) -> Vec<String> {
    let mut cmd = Vec::with_capacity(args.len() + 2);
    cmd.push("node".to_string());
    cmd.push(test_probe_path());
    cmd.extend(args.iter().map(|s| (*s).to_string()));
    cmd
}

/// Serializes `probe_cmd(args)` as a JSON/TOML string array for `gauntlet.toml`.
#[allow(dead_code)]
pub fn probe_cmd_toml(args: &[&str]) -> String {
    serde_json::to_string(&probe_cmd(args)).expect("valid JSON/TOML array")
}

/// Initializes a deterministic local Git repository with `core.autocrlf = false`.
#[allow(dead_code)]
pub fn init_git_repo(ws: &Path) {
    let init = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(ws)
        .output()
        .expect("failed to execute git init");
    if !init.status.success() {
        let fallback = Command::new("git")
            .args(["init"])
            .current_dir(ws)
            .output()
            .expect("failed to execute fallback git init");
        assert!(fallback.status.success(), "git init failed");
    }
    for (key, value) in [
        ("user.name", "Test Craftsman"),
        ("user.email", "craftsman@xgauntlet.dev"),
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
    ] {
        let out = Command::new("git")
            .args(["config", key, value])
            .current_dir(ws)
            .output()
            .expect("failed to execute git config");
        assert!(out.status.success(), "git config {key} {value} failed");
    }
}

/// Stages all files and creates a local Git commit in `ws`.
#[allow(dead_code)]
pub fn git_commit_all(ws: &Path, msg: &str) {
    let add = Command::new("git")
        .args(["add", "-A"])
        .current_dir(ws)
        .output()
        .expect("failed to execute git add");
    assert!(add.status.success(), "git add -A failed");
    let commit = Command::new("git")
        .args(["commit", "-q", "-m", msg])
        .current_dir(ws)
        .output()
        .expect("failed to execute git commit");
    assert!(commit.status.success(), "git commit failed");
}
