//! Acceptance tests for Task 104: Ergonomic read-only policy for subagents and Task: NONE
//! in Antigravity PreToolUse hook & WASM Policy Engine.
//!
//! Covers:
//! - AC1: Extended read-only allowlist under Task: NONE (with strict write-flag blocking)
//! - AC2: Composable pipelines (`|`) and chains (`&&`, `;`) with fail-closed validation
//! - AC3: Precise, actionable `Reason` + `Recovery` messages on stderr
//! - AC4: Tolerant subagent payload deserialization & diagnostics

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;
use xgauntlet_core::features::adapters::antigravity::AntigravityAdapter;
use xgauntlet_core::features::adapters::models::HarnessAdapter;
use xgauntlet_core::features::policy::{
    CapabilityRequest, DecisionVerdict, EnforcementContext, PolicyEvaluator, ToolActionType,
    WasmPolicyEngine,
};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempWorkspace {
    path: PathBuf,
}

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "xgauntlet_task104_{prefix}_{}_{count}_{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(path.join("src")).unwrap();
        fs::create_dir_all(path.join("tasks")).unwrap();
        fs::write(path.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
        fs::write(path.join("src/lib.rs"), "pub fn demo() {}\n").unwrap();
        let canon = path.canonicalize().unwrap_or(path);
        Self { path: canon }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_antigravity_cmd(ws: &Path, cmd: &str) -> (i32, String) {
    let adapter = AntigravityAdapter::new();
    let payload = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "conv-main-104",
        "cwd": ws.to_string_lossy(),
        "toolCall": {
            "id": "toolu_104",
            "name": "run_command",
            "args": {
                "CommandLine": cmd
            }
        }
    });
    adapter.handle_hook(ws, &payload.to_string())
}

fn eval_cmd_task_none(engine: &mut WasmPolicyEngine, cmd: &str) -> DecisionVerdict {
    let req = CapabilityRequest {
        action_type: ToolActionType::ExecuteCommand,
        raw_tool_name: "run_command".into(),
        target_resource: cmd.into(),
        payload_json: "{}".into(),
    };
    let ctx = EnforcementContext {
        workspace_id: "ws-104".into(),
        has_active_task: false,
        active_task_id: String::new(),
        read_only: false,
        ..Default::default()
    };
    engine.evaluate(&req, &ctx).unwrap().verdict
}

#[test]
fn test_ac1_extended_read_only_allowlist_under_task_none() {
    let ws = TempWorkspace::new("ac1_allowlist");
    let mut engine = WasmPolicyEngine::new().expect("WasmPolicyEngine should initialize");

    // End-to-end Antigravity PreToolUse hook smoke checks for key AC1 allow/deny commands
    for cmd in [
        "find src -name '*.rs' -type f",
        "wc -l Cargo.toml",
        "git ls-files src/",
        "xgauntlet --version",
    ] {
        let (code, output) = run_antigravity_cmd(ws.path(), cmd);
        assert_eq!(
            code, 0,
            "AC1 (hook): Read-only command '{cmd}' must be ALLOWED under Task: NONE, got exit {code}: {output}"
        );
        assert!(
            output.contains("\"decision\":\"allow\""),
            "AC1 (hook): Expected allow decision for '{cmd}', got: {output}"
        );
    }
    for cmd in ["find src -exec rm {} +", "sort -o out.txt Cargo.toml"] {
        let (code, output) = run_antigravity_cmd(ws.path(), cmd);
        assert_ne!(
            code, 0,
            "AC1 (hook): Unsafe command '{cmd}' must be DENIED under Task: NONE, got: {output}"
        );
        assert!(
            output.contains("\"decision\":\"deny\""),
            "AC1 (hook): Expected deny decision for '{cmd}', got: {output}"
        );
    }

    // Full AC1 matrix evaluated through the embedded WASM policy engine
    let allowed = [
        "ls -la",
        "grep -rn demo src/",
        "rg -n demo src/",
        "wc -l Cargo.toml",
        "wc -l -c Cargo.toml",
        "head -n 20 Cargo.toml",
        "tail -n 20 Cargo.toml",
        "stat Cargo.toml",
        "file Cargo.toml",
        "sort Cargo.toml",
        "uniq -c Cargo.toml",
        "cut -d= -f1 Cargo.toml",
        "tr a-z A-Z",
        "tree src/",
        "jq .name package.json",
        "find src -name '*.rs' -type f",
        "find . -maxdepth 2 -type d",
        "git status",
        "git status -sb",
        "git diff",
        "git diff --stat",
        "git log -n 5 --oneline",
        "git show HEAD --stat",
        "git ls-files src/",
        "git rev-parse --short HEAD",
        "git branch",
        "git branch --list",
        "git branch -a",
        "git branch --show-current",
        "xgauntlet --version",
        "xgauntlet -V",
        "xgauntlet status",
        "xgauntlet telemetry",
        "xgauntlet check-architecture",
        "xgauntlet check-spec",
        "xgauntlet check-release",
    ];

    for cmd in allowed {
        assert_eq!(
            eval_cmd_task_none(&mut engine, cmd),
            DecisionVerdict::Allow,
            "AC1: Read-only command '{cmd}' must be ALLOWED under Task: NONE"
        );
    }

    let denied = [
        // Mutating/executing find flags
        "find src -delete",
        "find src -exec rm {} +",
        "find src -execdir ls {} +",
        "find src -ok rm {} +",
        "find src -okdir ls {} +",
        "find src -fprint out.txt",
        "find src -fprint0 out.txt",
        "find src -fprintf out.txt %p",
        "find src -fls out.txt",
        // Write-flag evasions on otherwise read-only binaries
        "sort -o out.txt Cargo.toml",
        "sort --output=out.txt Cargo.toml",
        "sort --output out.txt Cargo.toml",
        "sort -ro out.txt Cargo.toml",
        "sort --compress-program=sh Cargo.toml",
        "tree -o out.txt src/",
        "tree --output=out.txt src/",
        "uniq Cargo.toml out.txt",
        "git diff --output=out.txt",
        "git diff --output out.txt",
        "git branch new-feature",
        "git branch -d old-branch",
        "git branch -D old-branch",
        "git branch -m old new",
        "sed -i 's/a/b/' Cargo.toml",
        // Mutating / scripting commands
        "rm Cargo.toml",
        "mv Cargo.toml Cargo.toml.bak",
        "cp Cargo.toml Cargo.toml.bak",
        "chmod +x src/lib.rs",
        "python3 -c \"print(1)\"",
        "node -e \"console.log(1)\"",
        "ruby -e \"puts 1\"",
        "perl -e \"print 1\"",
        "cargo build",
        "git commit -m \"test\"",
        "git push origin main",
        "git reset --hard",
    ];

    for cmd in denied {
        assert_eq!(
            eval_cmd_task_none(&mut engine, cmd),
            DecisionVerdict::Deny,
            "AC1/MustNOT: Mutating or unsafe command '{cmd}' must be DENIED under Task: NONE"
        );
    }
}

