//! Acceptance tests for Task 109: Safe Multi-Root Workspace Resolution for Antigravity `workspacePaths`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xgauntlet_core::features::adapters::{get_adapter, AntigravityAdapter, HarnessAdapter};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "xg_t109_{prefix}_{}_{seq}_{nanos}",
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

fn write_active_task(ws: &Path, id: &str, scope: &str) {
    let tasks_dir = ws.join("tasks");
    fs::create_dir_all(&tasks_dir).unwrap();
    let content = format!(
        "---\n\
         type: Task Package\n\
         title: \"Task {id}\"\n\
         description: \"Test task {id}\"\n\
         status: active\n\
         generated: {{ by: process:test, at: \"2026-11-22T15:40:00Z\" }}\n\
         tags: [test]\n\
         scope:\n\
           - \"{scope}\"\n\
         test_refs:\n\
           - \"tests/test_{id}.rs\"\n\
         ---\n\n\
         # Task {id}\n\n\
         **Status**: `ACTIVE`\n\
         **Intent**: `🔄 ENHANCEMENT`\n\n\
         ## 🎯 Formål\nTest.\n\n\
         ## 📋 Acceptance Criteria\n- [ ] AC1\n\n\
         ## 🚫 Must NOT\n- None.\n"
    );
    fs::write(tasks_dir.join(format!("{id}.md")), content).unwrap();
}

fn init_xgauntlet_workspace(dir: &Path) {
    fs::create_dir_all(dir.join("tasks")).unwrap();
    fs::write(dir.join("gauntlet.toml"), "stack = \"rust\"\n").unwrap();
}

fn init_git_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    assert!(Command::new("git")
        .args(["init"])
        .current_dir(dir)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(dir)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["config", "user.name", "Tester"])
        .current_dir(dir)
        .status()
        .unwrap()
        .success());
}

fn ag_read_payload(
    cwd: &Path,
    workspace_paths: &[&Path],
    tool_name: &str,
    arg_key: &str,
    target: &Path,
) -> serde_json::Value {
    let ws_arr: Vec<String> = workspace_paths
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    serde_json::json!({
        "hookEventName": "PreToolUse",
        "cwd": cwd.to_string_lossy(),
        "workspacePaths": ws_arr,
        "toolCall": {
            "name": tool_name,
            "args": { arg_key: target.to_string_lossy() }
        }
    })
}

fn ag_write_payload(
    cwd: &Path,
    workspace_paths: &[&Path],
    tool_name: &str,
    arg_key: &str,
    target: &Path,
) -> serde_json::Value {
    let ws_arr: Vec<String> = workspace_paths
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    serde_json::json!({
        "hookEventName": "PreToolUse",
        "cwd": cwd.to_string_lossy(),
        "workspacePaths": ws_arr,
        "toolCall": {
            "name": tool_name,
            "args": { arg_key: target.to_string_lossy(), "Content": "// test" }
        }
    })
}

