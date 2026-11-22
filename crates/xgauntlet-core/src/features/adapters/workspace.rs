//! Shared git-worktree-aware workspace resolution across all harness adapters (ADR 0006 & ADR 0014).

use serde_json::Value;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Checks if a directory represents a valid xGauntlet repository or linked git worktree root.
pub fn is_valid_workspace(path: &Path) -> bool {
    path.is_dir()
        && (path.join("gauntlet.toml").is_file()
            || path.join("tasks").is_dir()
            || path.join(".agents").is_dir())
}

/// Resolves the canonical `.git` common directory for a repository root or linked `git worktree` without spawning processes.
fn resolve_git_common_dir(dir: &Path) -> Option<PathBuf> {
    let dot_git = dir.join(".git");
    if dot_git.is_dir() {
        return dot_git.canonicalize().ok();
    }
    if dot_git.is_file() {
        let content = fs::read_to_string(&dot_git).ok()?;
        let gitdir_raw = content
            .lines()
            .find_map(|line| line.trim().strip_prefix("gitdir:"))?
            .trim();
        let gitdir_path = if Path::new(gitdir_raw).is_absolute() {
            PathBuf::from(gitdir_raw)
        } else {
            dir.join(gitdir_raw)
        };
        let canonical_gitdir = gitdir_path.canonicalize().ok()?;
        let commondir_file = canonical_gitdir.join("commondir");
        if commondir_file.is_file() {
            let rel = fs::read_to_string(&commondir_file).ok()?;
            let trimmed = rel.trim();
            if !trimmed.is_empty() {
                let common = if Path::new(trimmed).is_absolute() {
                    PathBuf::from(trimmed)
                } else {
                    canonical_gitdir.join(trimmed)
                };
                if let Ok(canon) = common.canonicalize() {
                    return Some(canon);
                }
            }
        }
        return Some(canonical_gitdir);
    }
    None
}

/// Resolves the primary repository root directory from a linked `git worktree` (or the repo itself).
pub fn resolve_primary_repo_root(dir: &Path) -> Option<PathBuf> {
    let common_dir = resolve_git_common_dir(dir)?;
    if common_dir.file_name().and_then(|s| s.to_str()) == Some(".git") {
        return common_dir.parent().map(|p| p.to_path_buf());
    }
    None
}

