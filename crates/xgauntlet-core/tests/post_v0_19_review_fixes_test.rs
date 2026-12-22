//! Acceptance tests for Task 132: Read-Only Topology Policy, Provenance Order & Verify --layer Fix.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;
use xgauntlet_core::features::adapters::antigravity::AntigravityAdapter;
use xgauntlet_core::features::adapters::models::HarnessAdapter;
use xgauntlet_core::features::checkpoint::provenance::{
    merge_task_test_provenance, TestProvenanceEvidence, TestProvenanceStatus,
    MAX_REPORT_PROVENANCE_ENTRIES,
};
use xgauntlet_core::features::evidence::{save_verification_report, VerificationReport};
use xgauntlet_core::features::policy::{
    CapabilityRequest, DecisionVerdict, EnforcementContext, PolicyDecision, PolicyEvaluator,
    ToolActionType, WasmPolicyEngine,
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
            "xgauntlet_t132_{prefix}_{}_{count}_{nanos}",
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

fn eval_cmd_task_none(engine: &mut WasmPolicyEngine, cmd: &str) -> PolicyDecision {
    let req = CapabilityRequest {
        action_type: ToolActionType::ExecuteCommand,
        raw_tool_name: "run_command".into(),
        target_resource: cmd.into(),
        payload_json: "{}".into(),
    };
    let ctx = EnforcementContext {
        workspace_id: "ws-132".into(),
        has_active_task: false,
        active_task_id: String::new(),
        read_only: false,
        ..Default::default()
    };
    engine.evaluate(&req, &ctx).expect("WASM evaluation failed")
}

fn run_antigravity_cmd(ws: &Path, cmd: &str) -> (i32, String) {
    let adapter = AntigravityAdapter::new();
    let payload = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "conv-main-132",
        "cwd": ws.to_string_lossy(),
        "toolCall": {
            "id": "toolu_132",
            "name": "run_command",
            "args": {
                "CommandLine": cmd
            }
        }
    });
    adapter.handle_hook(ws, &payload.to_string())
}

#[test]
fn test_ac1_readonly_topology_policy_allowlist_denials_and_recovery_text() {
    let ws = TempWorkspace::new("ac1_topology_policy");
    let mut engine = WasmPolicyEngine::new().expect("WasmPolicyEngine should initialize");

    let allowed = [
        "xgauntlet topology outline src/lib.rs",
        "xgauntlet topology find evaluate",
        "xgauntlet topology blast-radius src/lib.rs",
        "xgauntlet topology path a b",
        "xgauntlet topology inspect",
        "xgauntlet topology ascii",
        "xgauntlet topology neighbors src/lib.rs",
        "xgauntlet topology --help",
        "npx xgauntlet topology outline src/lib.rs",
        "cargo run -p xgauntlet-cli -- topology find evaluate",
        "cargo run -p xgauntlet-cli -- topology blast-radius crates/xgauntlet-core/src/lib.rs --json",
        "xgauntlet topology outline src/lib.rs | head -n 20",
    ];
    for cmd in allowed {
        let dec = eval_cmd_task_none(&mut engine, cmd);
        assert_eq!(
            dec.verdict,
            DecisionVerdict::Allow,
            "AC1: Read-only topology command '{cmd}' must be ALLOWED under Task: NONE, got: {dec:?}"
        );
    }

    let denied_4033 = [
        "xgauntlet topology",
        "xgauntlet topology export --format mermaid",
        "xgauntlet topology open --no-browser",
        "xgauntlet topology scan",
        "xgauntlet topology outline src/lib.rs --out out.txt",
        "xgauntlet topology outline src/lib.rs --out=out.txt",
        "xgauntlet topology outline src/lib.rs -o out.txt",
        "xgauntlet topology find evaluate --save",
        "xgauntlet topology blast-radius src/lib.rs --write",
        "npx xgauntlet topology export",
        "cargo run -p xgauntlet-cli -- topology open",
        "xgauntlet topology outline src/lib.rs > out.txt",
        "xgauntlet topology outline \"$(whoami)\"",
    ];
    for cmd in denied_4033 {
        let dec = eval_cmd_task_none(&mut engine, cmd);
        assert_eq!(
            dec.verdict,
            DecisionVerdict::Deny,
            "AC1: Mutating/unsafe topology command '{cmd}' must be DENIED under Task: NONE"
        );
        assert_eq!(
            dec.reason_code, 4033,
            "AC1: Expected reason_code 4033 for '{cmd}', got: {dec:?}"
        );
    }

    let env_dec = eval_cmd_task_none(&mut engine, "env xgauntlet topology outline src/lib.rs");
    assert_eq!(env_dec.verdict, DecisionVerdict::Deny);
    assert_eq!(env_dec.reason_code, 4039);

    let export_dec = eval_cmd_task_none(&mut engine, "xgauntlet topology export --format mermaid");
    assert!(
        export_dec.reason.contains("topology")
            && export_dec.reason.contains("outline")
            && export_dec.reason.contains("find")
            && export_dec.reason.contains("blast-radius"),
        "AC1: Denial reason for topology export must mention topology and read-only subcommands: {}",
        export_dec.reason
    );

    // End-to-end Antigravity PreToolUse hook checks
    let (code_ok, out_ok) = run_antigravity_cmd(ws.path(), "xgauntlet topology outline src/lib.rs");
    assert_eq!(
        code_ok, 0,
        "AC1 (hook): Read-only topology outline must be allowed: {out_ok}"
    );
    assert!(out_ok.contains("\"decision\":\"allow\""));

    for denied_hook_cmd in ["xgauntlet topology export", "python3 -c \"print(1)\""] {
        let (code_d, out_d) = run_antigravity_cmd(ws.path(), denied_hook_cmd);
        assert_ne!(
            code_d, 0,
            "AC1 (hook): Command '{denied_hook_cmd}' must be denied: {out_d}"
        );
        assert!(
            out_d.contains("topology"),
            "AC1 (hook): Recovery text for '{denied_hook_cmd}' must mention read-only topology: {out_d}"
        );
    }
}