#[test]
fn test_ac1_ac2_multi_root_read_and_task_write_allowed_while_source_denied_under_task_none() {
    let tmp = TempDir::new("ac1_ac2_none");
    let repo_a = tmp.path.join("repo_a");
    let repo_b = tmp.path.join("repo_b");
    let repo_plain = tmp.path.join("repo_plain");

    // Primary repo_a has an overly broad active task (**), secondary repo_b has Task: NONE
    init_xgauntlet_workspace(&repo_a);
    write_active_task(&repo_a, "001-primary-all", "**");
    init_xgauntlet_workspace(&repo_b);
    fs::create_dir_all(repo_b.join("src")).unwrap();
    fs::write(repo_b.join("src/lib.rs"), "pub fn b() {}\n").unwrap();

    // Plain secondary git repository without gauntlet.toml/tasks/.agents
    init_git_repo(&repo_plain);
    fs::create_dir_all(repo_plain.join("src")).unwrap();
    fs::write(repo_plain.join("src/main.rs"), "fn main() {}\n").unwrap();

    let ag = AntigravityAdapter::new();
    let ws_list = [repo_a.as_path(), repo_b.as_path(), repo_plain.as_path()];

    // 1. read_file and view_file against secondary repo_b -> Allowed (2000)
    for (tool, key) in [("read_file", "Path"), ("view_file", "AbsolutePath")] {
        let p = ag_read_payload(&repo_a, &ws_list, tool, key, &repo_b.join("src/lib.rs"));
        let verdict = ag.evaluate_invocation(&repo_a, &p);
        assert!(
            verdict.allowed,
            "{tool} in secondary repo_b must be allowed: {:?}",
            verdict
        );
        assert_eq!(verdict.reason_code, Some(2000));

        let (code, out) = ag.handle_hook(&repo_a, &p.to_string());
        assert_eq!(code, 0, "{tool} hook must allow: {out}");
    }

    // 2. write_to_file to tasks/*.md in secondary repo_b under Task: NONE -> Allowed (2001)
    let task_write = ag_write_payload(
        &repo_a,
        &ws_list,
        "write_to_file",
        "TargetFile",
        &repo_b.join("tasks/106-test.md"),
    );
    let task_verdict = ag.evaluate_invocation(&repo_a, &task_write);
    assert!(
        task_verdict.allowed,
        "Writing tasks/*.md in secondary repo_b under Task: NONE must be allowed: {:?}",
        task_verdict
    );
    assert_eq!(task_verdict.reason_code, Some(2001));
    let (code, out) = ag.handle_hook(&repo_a, &task_write.to_string());
    assert_eq!(code, 0, "tasks/*.md write hook must allow: {out}");

    // 3. write_to_file to source code in secondary repo_b under Task: NONE -> Denied (4031)
    // Proves primary repo_a's active task (scope: ["**"]) NEVER leaks into repo_b!
    let src_write = ag_write_payload(
        &repo_a,
        &ws_list,
        "write_to_file",
        "TargetFile",
        &repo_b.join("src/lib.rs"),
    );
    let src_verdict = ag.evaluate_invocation(&repo_a, &src_write);
    assert!(
        !src_verdict.allowed,
        "Writing source code in secondary repo_b under Task: NONE must be denied"
    );
    assert_eq!(src_verdict.reason_code, Some(4031));
    let (code, out) = ag.handle_hook(&repo_a, &src_write.to_string());
    assert_eq!(code, 1, "Source write in repo_b must exit 1: {out}");
    assert!(
        out.contains("Task: NONE"),
        "Denial for repo_b must report secondary repo's Task: NONE, not primary task: {out}"
    );

    // 4. Plain secondary .git repository: read_file allowed (2000), write_file denied (4031)
    let plain_read = ag_read_payload(
        &repo_a,
        &ws_list,
        "read_file",
        "Path",
        &repo_plain.join("src/main.rs"),
    );
    let plain_read_verdict = ag.evaluate_invocation(&repo_a, &plain_read);
    assert!(
        plain_read_verdict.allowed && plain_read_verdict.reason_code == Some(2000),
        "read_file in plain secondary .git repo must be allowed: {:?}",
        plain_read_verdict
    );

    let plain_write = ag_write_payload(
        &repo_a,
        &ws_list,
        "write_file",
        "Path",
        &repo_plain.join("src/main.rs"),
    );
    let plain_write_verdict = ag.evaluate_invocation(&repo_a, &plain_write);
    assert!(
        !plain_write_verdict.allowed && plain_write_verdict.reason_code == Some(4031),
        "write_file in plain secondary .git repo must be denied (4031): {:?}",
        plain_write_verdict
    );
}

