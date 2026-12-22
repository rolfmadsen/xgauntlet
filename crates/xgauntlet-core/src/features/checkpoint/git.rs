//! Git staging and conventional commit creation primitives.
//!
//! Enforces ADR 0003: strictly local operations, no remote push, no destructive clean/resets.

use std::path::Path;
use std::process::Command;

use super::models::{CheckpointError, CheckpointPhase};

/// Extracts the short task identifier (e.g. "014" from "014-phase-checkpoint-engine").
pub fn extract_short_task_id(task_id: &str) -> &str {
    if let Some((prefix, _)) = task_id.split_once('-') {
        if !prefix.is_empty() {
            return prefix;
        }
    }
    task_id
}

/// Formats a conventional git commit message adhering to xGauntlet phase checkpoint standards.
pub fn compose_commit_message(
    phase: CheckpointPhase,
    task_id: &str,
    user_message: Option<&str>,
) -> String {
    let short_id = extract_short_task_id(task_id);

    let raw_msg = match user_message {
        Some(m) if !m.trim().is_empty() => m.trim(),
        _ => return phase.default_message(short_id),
    };

    // If caller provided a fully formed conventional message, reuse it
    let prefix = phase.conventional_prefix();
    let tag = phase.phase_tag();

    let clean_body = if let Some(stripped) = raw_msg.strip_prefix(&format!("{prefix}({short_id}):"))
    {
        stripped.trim()
    } else if let Some(stripped) = raw_msg.strip_prefix(&format!("{prefix}:")) {
        stripped.trim()
    } else {
        raw_msg
    };

    let body_without_tag = if let Some(t) = tag {
        clean_body.strip_suffix(t).unwrap_or(clean_body).trim()
    } else {
        clean_body
    };

    match tag {
        Some(t) => format!("{prefix}({short_id}): {body_without_tag} {t}"),
        None => format!("{prefix}({short_id}): {body_without_tag}"),
    }
}