#[test]
fn test_ac2_composable_pipelines_and_chains_under_task_none() {
    let ws = TempWorkspace::new("ac2_composition");
    let mut engine = WasmPolicyEngine::new().expect("WasmPolicyEngine should initialize");

    // End-to-end Antigravity PreToolUse hook smoke checks for AC2
    let (code_ok, out_ok) = run_antigravity_cmd(
        ws.path(),
        "find src -name '*.rs' -type f | sort | head -n 20",
    );
    assert_eq!(
        code_ok, 0,
        "AC2 (hook): Piped read-only command must be ALLOWED: {out_ok}"
    );
    let (code_bad, out_bad) = run_antigravity_cmd(ws.path(), "git ls-files > out.txt");
    assert_ne!(
        code_bad, 0,
        "AC2 (hook): Redirection must be DENIED: {out_bad}"
    );

    let allowed = [
        "find src -name '*.rs' -type f | sort",
        "find src -name '*.rs' -type f | sort | head -n 20",
        "ls -la src && grep -n demo src/lib.rs",
        "wc -l -c Cargo.toml && grep -n name Cargo.toml",
        "ls src; find src -name '*.rs' -type f",
        "git ls-files src/ | wc -l",
        "git log --oneline | head -n 10 | sort | uniq -c",
    ];

    for cmd in allowed {
        assert_eq!(
            eval_cmd_task_none(&mut engine, cmd),
            DecisionVerdict::Allow,
            "AC2: Composed read-only command '{cmd}' must be ALLOWED under Task: NONE"
        );
    }

    let denied = [
        // Redirections & tee
        "git ls-files > out.txt",
        "ls >> out.txt",
        "ls 1> out.txt",
        "ls 2> err.txt",
        "ls &> all.txt",
        "find src | tee out.txt",
        // Command substitution
        "ls $(whoami)",
        "ls `whoami`",
        "echo \"$(cat /etc/passwd)\"",
        // Wrappers
        "find src | xargs wc -l",
        "env ls",
        "eval \"ls\"",
        "sh -c \"ls\"",
        "bash -c \"ls\"",
        // Mixed unsafe/mutating segments & unsupported operators
        "ls && rm Cargo.toml",
        "ls; rm Cargo.toml",
        "ls && python3 -c \"print(1)\"",
        "ls; find src -delete",
        "git status || echo fallback",
    ];

    for cmd in denied {
        assert_eq!(
            eval_cmd_task_none(&mut engine, cmd),
            DecisionVerdict::Deny,
            "AC2: Unsafe composed command '{cmd}' must be DENIED fail-closed under Task: NONE"
        );
    }
}