fn is_local_clone_of(base_ws: &Path, base_common: &Path, candidate: &Path) -> bool {
    let cand_git = candidate.join(".git");
    if !cand_git.is_dir() {
        return false;
    }

    // 1. Check .git/objects/info/alternates pointing at base repo objects
    let alternates = cand_git.join("objects/info/alternates");
    if alternates.is_file() {
        if let Ok(content) = fs::read_to_string(&alternates) {
            if let Ok(base_objects) = base_common.join("objects").canonicalize() {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') {
                        continue;
                    }
                    let alt_path = Path::new(trimmed);
                    let resolved = if alt_path.is_absolute() {
                        alt_path.to_path_buf()
                    } else {
                        cand_git.join("objects").join(alt_path)
                    };
                    if let Ok(canon) = resolved.canonicalize() {
                        if canon == base_objects {
                            return true;
                        }
                    }
                }
            }
        }
    }

    // 2. Check .git/config [remote "origin"] url matching canonicalized base_ws
    let git_config = cand_git.join("config");
    if git_config.is_file() {
        if let (Ok(content), Ok(canon_base)) =
            (fs::read_to_string(&git_config), base_ws.canonicalize())
        {
            let mut in_origin = false;
            for raw_line in content.lines() {
                let line = raw_line.trim();
                if line.starts_with('[') && line.ends_with(']') {
                    in_origin = line.eq_ignore_ascii_case("[remote \"origin\"]");
                    continue;
                }
                if in_origin {
                    if let Some((k, v)) = line.split_once('=') {
                        if k.trim().eq_ignore_ascii_case("url") {
                            let url_raw = v.trim();
                            let url_path_str = url_raw.strip_prefix("file://").unwrap_or(url_raw);
                            let url_path = Path::new(url_path_str);
                            if let Ok(canon_url) = url_path.canonicalize() {
                                if canon_url == canon_base {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    false
}

/// Verifies that `candidate` belongs to the exact same Git repository as `base_ws`
/// (primary repo, linked git worktree, or local `Workspace: "branch"` clone of `base_ws`).
pub fn is_same_git_repo_worktree(base_ws: &Path, candidate: &Path) -> bool {
    match (
        resolve_git_common_dir(base_ws),
        resolve_git_common_dir(candidate),
    ) {
        (Some(base_common), Some(cand_common)) => {
            base_common == cand_common || is_local_clone_of(base_ws, &base_common, candidate)
        }
        _ => false,
    }
}

fn collect_payload_candidates(payload: &Value) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(cwd_str) = payload.get("cwd").and_then(|v| v.as_str()) {
        if !cwd_str.trim().is_empty() {
            candidates.push(PathBuf::from(cwd_str));
        }
    }
    if let Some(arr) = payload.get("workspacePaths").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(ws_str) = item.as_str() {
                if !ws_str.trim().is_empty() {
                    candidates.push(PathBuf::from(ws_str));
                }
            }
        }
    }
    candidates
}

/// Resolves the effective workspace directory from stdin hook payload across all harnesses.
///
/// Security contract (ADR 0006 + ADR 0014):
/// - If the hook process CWD (`workspace`) is already a valid workspace, unrelated repositories in `cwd`/`workspacePaths` are NEVER trusted.
/// - However, if the payload carries a verified `git worktree` sharing the exact same Git common directory as `workspace`, that worktree becomes the effective workspace.
pub fn resolve_effective_workspace(workspace: &Path, payload: &Value) -> PathBuf {
    if is_valid_workspace(workspace) {
        let canon_base = workspace.canonicalize().ok();
        for cand in collect_payload_candidates(payload) {
            if !is_valid_workspace(&cand) {
                continue;
            }
            if let (Some(ref b), Ok(c)) = (&canon_base, cand.canonicalize()) {
                if b == &c {
                    return workspace.to_path_buf();
                }
            }
            if is_same_git_repo_worktree(workspace, &cand) {
                return cand;
            }
        }
        return workspace.to_path_buf();
    }

    // Fallback when hook was invoked from an unconfigured parent directory (e.g. $HOME)
    if let Some(arr) = payload.get("workspacePaths").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(ws_str) = item.as_str() {
                let p = PathBuf::from(ws_str);
                if p.is_dir() {
                    return p;
                }
            }
        }
    }

    if let Some(cwd_str) = payload.get("cwd").and_then(|v| v.as_str()) {
        let p = PathBuf::from(cwd_str);
        if is_valid_workspace(&p) {
            return p;
        }
    }

    workspace.to_path_buf()
}

fn is_absolute_filesystem_path(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || crate::features::policy::has_path_traversal(trimmed)
        || Path::new(trimmed)
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return false;
    }

    let norm = trimmed.replace('\\', "/");
    let stripped = norm.strip_prefix("//?/").unwrap_or(&norm);
    if stripped.starts_with("//") {
        return false;
    }
    if stripped.starts_with('/') {
        return true;
    }

    let bytes = stripped.as_bytes();
    bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/'
}

fn canonicalize_target_fail_closed(raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if !is_absolute_filesystem_path(trimmed) {
        return None;
    }

    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut cursor = Path::new(trimmed);
    loop {
        match fs::symlink_metadata(cursor) {
            Ok(_) => {
                let mut canon = fs::canonicalize(cursor).ok()?;
                for part in tail.into_iter().rev() {
                    canon.push(part);
                }
                return Some(canon);
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                let file_name = cursor.file_name()?;
                if file_name == ".." {
                    return None;
                }
                tail.push(file_name.to_os_string());
                cursor = cursor.parent()?;
            }
            Err(_) => return None,
        }
    }
}

fn is_strictly_inside(canon_target: &Path, canon_root: &Path) -> bool {
    canon_target != canon_root && canon_target.starts_with(canon_root)
}

fn is_user_home_dir(canon_dir: &Path) -> bool {
    for var in ["HOME", "USERPROFILE"] {
        if let Some(val) = std::env::var_os(var) {
            if !val.is_empty() {
                if let Ok(canon_home) = PathBuf::from(val).canonicalize() {
                    if canon_home == canon_dir {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn is_safe_secondary_workspace_root(candidate: &Path) -> Option<PathBuf> {
    let raw = candidate.to_str()?;
    if !is_absolute_filesystem_path(raw) || !candidate.is_dir() {
        return None;
    }
    if !(is_valid_workspace(candidate) || candidate.join(".git").exists()) {
        return None;
    }
    let canon = candidate.canonicalize().ok()?;
    if canon.parent().is_none() || is_user_home_dir(&canon) {
        return None;
    }
    Some(canon)
}

fn collect_workspace_paths(payload: &Value) -> Vec<PathBuf> {
    let Some(arr) = payload.get("workspacePaths").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| item.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && is_absolute_filesystem_path(s))
        .map(PathBuf::from)
        .collect()
}

fn is_primary_anchored_in_workspace_paths(workspace: &Path, ws_paths: &[PathBuf]) -> bool {
    let canon_primary = workspace.canonicalize().ok();
    ws_paths.iter().any(|entry| {
        if let (Some(ref cp), Ok(ce)) = (&canon_primary, entry.canonicalize()) {
            if cp == &ce {
                return true;
            }
        }
        is_valid_workspace(entry) && is_same_git_repo_worktree(workspace, entry)
    })
}

/// Resolves the effective workspace for a specific file target in multi-root `workspacePaths` (Antigravity).
///
/// Security contract (ADR 0006 + ADR 0014 Task 109 addendum):
/// - Preserves primary `workspace` and its verified same-repo worktrees first.
/// - Allows switching to a secondary root in `workspacePaths` only when `target_path` is an
///   absolute filesystem path resolving strictly inside that root (via `symlink_metadata()`),
///   the root is a valid workspace or `.git` repository (excluding `/` and `$HOME`/`%USERPROFILE%`),
///   and `workspacePaths` anchors the session to primary when `workspace` is valid.
pub fn resolve_effective_workspace_for_target(
    workspace: &Path,
    payload: &Value,
    target_path: Option<&str>,
) -> PathBuf {
    let primary_is_valid = is_valid_workspace(workspace);
    let baseline = resolve_effective_workspace(workspace, payload);

    let Some(raw_target) = target_path.map(str::trim).filter(|s| !s.is_empty()) else {
        return baseline;
    };
    let Some(canon_target) = canonicalize_target_fail_closed(raw_target) else {
        return baseline;
    };

    let ws_paths = collect_workspace_paths(payload);
    if ws_paths.is_empty() {
        return baseline;
    }

    if primary_is_valid {
        if let Ok(canon_ws) = workspace.canonicalize() {
            if is_strictly_inside(&canon_target, &canon_ws) {
                return baseline;
            }
        }
        if let Ok(canon_base) = baseline.canonicalize() {
            if is_strictly_inside(&canon_target, &canon_base) {
                return baseline;
            }
        }
        if !is_primary_anchored_in_workspace_paths(workspace, &ws_paths) {
            return baseline;
        }
    }

    let mut best: Option<(usize, PathBuf)> = None;
    for cand in ws_paths {
        let Some(canon_cand) = is_safe_secondary_workspace_root(&cand) else {
            continue;
        };
        if is_strictly_inside(&canon_target, &canon_cand) {
            let len = canon_cand.as_os_str().len();
            if best.as_ref().is_none_or(|(best_len, _)| len > *best_len) {
                best = Some((len, cand));
            }
        }
    }

    best.map(|(_, p)| p).unwrap_or(baseline)
}