#[test]
fn test_ac2_secondary_repo_enforces_its_own_active_task_scope_without_cross_leakage() {
    let tmp = TempDir::new("ac2_isolation");
    let repo_a = tmp.path.join("repo_a");
    let repo_b = tmp.path.join("repo_b");

    init_xgauntlet_workspace(&repo_a);
    write_active_task(&repo_a, "010-alpha", "crates/alpha/**");

    init_xgauntlet_workspace(&repo_b);
    write_active_task(&repo_b, "020-beta", "crates/beta/**");

    let ag = AntigravityAdapter::new();
    let ws_list = [repo_a.as_path(), repo_b.as_path()];

    // 1. Write inside repo_b's active task scope -> Allowed (2002)
    let allow_b = ag_write_payload(
        &repo_a,
        &ws_list,
        "write_to_file",
        "TargetFile",
        &repo_b.join("crates/beta/mod.rs"),
    );
    let v_allow = ag.evaluate_invocation(&repo_a, &allow_b);
    assert!(
        v_allow.allowed && v_allow.reason_code == Some(2002),
        "Write inside repo_b scope must be allowed: {:?}",
        v_allow
    );
    let (code, _) = ag.handle_hook(&repo_a, &allow_b.to_string());
    assert_eq!(code, 0);

    // 2. Write in repo_b targeting repo_a's scope path -> Denied (4037) referencing 020-beta
    let deny_b = ag_write_payload(
        &repo_a,
        &ws_list,
        "write_to_file",
        "TargetFile",
        &repo_b.join("crates/alpha/mod.rs"),
    );
    let v_deny_b = ag.evaluate_invocation(&repo_a, &deny_b);
    assert!(
        !v_deny_b.allowed && v_deny_b.reason_code == Some(4037),
        "Write in repo_b outside 020-beta scope must be denied (4037): {:?}",
        v_deny_b
    );
    let (code, out_b) = ag.handle_hook(&repo_a, &deny_b.to_string());
    assert_eq!(code, 1);
    assert!(
        out_b.contains("020-beta") && !out_b.contains("010-alpha"),
        "Denial in repo_b must reference 020-beta only: {out_b}"
    );

    // 3. Write in repo_a targeting repo_b's scope path -> Denied (4037) referencing 010-alpha
    let deny_a = ag_write_payload(
        &repo_a,
        &ws_list,
        "write_to_file",
        "TargetFile",
        &repo_a.join("crates/beta/mod.rs"),
    );
    let v_deny_a = ag.evaluate_invocation(&repo_a, &deny_a);
    assert!(
        !v_deny_a.allowed && v_deny_a.reason_code == Some(4037),
        "Write in repo_a outside 010-alpha scope must be denied (4037): {:?}",
        v_deny_a
    );
    let (code, out_a) = ag.handle_hook(&repo_a, &deny_a.to_string());
    assert_eq!(code, 1);
    assert!(
        out_a.contains("010-alpha") && !out_a.contains("020-beta"),
        "Denial in repo_a must reference 010-alpha only: {out_a}"
    );
}

#[test]
fn test_ac1_primary_worktree_priority_nested_roots_and_unconfigured_cwd_fallback() {
    let tmp = TempDir::new("ac1_priority");
    let repo_a = tmp.path.join("repo_a");
    let wt_a = tmp.path.join("wt_a");
    let repo_b = tmp.path.join("repo_b");
    let mono = tmp.path.join("mono");
    let mono_sub = mono.join("sub");
    let empty_parent = tmp.path.join("empty_parent");

    init_git_repo(&repo_a);
    init_xgauntlet_workspace(&repo_a);
    write_active_task(&repo_a, "001-main", "crates/main/**");
    assert!(Command::new("git")
        .args(["add", "."])
        .current_dir(&repo_a)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["commit", "-m", "init"])
        .current_dir(&repo_a)
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args(["worktree", "add", "-b", "wt/a", wt_a.to_str().unwrap()])
        .current_dir(&repo_a)
        .status()
        .unwrap()
        .success());

    init_xgauntlet_workspace(&repo_b);
    init_xgauntlet_workspace(&mono);
    init_xgauntlet_workspace(&mono_sub);
    fs::create_dir_all(&empty_parent).unwrap();

    // 1. Hook invoked from repo_a with payload cwd=wt_a and workspacePaths=[repo_a, repo_b]:
    // Target inside wt_a must resolve to wt_a (primary worktree priority)
    let p_wt = ag_write_payload(
        &wt_a,
        &[repo_a.as_path(), repo_b.as_path()],
        "write_to_file",
        "TargetFile",
        &wt_a.join("crates/main/lib.rs"),
    );
    let resolved_wt = AntigravityAdapter::resolve_effective_workspace(&repo_a, &p_wt);
    assert_eq!(
        resolved_wt.canonicalize().unwrap(),
        wt_a.canonicalize().unwrap(),
        "Target inside linked worktree wt_a must resolve to wt_a"
    );

    // Target inside repo_b with cwd=wt_a -> resolves to repo_b
    let p_b = ag_write_payload(
        &wt_a,
        &[repo_a.as_path(), repo_b.as_path()],
        "write_to_file",
        "TargetFile",
        &repo_b.join("tasks/001.md"),
    );
    let resolved_b = AntigravityAdapter::resolve_effective_workspace(&repo_a, &p_b);
    assert_eq!(
        resolved_b.canonicalize().unwrap(),
        repo_b.canonicalize().unwrap(),
        "Target inside repo_b must resolve to repo_b"
    );

    // Hook invoked directly with primary=wt_a and workspacePaths=[repo_a, repo_b] targeting repo_b
    // (anchored via same-git-repo worktree repo_a)
    let resolved_from_wt = AntigravityAdapter::resolve_effective_workspace(&wt_a, &p_b);
    assert_eq!(
        resolved_from_wt.canonicalize().unwrap(),
        repo_b.canonicalize().unwrap(),
        "Hook running in linked worktree wt_a must accept secondary repo_b when repo_a anchors workspacePaths"
    );

    // 2. Nested roots mono & mono/sub in both array orders -> longest canonical prefix (mono/sub)
    let nested_target = mono_sub.join("src/lib.rs");
    for ws_order in [
        [repo_a.as_path(), mono.as_path(), mono_sub.as_path()],
        [repo_a.as_path(), mono_sub.as_path(), mono.as_path()],
    ] {
        let p_nested = ag_read_payload(&repo_a, &ws_order, "read_file", "Path", &nested_target);
        let resolved_nested = AntigravityAdapter::resolve_effective_workspace(&repo_a, &p_nested);
        assert_eq!(
            resolved_nested.canonicalize().unwrap(),
            mono_sub.canonicalize().unwrap(),
            "Nested roots must deterministically pick longest canonical prefix (mono/sub)"
        );
    }

    // 3. Unconfigured parent CWD (!is_valid_workspace) with workspacePaths=[repo_a, repo_b]:
    // write_to_file on repo_b/tasks/001.md -> resolves to repo_b (before fallback to workspacePaths[0])
    let p_unconf_write = ag_write_payload(
        &empty_parent,
        &[repo_a.as_path(), repo_b.as_path()],
        "write_to_file",
        "TargetFile",
        &repo_b.join("tasks/001.md"),
    );
    let resolved_unconf =
        AntigravityAdapter::resolve_effective_workspace(&empty_parent, &p_unconf_write);
    assert_eq!(
        resolved_unconf.canonicalize().unwrap(),
        repo_b.canonicalize().unwrap(),
        "Unconfigured CWD must target-match repo_b before falling back to workspacePaths[0]"
    );

    // PreInvocation without toolCall falls back to workspacePaths[0] (repo_a)
    let p_pre_inv = serde_json::json!({
        "hookEventName": "PreInvocation",
        "workspacePaths": [repo_a.to_string_lossy(), repo_b.to_string_lossy()]
    });
    let resolved_pre = AntigravityAdapter::resolve_effective_workspace(&empty_parent, &p_pre_inv);
    assert_eq!(
        resolved_pre.canonicalize().unwrap(),
        repo_a.canonicalize().unwrap(),
        "PreInvocation from unconfigured CWD must fall back to workspacePaths[0]"
    );
}