#[test]
fn test_ac3_actionable_reason_and_recovery_messages() {
    let ws = TempWorkspace::new("ac3_diagnostics");

    // 1. Blocked non-read-only command (`python3`) names exact command & allowed alternatives
    let (code_py, out_py) = run_antigravity_cmd(ws.path(), "python3 -c \"print(1)\"");
    assert_ne!(code_py, 0);
    assert!(
        out_py.contains("python3"),
        "AC3: Denial must identify rejected command 'python3': {out_py}"
    );
    assert!(
        out_py.contains("Task: NONE (Read-Only)"),
        "AC3: Denial reason must state Task: NONE (Read-Only): {out_py}"
    );
    assert!(
        out_py.contains("read_file") && out_py.contains("find") && out_py.contains("git status"),
        "AC3: Recovery must list allowed read-only alternatives: {out_py}"
    );
    assert!(
        !out_py.contains("CONTEXT.md"),
        "AC3: Task: NONE command denial must NOT point to generic CONTEXT.md scope: {out_py}"
    );
    assert!(
        !out_py.contains("remote push"),
        "AC3: Task: NONE command denial must NOT mention remote push: {out_py}"
    );

    // 2. Blocked mutating `find -delete` names `find` and does not mention remote push
    let (code_find, out_find) = run_antigravity_cmd(ws.path(), "find src -delete");
    assert_ne!(code_find, 0);
    assert!(
        out_find.contains("find"),
        "AC3: Denial for 'find -delete' must mention 'find': {out_find}"
    );
    assert!(
        !out_find.contains("remote push") && !out_find.contains("CONTEXT.md"),
        "AC3: Denial for 'find -delete' must give read-only recovery hint: {out_find}"
    );

    // 3. Newline injection gives concrete single-line recovery hint, NOT "remote push"
    let (code_nl, out_nl) = run_antigravity_cmd(ws.path(), "ls -la\npwd");
    assert_ne!(code_nl, 0);
    assert!(
        out_nl.contains("single-line command without embedded newlines"),
        "AC3: Newline injection recovery must advise single-line command: {out_nl}"
    );
    assert!(
        !out_nl.contains("remote push"),
        "AC3: Newline injection recovery must NOT mention remote push: {out_nl}"
    );

    // 4. Wrapper denial (`xargs`, `bash -c`) gives concrete wrapper recovery hint, NOT "remote push"
    for wrapper_cmd in ["find src | xargs wc -l", "bash -c \"ls\"", "env ls"] {
        let (code_w, out_w) = run_antigravity_cmd(ws.path(), wrapper_cmd);
        assert_ne!(code_w, 0);
        assert!(
            out_w.to_ascii_lowercase().contains("wrapper"),
            "AC3: Wrapper denial for '{wrapper_cmd}' must mention wrapper in Reason/Recovery: {out_w}"
        );
        assert!(
            !out_w.contains("remote push"),
            "AC3: Wrapper denial for '{wrapper_cmd}' must NOT mention remote push: {out_w}"
        );
    }

    // 5. Genuine `git push` still preserves ADR 0003 remote push recovery hint
    let (code_push, out_push) = run_antigravity_cmd(ws.path(), "git push origin main");
    assert_ne!(code_push, 0);
    assert!(
        out_push.contains("ADR 0003") && out_push.contains("remote push"),
        "AC3: Genuine 'git push' denial must keep ADR 0003 remote push recovery: {out_push}"
    );
}

#[test]
fn test_ac4_tolerant_subagent_payload_parsing_and_diagnostics() {
    let ws = TempWorkspace::new("ac4_subagent_payload");
    let adapter = AntigravityAdapter::new();

    // CamelCase optional subagent metadata (future-proof Antigravity protojson extension)
    let subagent_allow_payload = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "conv-sub-1",
        "parentConversationId": "conv-parent-0",
        "agentType": "research",
        "isSubagent": true,
        "cwd": ws.path().to_string_lossy(),
        "toolCall": {
            "id": "toolu_sub_allow",
            "name": "run_command",
            "args": {
                "CommandLine": "find src -name '*.rs' -type f | wc -l"
            }
        }
    });
    let (code_allow, out_allow) =
        adapter.handle_hook(ws.path(), &subagent_allow_payload.to_string());
    assert_eq!(
        code_allow, 0,
        "AC4: Research subagent read-only pipeline must be allowed: {out_allow}"
    );

    // Snake_case optional subagent metadata on denied command surfaces subagent identity cleanly
    let subagent_deny_payload = json!({
        "hookEventName": "PreToolUse",
        "conversation_id": "conv-sub-2",
        "parent_conversation_id": "conv-parent-0",
        "agent_type": "research",
        "is_subagent": true,
        "cwd": ws.path().to_string_lossy(),
        "toolCall": {
            "id": "toolu_sub_deny",
            "name": "run_command",
            "args": {
                "CommandLine": "python3 -c \"print(1)\""
            }
        }
    });
    let (code_deny, out_deny) = adapter.handle_hook(ws.path(), &subagent_deny_payload.to_string());
    assert_ne!(code_deny, 0);
    assert!(
        out_deny.contains("Subagent: research"),
        "AC4: Denial diagnostics should surface detected subagent identity when present: {out_deny}"
    );
    assert!(
        out_deny.contains("python3") && out_deny.contains("read_file"),
        "AC4: Subagent denial must still include exact rejected command and read-only alternatives: {out_deny}"
    );
}
