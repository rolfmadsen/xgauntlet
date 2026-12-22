//! Acceptance tests for Task 116:
//! Session Saturation Visibility, Accurate Telemetry, Cockpit Freshness & Mid-Task Handoff.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xgauntlet_core::features::adapters::antigravity::hud::format_ephemeral_telemetry;
use xgauntlet_core::features::adapters::antigravity::telemetry::prepare_pre_invocation_payload_with_cache_dir;
use xgauntlet_core::features::checkpoint::SessionHandoff;
use xgauntlet_core::features::evidence::{
    compute_workspace_manifest, save_verification_report, CheckStatus, CheckSummary, VcsMetadata,
    VerificationReport, VerificationVerdict,
};
use xgauntlet_core::features::tasks::cockpit::{
    collect_git_details, evaluate_scope_hygiene, evaluate_verification_summary,
    VerificationFreshness,
};
use xgauntlet_core::features::tasks::inspect_task_telemetry;
use xgauntlet_core::features::telemetry::{
    record_session_from_hook_payload, SessionHealth, SessionHealthStatus,
};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "xgauntlet_t116_{label}_{}_{}",
            std::process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self { path: dir }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn git_ok(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git must spawn");
    assert!(
        out.status.success(),
        "git {:?} failed in {:?}: {}",
        args,
        dir,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn init_git_repo(dir: &Path) {
    git_ok(dir, &["init", "-b", "main"]);
    git_ok(dir, &["config", "user.email", "test@example.com"]);
    git_ok(dir, &["config", "user.name", "Tester"]);
}

fn write_task(ws: &Path, id: &str, status: &str, scope: &[&str], ac_lines: &[&str]) {
    let tasks_dir = ws.join("tasks");
    fs::create_dir_all(&tasks_dir).unwrap();
    let scope_yaml = if scope.is_empty() {
        String::new()
    } else {
        let items: String = scope.iter().map(|s| format!("  - \"{s}\"\n")).collect();
        format!("scope:\n{items}")
    };
    let ac_body: String = ac_lines.iter().map(|l| format!("{l}\n")).collect();
    let status_upper = status.to_ascii_uppercase();
    let content = format!(
        "---\n\
         type: Task Package\n\
         title: \"Task {id}\"\n\
         description: \"Task 116 acceptance test\"\n\
         status: {status}\n\
         intent: enhancement\n\
         generated: {{ by: process:test, at: \"2026-12-22T09:00:00Z\" }}\n\
         tags: [telemetry, handoff]\n\
         {scope_yaml}\
         ---\n\n\
         # Task {id}\n\n\
         **Status**: `{status_upper}`\n\
         **Intent**: `🔄 ENHANCEMENT`\n\n\
         ## 🎯 Formål\nTest Task 116.\n\n\
         ## 📋 Acceptance Criteria\n{ac_body}\n\
         ## 🚫 Must NOT\n- Never spam user markdown.\n"
    );
    fs::write(tasks_dir.join(format!("{id}.md")), content).unwrap();
}

fn write_transcript(
    path: &Path,
    user_turns: usize,
    model_steps: usize,
    last_input_tokens: u64,
    last_cache_read_tokens: u64,
) {
    let mut lines = Vec::new();
    for i in 0..user_turns {
        lines.push(
            serde_json::json!({
                "step_index": i,
                "source": "USER_EXPLICIT",
                "type": "USER_INPUT",
                "content": format!("User prompt {i}")
            })
            .to_string(),
        );
    }
    for i in 0..model_steps {
        let is_last = i + 1 == model_steps;
        let in_tok = if is_last { last_input_tokens } else { 2_000 };
        let cache_tok = if is_last {
            last_cache_read_tokens
        } else {
            10_000
        };
        lines.push(
            serde_json::json!({
                "step_index": user_turns + i * 2,
                "source": "MODEL",
                "type": "PLANNER_RESPONSE",
                "input_tokens": in_tok,
                "cache_read_tokens": cache_tok,
                "output_tokens": 250,
                "thinking": "Analyzing step",
                "tool_calls": [{"name": "read_file", "args": {"Path": "/tmp/demo.rs"}}]
            })
            .to_string(),
        );
        lines.push(
            serde_json::json!({
                "step_index": user_turns + i * 2 + 1,
                "source": "MODEL",
                "type": "GENERIC",
                "content": "tool output line"
            })
            .to_string(),
        );
    }
    fs::write(path, lines.join("\n") + "\n").unwrap();
}

#[test]
fn test_ac1_transcript_counts_user_turns_and_reads_exact_context_tokens_and_critical() {
    let temp = TempDir::new("ac1_transcript");
    let ws = temp.path();

    // High-context transcript: 2 user inputs, 35 model steps, latest context = 315k -> Critical
    let critical_transcript = ws.join("transcript_critical.jsonl");
    write_transcript(&critical_transcript, 2, 35, 25_000, 290_000);
    let payload_crit = serde_json::json!({
        "conversationId": "conv-t116-crit",
        "transcriptPath": critical_transcript.to_string_lossy()
    });
    let health_crit = record_session_from_hook_payload(
        ws,
        "116-demo",
        Some(&payload_crit),
        &payload_crit.to_string(),
    )
    .expect("record critical transcript");
    assert_eq!(
        health_crit.turns_count, 2,
        "Must count USER_INPUT turns (2), not PLANNER_RESPONSE/tool steps"
    );
    assert_eq!(
        health_crit.estimated_tokens, 315_000,
        "Must read latest prompt context (input_tokens + cache_read_tokens)"
    );
    assert_eq!(health_crit.status, SessionHealthStatus::Critical);
    assert_eq!(health_crit.status.as_str(), "Critical");
    assert_eq!(health_crit.status.badge(), "🚨 Critical");
    assert!(
        health_crit.format_hud_summary().contains("🚨 Critical"),
        "HUD summary must include Critical badge, got: {}",
        health_crit.format_hud_summary()
    );

    // Low-context transcript with many tool steps: 2 user inputs, 30 model steps, latest context = 45k -> Optimal
    let optimal_transcript = ws.join("transcript_optimal.jsonl");
    write_transcript(&optimal_transcript, 2, 30, 5_000, 40_000);
    let payload_opt = serde_json::json!({
        "conversationId": "conv-t116-opt",
        "transcriptPath": optimal_transcript.to_string_lossy()
    });
    let health_opt = record_session_from_hook_payload(
        ws,
        "116-demo",
        Some(&payload_opt),
        &payload_opt.to_string(),
    )
    .expect("record optimal transcript");
    assert_eq!(health_opt.turns_count, 2);
    assert_eq!(health_opt.estimated_tokens, 45_000);
    assert_eq!(
        health_opt.status,
        SessionHealthStatus::Optimal,
        "30 tool steps at 45k context must stay Optimal instead of triggering alert fatigue"
    );
}

#[test]
fn test_ac2_pre_invocation_emits_one_shot_user_markdown_on_saturation_and_critical_escalation() {
    let temp = TempDir::new("ac2_escalation");
    let ws = temp.path().join("repo");
    let cache_dir = temp.path().join("cache");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&cache_dir).unwrap();
    init_git_repo(&ws);
    write_task(
        &ws,
        "116-demo",
        "active",
        &["crates/telemetry/**"],
        &["- [ ] AC1"],
    );
    git_ok(&ws, &["add", "."]);
    git_ok(&ws, &["commit", "-m", "task(116): init"]);

    let transcript = temp.path().join("transcript.jsonl");
    let send_hook = |inv: u64| {
        let req = serde_json::json!({
            "hookEventName": "PreInvocation",
            "conversationId": "conv-t116-esc",
            "invocationNum": inv,
            "transcriptPath": transcript.to_string_lossy(),
            "cwd": ws.to_string_lossy()
        });
        prepare_pre_invocation_payload_with_cache_dir(
            &ws,
            None,
            Some(&req),
            &req.to_string(),
            &cache_dir,
        )
        .expect("prepare_pre_invocation_payload must succeed")
    };

    // 1. Optimal prompt -> full Start-HUD
    write_transcript(&transcript, 1, 2, 4_000, 16_000);
    let p1 = send_hook(1);
    let md1 = p1["injectSteps"][0]["systemMessage"]["metadata"]["user_markdown"]
        .as_str()
        .unwrap_or("");
    assert!(
        md1.contains("### 🛡️"),
        "Prompt 1 must emit Start-HUD, got: {p1}"
    );

    // 2. Optimal tool loop -> suppressed
    let p2 = send_hook(2);
    assert!(
        p2["injectSteps"][0]["systemMessage"]["metadata"]["user_markdown"].is_null(),
        "Optimal tool loop must suppress user_markdown, got: {p2}"
    );

    // 3. Tool loop crosses into Saturated (150k) -> ONE-SHOT escalation notice
    write_transcript(&transcript, 1, 8, 20_000, 130_000);
    let p3 = send_hook(3);
    let md3 = p3["injectSteps"][0]["systemMessage"]["metadata"]["user_markdown"]
        .as_str()
        .unwrap_or("");
    assert!(
        !md3.is_empty() && md3.contains("Saturated") && md3.contains("handoff"),
        "Tool loop crossing into Saturated must emit one-shot escalation notice, got: {p3}"
    );
    assert_eq!(
        md3.lines().count(),
        1,
        "Escalation notice must be a compact 1-line warning, got:\n{md3}"
    );

    // 4. Subsequent tool loop still Saturated (160k) -> suppressed (no spam)
    write_transcript(&transcript, 1, 9, 20_000, 140_000);
    let p4 = send_hook(4);
    assert!(
        p4["injectSteps"][0]["systemMessage"]["metadata"]["user_markdown"].is_null(),
        "Repeated Saturated tool loop must suppress user_markdown, got: {p4}"
    );

    // 5. Tool loop crosses into Critical (320k) -> ONE-SHOT escalation notice
    write_transcript(&transcript, 1, 12, 30_000, 290_000);
    let p5 = send_hook(5);
    let md5 = p5["injectSteps"][0]["systemMessage"]["metadata"]["user_markdown"]
        .as_str()
        .unwrap_or("");
    assert!(
        !md5.is_empty() && md5.contains("Critical") && md5.contains("handoff"),
        "Tool loop crossing into Critical must emit one-shot escalation notice, got: {p5}"
    );
    assert_eq!(
        md5.lines().count(),
        1,
        "Critical escalation notice must be a compact 1-line warning, got:\n{md5}"
    );

    // 6. Subsequent tool loop still Critical -> suppressed
    write_transcript(&transcript, 1, 13, 35_000, 300_000);
    let p6 = send_hook(6);
    assert!(
        p6["injectSteps"][0]["systemMessage"]["metadata"]["user_markdown"].is_null(),
        "Repeated Critical tool loop must suppress user_markdown, got: {p6}"
    );
}

#[test]
fn test_ac3_cockpit_freshness_respects_verified_task_digest_and_exempts_draft_tasks_from_oos() {
    let temp = TempDir::new("ac3_cockpit");
    let ws = temp.path();
    init_git_repo(ws);
    fs::create_dir_all(ws.join("crates/demo")).unwrap();
    fs::write(ws.join("crates/demo/lib.rs"), "pub fn ok() {}\n").unwrap();
    write_task(
        ws,
        "116-demo",
        "active",
        &["crates/demo/**"],
        &["- [ ] AC1"],
    );
    git_ok(ws, &["add", "."]);
    git_ok(ws, &["commit", "-m", "feat(116): base"]);

    // Mark AC1 checked in tasks/116-demo.md (working tree now has dirty task file)
    write_task(
        ws,
        "116-demo",
        "active",
        &["crates/demo/**"],
        &["- [x] AC1"],
    );
    let head_oid = git_ok(ws, &["rev-parse", "HEAD"]);
    let manifest = compute_workspace_manifest(ws, None).expect("compute manifest");

    let mut rep = VerificationReport::new_local("116-demo");
    rep.verdict = VerificationVerdict::Passed;
    rep.workspace_state.task_digest = manifest.task_digest.clone();
    rep.workspace_state.source_manifest_digest_pre = manifest.source_manifest_digest.clone();
    rep.workspace_state.source_manifest_digest_post = manifest.source_manifest_digest.clone();
    rep.workspace_state.vcs = Some(VcsMetadata {
        vcs_type: "git".to_string(),
        head: head_oid.clone(),
        commit: head_oid,
        is_dirty: true,
    });
    rep.checks = vec![CheckSummary {
        name: "unit".to_string(),
        status: CheckStatus::Passed,
        exit_code: 0,
        duration_seconds: 0.2,
        optional: false,
        passed: true,
        log_digest: "abc".to_string(),
    }];
    save_verification_report(ws, &rep).unwrap();

    // Dirty tasks/116-demo.md matches report.workspace_state.task_digest -> must be PASS!
    let (git, dirty_paths, _) = collect_git_details(ws);
    let summary = evaluate_verification_summary(ws, Some("116-demo"), &git, &dirty_paths);
    assert_eq!(
        summary.freshness,
        VerificationFreshness::Pass,
        "Dirty task file with matching task_digest must remain PASS, got: {summary:?}"
    );

    // Modifying task file AFTER report invalidates task_digest -> must flip to STALE!
    write_task(
        ws,
        "116-demo",
        "active",
        &["crates/demo/**"],
        &["- [x] AC1", "- [ ] AC2 added after verify"],
    );
    let (git2, dirty_paths2, _) = collect_git_details(ws);
    let summary_stale = evaluate_verification_summary(ws, Some("116-demo"), &git2, &dirty_paths2);
    assert_eq!(
        summary_stale.freshness,
        VerificationFreshness::Stale,
        "Task file modified after report must become STALE, got: {summary_stale:?}"
    );

    // Queued draft task in tasks/*.md must NOT trigger false OOS dirty warnings
    write_task(
        ws,
        "123-queued-draft",
        "draft",
        &["crates/**"],
        &["- [ ] Draft"],
    );
    let hygiene = evaluate_scope_hygiene(
        &["crates/demo/**".to_string()],
        &[],
        &["tasks/123-queued-draft.md".to_string()],
    );
    assert_eq!(
        hygiene.dirty_out_of_scope, 0,
        "tasks/*.md draft files must not count as OOS dirty, got: {hygiene:?}"
    );
}

#[test]
fn test_ac4_state_aware_handoff_and_governance_directives() {
    let temp = TempDir::new("ac4_handoff");
    let ws = temp.path();
    init_git_repo(ws);
    write_task(
        ws,
        "116-demo",
        "active",
        &["crates/telemetry/**"],
        &[
            "- [x] AC1 done",
            "- [ ] AC2 remaining item",
            "- [ ] AC3 remaining item",
        ],
    );
    git_ok(ws, &["add", "."]);
    git_ok(ws, &["commit", "-m", "task(116): active"]);

    // Mid-task handoff for active task
    let paused = SessionHandoff::generate(ws, "116-demo", Some("TDD Craftsman"))
        .expect("mid-task handoff must succeed");
    assert!(
        paused
            .formatted_card
            .contains("⏸️ SESSION PAUSE & HANDOFF • 116"),
        "Active task handoff must render PAUSE card, got:\n{}",
        paused.formatted_card
    );
    assert!(
        paused.formatted_card.contains("PAUSED"),
        "Active task handoff must say PAUSED, got:\n{}",
        paused.formatted_card
    );
    assert!(
        paused.formatted_card.contains("AC2 remaining item"),
        "Active task handoff must list remaining criteria, got:\n{}",
        paused.formatted_card
    );
    assert!(
        !paused.formatted_card.contains("TASK: DONE")
            && !paused.formatted_card.contains("FORSEGLET"),
        "Active task handoff must NOT claim TASK: DONE or FORSEGLET, got:\n{}",
        paused.formatted_card
    );

    // Done handoff when task status is done
    write_task(
        ws,
        "116-demo",
        "done",
        &["crates/telemetry/**"],
        &["- [x] AC1 done", "- [x] AC2 done"],
    );
    let done = SessionHandoff::generate(ws, "116-demo", None).expect("done handoff must succeed");
    assert!(
        done.formatted_card.contains("🏁 SESSION HANDOFF • 116"),
        "Done task handoff must render DONE card, got:\n{}",
        done.formatted_card
    );
    assert!(
        done.formatted_card.contains("TASK: DONE")
            && done.formatted_card.contains("git push origin main"),
        "Done task handoff must contain TASK: DONE and git push command, got:\n{}",
        done.formatted_card
    );
    assert!(
        done.formatted_card.to_lowercase().contains("manuelt")
            || done.formatted_card.to_lowercase().contains("bruger"),
        "Done handoff must mark git push as manual user-only command, got:\n{}",
        done.formatted_card
    );

    // Model telemetry directives for Saturated and Critical
    let mut telemetry = inspect_task_telemetry(ws, Some("116-demo")).expect("inspect task");
    telemetry.session_health = Some(SessionHealth::new(2, 100_000, 150_000));
    let sat_msg = format_ephemeral_telemetry(&telemetry);
    assert!(
        sat_msg.contains("Påbegynd IKKE næste task") && sat_msg.contains("handoff"),
        "Saturated telemetry must give clear task-boundary stop directive, got:\n{sat_msg}"
    );
    telemetry.session_health = Some(SessionHealth::new(2, 200_000, 320_000));
    let crit_msg = format_ephemeral_telemetry(&telemetry);
    assert!(
        crit_msg.contains("Critical") && crit_msg.contains("Påbegynd IKKE"),
        "Critical telemetry must give strict stop directive, got:\n{crit_msg}"
    );

    // Rules & skills updated with BypassSandbox, auto status: done, and handoff boundaries
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let agents_md = fs::read_to_string(repo_root.join(".agents/plugins/xgauntlet/rules/AGENTS.md"))
        .expect("read AGENTS.md");
    let tdd_md =
        fs::read_to_string(repo_root.join(".agents/plugins/xgauntlet/skills/tdd/SKILL.md"))
            .expect("read tdd SKILL.md");
    let spec_md =
        fs::read_to_string(repo_root.join(".agents/plugins/xgauntlet/skills/spec/SKILL.md"))
            .expect("read spec SKILL.md");

    for (label, content) in [
        ("AGENTS.md", &agents_md),
        ("tdd/SKILL.md", &tdd_md),
        ("spec/SKILL.md", &spec_md),
    ] {
        assert!(
            content.contains("BypassSandbox"),
            "{label} must document BypassSandbox: true for xgauntlet checkpoint"
        );
    }
    assert!(
        tdd_md.contains("status: done") && tdd_md.contains("400"),
        "tdd/SKILL.md must document automatic status: done in checkpoint --phase done and production_sloc <= 400"
    );
    assert!(
        agents_md.contains("Saturated") && agents_md.contains("Critical"),
        "AGENTS.md must document handoff boundaries for Saturated/Critical"
    );
}