#[test]
fn test_ac2_merge_task_test_provenance_preserves_chronological_order_and_latest_evidence_md() {
    let mut existing = Vec::new();
    for i in 0..45 {
        existing.push(TestProvenanceEvidence {
            test_identifier: format!("test_old_{i:02}"),
            failure_output: format!("Initial RED failure {i}"),
            failure_digest: format!("{:064x}", i + 1),
            verified_at: "2026-12-22T10:00:00Z".to_string(),
            status: TestProvenanceStatus::RedCheckpointVerified,
            task_id: Some("132-fix".to_string()),
        });
    }

    let mut collected = Vec::new();
    for i in 0..10 {
        collected.push(TestProvenanceEvidence {
            test_identifier: format!("test_new_{i:02}"),
            failure_output: format!("New failure {i}"),
            failure_digest: format!("{:064x}", 100 + i),
            verified_at: "2026-12-22T15:00:00Z".to_string(),
            status: TestProvenanceStatus::RedCheckpointVerified,
            task_id: Some("132-fix".to_string()),
        });
    }
    let updated_digest = "f".repeat(64);
    collected.push(TestProvenanceEvidence {
        test_identifier: "test_old_00".to_string(),
        failure_output: "Updated inverse failure".to_string(),
        failure_digest: updated_digest.clone(),
        verified_at: "2026-12-22T16:00:00Z".to_string(),
        status: TestProvenanceStatus::InversePreflightVerified,
        task_id: Some("132-fix".to_string()),
    });

    let merged = merge_task_test_provenance("132-fix", "132-fix", Some(existing), collected, true)
        .expect("merged provenance must be Some");

    assert_eq!(
        merged.len(),
        MAX_REPORT_PROVENANCE_ENTRIES,
        "merged provenance must be capped at {MAX_REPORT_PROVENANCE_ENTRIES}"
    );
    for dropped in [
        "test_old_01",
        "test_old_02",
        "test_old_03",
        "test_old_04",
        "test_old_05",
    ] {
        assert!(
            merged.iter().all(|e| e.test_identifier != dropped),
            "oldest non-updated entry '{dropped}' must be dropped first"
        );
    }
    assert_eq!(
        merged[0].test_identifier, "test_old_06",
        "oldest retained entry must be test_old_06"
    );
    for i in 0..10 {
        let id = format!("test_new_{i:02}");
        assert!(
            merged.iter().any(|e| e.test_identifier == id),
            "new entry '{id}' must be retained"
        );
    }
    let old_00_count = merged
        .iter()
        .filter(|e| e.test_identifier == "test_old_00")
        .count();
    assert_eq!(
        old_00_count, 1,
        "updated duplicate test_old_00 must appear exactly once"
    );
    let last = merged.last().expect("merged must not be empty");
    assert_eq!(
        last.test_identifier, "test_old_00",
        "updated duplicate test_old_00 must move to newest (last) position"
    );
    assert_eq!(last.failure_digest, updated_digest);
    assert_eq!(last.status, TestProvenanceStatus::InversePreflightVerified);

    let ws = TempWorkspace::new("ac2_evidence_md");
    let mut report = VerificationReport::new_local("132-fix");
    report.test_provenance = Some(merged);
    save_verification_report(ws.path(), &report).expect("save_verification_report must succeed");

    let md = fs::read_to_string(ws.path().join("evidence.md")).expect("read evidence.md");
    for i in 0..10 {
        let needle = format!("`test_new_{i:02}`");
        assert!(
            md.contains(&needle),
            "evidence.md must include latest entry {needle}"
        );
    }
    assert!(
        md.contains("`test_old_00`"),
        "evidence.md must include updated latest entry `test_old_00`"
    );
    assert!(
        !md.contains("`test_old_06`"),
        "evidence.md must omit oldest retained entry `test_old_06` from latest-25 window"
    );
}