/// Collects modified, staged, deleted, renamed, and untracked workspace paths
/// without mutating `.git/index`.
///
/// Mirrors the `.xgauntlet` / `.worktrees` exclusion rules applied by `stage_workspace_changes`.
pub fn collect_pending_workspace_changes(workspace: &Path) -> Result<Vec<String>, CheckpointError> {
    let output = Command::new("git")
        .args(["status", "--porcelain=v1", "-uall", "-z"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to check git status: {e}")))?;

    if !output.status.success() {
        return Err(CheckpointError::GitError(
            "'git status --porcelain=v1 -uall -z' failed with non-zero exit code".to_string(),
        ));
    }

    let mut entries = output.stdout.split(|&b| b == 0).filter(|e| !e.is_empty());
    let mut files = Vec::new();
    let mut seen = std::collections::BTreeSet::new();

    let mut push_path = |raw: &[u8]| {
        let norm = String::from_utf8_lossy(raw).replace('\\', "/");
        if norm.is_empty()
            || norm == ".xgauntlet"
            || norm.starts_with(".xgauntlet/")
            || norm == ".worktrees"
            || norm.starts_with(".worktrees/")
        {
            return;
        }
        if seen.insert(norm.clone()) {
            files.push(norm);
        }
    };

    while let Some(entry) = entries.next() {
        if entry.len() < 4 {
            continue;
        }
        let x = entry[0];
        let y = entry[1];
        push_path(&entry[3..]);
        if matches!(x, b'R' | b'C') || matches!(y, b'R' | b'C') {
            if let Some(orig_path) = entries.next() {
                push_path(orig_path);
            }
        }
    }

    Ok(files)
}

/// Stages all workspace modifications into the Git index.
///
/// Returns list of staged files.
pub fn stage_workspace_changes(workspace: &Path) -> Result<Vec<String>, CheckpointError> {
    let add_output = Command::new("git")
        .args(["add", "-A"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to execute 'git add -A': {e}")))?;

    if !add_output.status.success() {
        return Err(CheckpointError::GitError(
            "'git add -A' failed with non-zero exit code".to_string(),
        ));
    }

    let has_head = Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", "HEAD"])
        .current_dir(workspace)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if has_head {
        let _ = Command::new("git")
            .args(["reset", "-q", "HEAD", "--", ".xgauntlet", ".worktrees"])
            .current_dir(workspace)
            .output();
    } else {
        let _ = Command::new("git")
            .args([
                "rm",
                "--cached",
                "-r",
                "-q",
                "--ignore-unmatch",
                "--",
                ".xgauntlet",
                ".worktrees",
            ])
            .current_dir(workspace)
            .output();
    }

    let diff_output = Command::new("git")
        .args(["diff", "--cached", "--name-only"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to inspect cached diff: {e}")))?;

    if !diff_output.status.success() {
        return Err(CheckpointError::GitError(
            "'git diff --cached' failed with non-zero exit code".to_string(),
        ));
    }

    let staged_files: Vec<String> = String::from_utf8_lossy(&diff_output.stdout)
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    Ok(staged_files)
}

/// Seals tracked verification evidence files (`verification-report.json`, `evidence.md`) in a
/// follow-up local commit if post-commit lineage updates left them dirty.
pub fn seal_tracked_evidence_files(
    workspace: &Path,
    task_id: &str,
) -> Result<Option<String>, CheckpointError> {
    let mut dirty_tracked = Vec::new();
    for candidate in ["verification-report.json", "evidence.md"] {
        if !workspace.join(candidate).is_file() {
            continue;
        }
        let tracked = Command::new("git")
            .args(["ls-files", "--error-unmatch", "--", candidate])
            .current_dir(workspace)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if !tracked {
            continue;
        }
        let status_out = Command::new("git")
            .args(["status", "--porcelain", "--", candidate])
            .current_dir(workspace)
            .output()
            .map_err(|e| CheckpointError::GitError(format!("Failed to check git status: {e}")))?;
        if status_out.status.success()
            && !String::from_utf8_lossy(&status_out.stdout)
                .trim()
                .is_empty()
        {
            dirty_tracked.push(candidate);
        }
    }

    if dirty_tracked.is_empty() {
        return Ok(None);
    }

    let mut add_cmd = Command::new("git");
    add_cmd.args(["add", "--"]);
    add_cmd.args(&dirty_tracked);
    let add_output = add_cmd
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to stage evidence files: {e}")))?;
    if !add_output.status.success() {
        return Err(CheckpointError::GitError(
            "Failed to stage post-commit evidence files".to_string(),
        ));
    }

    let short_id = extract_short_task_id(task_id);
    let msg = format!("chore({short_id}): seal post-commit evidence [EVIDENCE]");
    let oid = execute_git_commit(workspace, &msg, false)?;
    Ok(Some(oid))
}

/// Executes a local git commit and returns the generated commit OID hash.
///
/// Under ADR 0003, this NEVER pushes to any remote.
pub fn execute_git_commit(
    workspace: &Path,
    commit_message: &str,
    allow_empty: bool,
) -> Result<String, CheckpointError> {
    let mut commit_cmd = Command::new("git");
    commit_cmd.arg("commit");
    commit_cmd.args(["-m", commit_message]);
    if allow_empty {
        commit_cmd.arg("--allow-empty");
    }
    commit_cmd.current_dir(workspace);

    let output = commit_cmd
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to execute 'git commit': {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(CheckpointError::GitError(format!(
            "git commit failed (exit code {:?}): {}\n{}",
            output.status.code(),
            stderr.trim(),
            stdout.trim()
        )));
    }

    let oid_output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to rev-parse HEAD: {e}")))?;

    if !oid_output.status.success() {
        return Err(CheckpointError::GitError(
            "Failed to resolve HEAD commit OID after commit".to_string(),
        ));
    }

    let oid = String::from_utf8_lossy(&oid_output.stdout)
        .trim()
        .to_string();
    Ok(oid)
}

/// Resolves the current git branch name.
pub fn get_current_branch(workspace: &Path) -> Result<String, CheckpointError> {
    let output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to rev-parse branch: {e}")))?;

    if !output.status.success() {
        return Err(CheckpointError::GitError(
            "Failed to determine current git branch".to_string(),
        ));
    }

    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if branch.is_empty() || branch == "HEAD" {
        Ok("main".to_string())
    } else {
        Ok(branch)
    }
}

/// Resolves the current HEAD commit hash (40-char OID).
pub fn get_head_commit_oid(workspace: &Path) -> Result<String, CheckpointError> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to rev-parse HEAD: {e}")))?;

    if !output.status.success() {
        return Err(CheckpointError::GitError(
            "Failed to resolve HEAD commit OID".to_string(),
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Inspects how many commits the current branch is ahead of its remote upstream.
pub fn get_commits_ahead(workspace: &Path) -> Result<usize, CheckpointError> {
    let output = Command::new("git")
        .args(["rev-list", "--count", "@{u}..HEAD"])
        .current_dir(workspace)
        .output();

    match output {
        Ok(out) if out.status.success() => {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            Ok(s.parse::<usize>().unwrap_or(0))
        }
        _ => {
            // Upstream might not exist, count commits on branch as fallback
            Ok(0)
        }
    }
}

/// Checks whether the Git workspace is clean (no unstaged/staged modifications).
pub fn is_worktree_clean(workspace: &Path) -> Result<bool, CheckpointError> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to check git status: {e}")))?;

    if !output.status.success() {
        return Err(CheckpointError::GitError(
            "Failed to inspect git worktree status".to_string(),
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.trim().is_empty())
}

/// Verifies write access to the repository's Git directory before expensive pre-flight checks.
///
/// Resolves `.git` via `git rev-parse --git-dir` (worktree-compatible) and tests write access with
/// a unique `create_new(true)` temporary probe file without touching any active `.git/index.lock`.
pub fn ensure_git_dir_writable(workspace: &Path) -> Result<(), CheckpointError> {
    let git_dir_out = Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .current_dir(workspace)
        .output()
        .map_err(|e| CheckpointError::GitError(format!("Failed to resolve .git directory: {e}")))?;

    if !git_dir_out.status.success() {
        let stderr = String::from_utf8_lossy(&git_dir_out.stderr);
        return Err(CheckpointError::GitError(format!(
            "Unable to resolve .git directory in '{}': {}",
            workspace.display(),
            stderr.trim()
        )));
    }

    let raw_git_dir = String::from_utf8_lossy(&git_dir_out.stdout)
        .trim()
        .to_string();
    let git_dir = if Path::new(&raw_git_dir).is_absolute() {
        std::path::PathBuf::from(&raw_git_dir)
    } else {
        workspace.join(&raw_git_dir)
    };

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let probe_path = git_dir.join(format!(
        ".xgauntlet-write-probe-{}-{nanos}",
        std::process::id()
    ));

    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe_path)
    {
        Ok(file) => {
            drop(file);
            let _ = std::fs::remove_file(&probe_path);
            Ok(())
        }
        Err(e) => Err(CheckpointError::GitError(format!(
            "Git directory '{}' is read-only or not writable (cannot create .git/index.lock): {e}. Re-run checkpoint outside the read-only sandbox.",
            git_dir.display()
        ))),
    }
}