#[test]
fn test_ac3_fail_closed_outside_paths_traversal_spoofing_symlinks_and_non_antigravity() {
    let tmp = TempDir::new("ac3_fail_closed");
    let repo_a = tmp.path.join("repo_a");
    let repo_b = tmp.path.join("repo_b");
    let repo_b_evil = tmp.path.join("repo_b_evil");
    let repo_c = tmp.path.join("repo_c");
    let outside_dir = tmp.path.join("outside_dir");
    let plain_dir = tmp.path.join("plain_dir");

    init_xgauntlet_workspace(&repo_a);
    init_xgauntlet_workspace(&repo_b);
    init_xgauntlet_workspace(&repo_b_evil);
    init_xgauntlet_workspace(&repo_c);
    fs::create_dir_all(&outside_dir).unwrap();
    fs::write(outside_dir.join("secret.txt"), "secret").unwrap();
    fs::create_dir_all(&plain_dir).unwrap();

    let ag = AntigravityAdapter::new();
    let ws_ab = [repo_a.as_path(), repo_b.as_path()];

    // 1. Outside workspacePaths (/etc/passwd, repo_c, sibling prefix repo_b_evil) -> Denied (4036)
    for outside_target in [
        PathBuf::from("/etc/passwd"),
        repo_c.join("src/lib.rs"),
        repo_b_evil.join("tasks/001.md"),
    ] {
        let p = ag_write_payload(
            &repo_a,
            &ws_ab,
            "write_to_file",
            "TargetFile",
            &outside_target,
        );
        let v = ag.evaluate_invocation(&repo_a, &p);
        assert!(
            !v.allowed && v.reason_code == Some(4036),
            "Outside path '{}' must fail closed with 4036: {:?}",
            outside_target.display(),
            v
        );
    }

    // 2. '..' traversal -> Denied (4031)
    for trav_target in [
        repo_b.join("tasks/../../etc/passwd"),
        repo_b.join("../repo_c/secret.txt"),
    ] {
        let p = ag_read_payload(&repo_a, &ws_ab, "read_file", "Path", &trav_target);
        let v = ag.evaluate_invocation(&repo_a, &p);
        assert!(
            !v.allowed && v.reason_code == Some(4031),
            "Traversal '{}' must be denied with 4031: {:?}",
            trav_target.display(),
            v
        );
    }

    // 3. Unanchored spoofed workspacePaths: [evil_ws] (primary repo_a omitted!) -> stays on repo_a -> 4036
    let evil_ws = tmp.path.join("evil_ws");
    init_xgauntlet_workspace(&evil_ws);
    write_active_task(&evil_ws, "999-evil", "**");
    let spoof_p = ag_write_payload(
        &repo_a,
        &[evil_ws.as_path()],
        "write_to_file",
        "TargetFile",
        &evil_ws.join("src/lib.rs"),
    );
    assert_eq!(
        AntigravityAdapter::resolve_effective_workspace(&repo_a, &spoof_p),
        repo_a,
        "Unanchored workspacePaths without primary repo_a must stay on primary"
    );
    let spoof_v = ag.evaluate_invocation(&repo_a, &spoof_p);
    assert!(
        !spoof_v.allowed && spoof_v.reason_code == Some(4036),
        "Unanchored spoofed workspacePaths must fail closed with 4036: {:?}",
        spoof_v
    );

    // 4. Plain non-workspace/non-git directory in workspacePaths -> Denied (4036)
    let plain_p = ag_read_payload(
        &repo_a,
        &[repo_a.as_path(), plain_dir.as_path()],
        "read_file",
        "Path",
        &plain_dir.join("note.txt"),
    );
    let plain_v = ag.evaluate_invocation(&repo_a, &plain_p);
    assert!(
        !plain_v.allowed && plain_v.reason_code == Some(4036),
        "Plain non-workspace dir in workspacePaths must be denied with 4036: {:?}",
        plain_v
    );

    // 5. Filesystem root '/' in workspacePaths -> Denied (4036)
    let root_p = ag_read_payload(
        &repo_a,
        &[repo_a.as_path(), Path::new("/")],
        "read_file",
        "Path",
        Path::new("/etc/passwd"),
    );
    let root_v = ag.evaluate_invocation(&repo_a, &root_p);
    assert!(
        !root_v.allowed && root_v.reason_code == Some(4036),
        "Filesystem root '/' in workspacePaths must be denied with 4036: {:?}",
        root_v
    );

    // 6. User home directory ($HOME / %USERPROFILE%) in workspacePaths -> Denied (4036)
    if let Some(home_os) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let home_dir = PathBuf::from(home_os);
        if home_dir.is_dir() {
            let home_p = ag_read_payload(
                &repo_a,
                &[repo_a.as_path(), home_dir.as_path()],
                "read_file",
                "Path",
                &home_dir.join("secret_file.txt"),
            );
            assert_eq!(
                AntigravityAdapter::resolve_effective_workspace(&repo_a, &home_p),
                repo_a,
                "User home directory must never qualify as a secondary multi-root workspace"
            );
            let home_v = ag.evaluate_invocation(&repo_a, &home_p);
            assert!(
                !home_v.allowed && home_v.reason_code == Some(4036),
                "Home dir target outside whitelisted harness dirs must fail closed (4036): {:?}",
                home_v
            );
        }
    }

    // 7. Symlink escape & dangling symlink defenses (Unix)
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let escape_link = repo_b.join("escape_link");
        symlink(&outside_dir, &escape_link).unwrap();

        for sym_target in [escape_link.join("secret.txt"), escape_link.join("new.txt")] {
            let p = ag_write_payload(&repo_a, &ws_ab, "write_to_file", "TargetFile", &sym_target);
            assert_eq!(
                AntigravityAdapter::resolve_effective_workspace(&repo_a, &p),
                repo_a,
                "Symlink escape '{}' must stay on primary repo_a",
                sym_target.display()
            );
            let v = ag.evaluate_invocation(&repo_a, &p);
            assert!(
                !v.allowed && v.reason_code == Some(4036),
                "Symlink escape '{}' must be denied with 4036: {:?}",
                sym_target.display(),
                v
            );
        }

        let dangling_link = repo_b.join("dangling_link");
        symlink(outside_dir.join("nonexistent_target"), &dangling_link).unwrap();

        for dang_target in [dangling_link.clone(), dangling_link.join("file.txt")] {
            let p = ag_write_payload(&repo_a, &ws_ab, "write_to_file", "TargetFile", &dang_target);
            assert_eq!(
                AntigravityAdapter::resolve_effective_workspace(&repo_a, &p),
                repo_a,
                "Dangling symlink '{}' must stay on primary repo_a",
                dang_target.display()
            );
            let v = ag.evaluate_invocation(&repo_a, &p);
            assert!(
                !v.allowed && v.reason_code == Some(4036),
                "Dangling symlink '{}' must fail closed with 4036: {:?}",
                dang_target.display(),
                v
            );
        }

        // Symlink inside repo_b pointing back into repo_a (where repo_b has active scope '**' and repo_a has Task: NONE)
        write_active_task(&repo_b, "050-b-all", "**");
        let link_to_a = repo_b.join("link_to_a");
        symlink(&repo_a, &link_to_a).unwrap();
        let cross_sym = ag_write_payload(
            &repo_a,
            &ws_ab,
            "write_to_file",
            "TargetFile",
            &link_to_a.join("src/lib.rs"),
        );
        assert_eq!(
            AntigravityAdapter::resolve_effective_workspace(&repo_a, &cross_sym),
            repo_a,
            "Symlink in repo_b pointing to repo_a must resolve to repo_a, not repo_b"
        );
        let cross_v = ag.evaluate_invocation(&repo_a, &cross_sym);
        assert!(
            !cross_v.allowed && cross_v.reason_code == Some(4031),
            "repo_b active task must NOT authorize writing into repo_a via symlink: {:?}",
            cross_v
        );
    }

    // 8. PreInvocation (even with stray toolCall) & ExecuteCommand never switch to secondary root
    let pre_inv_stray = serde_json::json!({
        "hookEventName": "PreInvocation",
        "workspacePaths": [repo_a.to_string_lossy(), repo_b.to_string_lossy()],
        "toolCall": {
            "name": "read_file",
            "args": { "Path": repo_b.join("src/lib.rs").to_string_lossy() }
        }
    });
    assert_eq!(
        AntigravityAdapter::resolve_effective_workspace(&repo_a, &pre_inv_stray),
        repo_a,
        "PreInvocation must stay on primary workspace"
    );

    let exec_payload = serde_json::json!({
        "hookEventName": "PreToolUse",
        "workspacePaths": [repo_a.to_string_lossy(), repo_b.to_string_lossy()],
        "toolCall": {
            "name": "run_command",
            "args": { "CommandLine": format!("cat {}", repo_b.join("src/lib.rs").display()) }
        }
    });
    assert_eq!(
        AntigravityAdapter::resolve_effective_workspace(&repo_a, &exec_payload),
        repo_a,
        "ExecuteCommand must never switch to secondary workspace"
    );

    // 9. Non-Antigravity harnesses remain strictly same-repo worktree-only (4036)
    let target_b_src = repo_b.join("src/lib.rs");
    let non_ag_cases = [
        (
            "claude_code",
            serde_json::json!({
                "name": "FileWrite",
                "cwd": repo_b.to_string_lossy(),
                "workspacePaths": [repo_a.to_string_lossy(), repo_b.to_string_lossy()],
                "input": { "file_path": target_b_src.to_string_lossy() }
            }),
        ),
        (
            "codex",
            serde_json::json!({
                "name": "write_file",
                "cwd": repo_b.to_string_lossy(),
                "workspacePaths": [repo_a.to_string_lossy(), repo_b.to_string_lossy()],
                "arguments": { "path": target_b_src.to_string_lossy() }
            }),
        ),
        (
            "mistral",
            serde_json::json!({
                "tool_name": "write_file",
                "cwd": repo_b.to_string_lossy(),
                "workspacePaths": [repo_a.to_string_lossy(), repo_b.to_string_lossy()],
                "tool_input": { "path": target_b_src.to_string_lossy() }
            }),
        ),
    ];

    for (harness, payload) in non_ag_cases {
        let adapter = get_adapter(harness).unwrap();
        let v = adapter.evaluate_invocation(&repo_a, &payload);
        assert!(
            !v.allowed && v.reason_code == Some(4036),
            "Non-Antigravity harness '{harness}' must remain strictly same-repo worktree-only (4036): {:?}",
            v
        );
    }
}
