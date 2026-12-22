//! Acceptance tests for Task 110:
//! Bundle Global Plugin `rules/AGENTS.md` & Slim Repo-Local `AGENTS.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xgauntlet_core::features::adapters::antigravity::validation::validate_plugin;
use xgauntlet_core::features::adapters::models::ValidationSeverity;
use xgauntlet_core::features::doctor::check_governance;
use xgauntlet_core::features::plugin::{
    get_embedded_rules_agents_md, run_plugin_install, PluginInstallOptions, ALL_EMBEDDED_SKILLS,
};
use xgauntlet_core::features::scaffold::{
    generate_templates_for_workspace_with_options, run_scaffold, ScaffoldOptions,
};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "xgauntlet_t110_{prefix}_{}_{count}_{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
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

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn find_xgauntlet_binary() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let candidates = [
        manifest_dir.join("../../target/debug/xgauntlet"),
        manifest_dir.join("../../target/release/xgauntlet"),
        manifest_dir.join("../../target/debug/xgauntlet.exe"),
        manifest_dir.join("../../target/release/xgauntlet.exe"),
    ];
    for c in candidates {
        if c.is_file() {
            return c;
        }
    }
    PathBuf::from("xgauntlet")
}

fn create_minimal_valid_plugin_dir(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join("plugin.json"),
        r#"{"name":"xgauntlet","version":"0.16.3","skills":[]}"#,
    )
    .unwrap();
}

// ============================================================================
// AC1: Canonical Plugin Rule & Embedding in bundle.rs
// ============================================================================

#[test]
fn test_ac1_embedded_rules_agents_md_content_and_antigravity_constraints() {
    let embedded = get_embedded_rules_agents_md();
    assert_eq!(
        embedded,
        xgauntlet_core::get_embedded_rules_agents_md(),
        "Root crate re-export must match plugin::get_embedded_rules_agents_md()"
    );

    let disk_path = repo_root().join(".agents/plugins/xgauntlet/rules/AGENTS.md");
    assert!(
        disk_path.is_file(),
        "Canonical plugin rule file must exist at {}",
        disk_path.display()
    );
    let disk_content = fs::read_to_string(&disk_path).unwrap();
    assert_eq!(
        embedded, disk_content,
        "Embedded rules/AGENTS.md must match on-disk .agents/plugins/xgauntlet/rules/AGENTS.md"
    );

    // Antigravity plugin rules/AGENTS.md constraints: plain Markdown (no YAML frontmatter) & <= 24 KB
    assert!(
        !embedded.starts_with("---\n") && !embedded.starts_with("---\r\n"),
        "Plugin rules/AGENTS.md must NOT contain YAML frontmatter"
    );
    assert!(
        embedded.len() <= 24_000,
        "Plugin rules/AGENTS.md ({} bytes) must stay within Antigravity's 24,000-byte per-file cap",
        embedded.len()
    );

    // Standard Response HUD Protocol + Smart Kadence
    assert!(embedded.contains("Standard Response HUD Protocol"));
    assert!(embedded.contains("Session: <Optimal|Aging|Saturated|Critical> (<N> turns • ~<tok>)"));
    assert!(embedded.contains("🗺️ [Arch](architecture.md)"));
    assert!(embedded.contains("Gauntlet: <PASS | FAIL | STALE | NONE>"));
    assert!(embedded.contains("PreInvocation"));
    assert!(embedded.contains("user_markdown"));
    assert!(embedded.to_lowercase().contains("afventer baggrundsopgave"));
    assert!(
        !embedded.contains("samtlige synlige agent-svar"),
        "Global rules/AGENTS.md must NOT mandate HUD on every visible response"
    );

    // All 6 sovereign skills + single-agent review alignment
    for skill in ALL_EMBEDDED_SKILLS {
        assert!(
            embedded.contains(skill),
            "Plugin rules/AGENTS.md must document sovereign skill '{skill}'"
        );
    }
    assert!(
        embedded.contains(
            "running as an independent code reviewer role in a fresh session with Fowler code smells baseline"
        ),
        "Plugin rules/AGENTS.md must align review skill description"
    );
    assert!(
        !embedded.contains("running independent parallel sub-agents"),
        "Plugin rules/AGENTS.md must NOT contain legacy parallel sub-agents dogma"
    );

    // Repo-agnostic cleanliness (no broken repo-specific relative links or cargo run invocations)
    assert!(!embedded.contains("0003-surgical-gatekeeper-and-no-remote-push.md"));
    assert!(!embedded.contains(".agents/plugins/xgauntlet/skills/"));
    assert!(!embedded.contains("cargo run -p xgauntlet-cli -- verify"));

    // Core process sections: OKF v0.2, 4-step sparring, Core Loop, SESSION HANDOFF, Checkpoints
    assert!(embedded.contains("Intent-to-Task"));
    assert!(embedded.contains("type: Task Package"));
    assert!(embedded.contains("SESSION HANDOFF"));
    for phase in ["spec", "red", "green", "refactor", "done"] {
        assert!(
            embedded.contains(&format!("xgauntlet checkpoint --phase {phase}")),
            "Plugin rules/AGENTS.md must document 'xgauntlet checkpoint --phase {phase}'"
        );
    }
    assert!(embedded.contains("git push"));
}

// ============================================================================
// AC2: Installation & Auto-Sync in installer.rs + Validation in validation.rs
// ============================================================================

#[test]
fn test_ac2_plugin_install_writes_and_auto_syncs_rules_agents_md_respecting_dry_run() {
    let temp = TempDir::new("install_rules");
    let target = temp.path().join("xgauntlet_plugin");

    // 1. Dry-run before install: predicts rules/AGENTS.md without writing to disk
    let dry_report = run_plugin_install(&PluginInstallOptions {
        global: false,
        harness: None,
        dry_run: true,
        force: false,
        target: Some(target.clone()),
        json: false,
    })
    .expect("dry-run install must succeed");
    assert!(dry_report.is_dry_run);
    assert!(
        !target.join("rules/AGENTS.md").exists(),
        "dry_run must not write rules/AGENTS.md to disk"
    );
    assert!(
        dry_report.targets[0]
            .files_written
            .iter()
            .any(|p| p.ends_with("rules/AGENTS.md")),
        "dry_run must report rules/AGENTS.md in files_written"
    );

    // 2. Real install: writes rules/AGENTS.md matching embedded content
    let install_report = run_plugin_install(&PluginInstallOptions {
        global: false,
        harness: None,
        dry_run: false,
        force: false,
        target: Some(target.clone()),
        json: false,
    })
    .expect("real install must succeed");
    assert!(install_report.success);
    let installed_rules = fs::read_to_string(target.join("rules/AGENTS.md")).unwrap();
    assert_eq!(installed_rules, get_embedded_rules_agents_md());

    // 3. Re-run with identical content and force=false: rules/AGENTS.md is skipped (UpToDate)
    let up_to_date_report = run_plugin_install(&PluginInstallOptions {
        global: false,
        harness: None,
        dry_run: false,
        force: false,
        target: Some(target.clone()),
        json: false,
    })
    .expect("up-to-date install must succeed");
    assert!(
        up_to_date_report.targets[0]
            .files_skipped
            .iter()
            .any(|p| p.ends_with("rules/AGENTS.md")),
        "Unchanged rules/AGENTS.md must be skipped when up to date"
    );

    // 4. Stale rules/AGENTS.md + customized skill without --force:
    //    dry-run leaves stale file untouched; real run auto-syncs rules/AGENTS.md while preserving skill.
    let stale_rules = "# stale rules\n";
    let custom_skill = "# custom user tdd skill\n";
    fs::write(target.join("rules/AGENTS.md"), stale_rules).unwrap();
    fs::write(target.join("skills/tdd/SKILL.md"), custom_skill).unwrap();

    let dry_sync_report = run_plugin_install(&PluginInstallOptions {
        global: false,
        harness: None,
        dry_run: true,
        force: false,
        target: Some(target.clone()),
        json: false,
    })
    .expect("dry-run auto-sync must succeed");
    assert!(
        dry_sync_report.targets[0]
            .files_written
            .iter()
            .any(|p| p.ends_with("rules/AGENTS.md")),
        "dry_run must report stale rules/AGENTS.md as needing update"
    );
    assert_eq!(
        fs::read_to_string(target.join("rules/AGENTS.md")).unwrap(),
        stale_rules,
        "dry_run must NOT modify stale rules/AGENTS.md on disk"
    );

    let sync_report = run_plugin_install(&PluginInstallOptions {
        global: false,
        harness: None,
        dry_run: false,
        force: false,
        target: Some(target.clone()),
        json: false,
    })
    .expect("auto-sync install must succeed");
    assert!(sync_report.success);
    assert_eq!(
        fs::read_to_string(target.join("rules/AGENTS.md")).unwrap(),
        get_embedded_rules_agents_md(),
        "rules/AGENTS.md must auto-sync on content diff even when force=false"
    );
    assert_eq!(
        fs::read_to_string(target.join("skills/tdd/SKILL.md")).unwrap(),
        custom_skill,
        "Custom user-modified skills must still be preserved when force=false"
    );
}

#[test]
fn test_ac2_antigravity_validate_plugin_validates_rules_directory() {
    // 1. Real repository plugin passes validation with zero issues
    let real_plugin_dir = repo_root().join(".agents/plugins/xgauntlet");
    let real_res = validate_plugin(&real_plugin_dir);
    assert!(
        real_res.valid && real_res.issues.is_empty(),
        "Real .agents/plugins/xgauntlet must validate cleanly, got: {:?}",
        real_res.issues
    );

    // 2. Plugin without rules/ directory remains valid
    let temp = TempDir::new("validate_rules");
    let p_no_rules = temp.path().join("no_rules");
    create_minimal_valid_plugin_dir(&p_no_rules);
    let no_rules_res = validate_plugin(&p_no_rules);
    assert!(
        no_rules_res.valid && no_rules_res.issues.is_empty(),
        "Plugin without rules/ must remain valid: {:?}",
        no_rules_res.issues
    );

    // 3. Empty rules/ directory fails validation
    let p_empty_dir = temp.path().join("empty_rules_dir");
    create_minimal_valid_plugin_dir(&p_empty_dir);
    fs::create_dir_all(p_empty_dir.join("rules")).unwrap();
    let empty_dir_res = validate_plugin(&p_empty_dir);
    assert!(!empty_dir_res.valid);
    assert!(empty_dir_res
        .issues
        .iter()
        .any(|i| i.severity == ValidationSeverity::Error && i.path.contains("rules/AGENTS.md")));

    // 4. Whitespace-only rules/AGENTS.md fails validation
    let p_empty_file = temp.path().join("empty_rules_file");
    create_minimal_valid_plugin_dir(&p_empty_file);
    fs::create_dir_all(p_empty_file.join("rules")).unwrap();
    fs::write(p_empty_file.join("rules/AGENTS.md"), "   \n\t\n").unwrap();
    let empty_file_res = validate_plugin(&p_empty_file);
    assert!(!empty_file_res.valid);
    assert!(empty_file_res
        .issues
        .iter()
        .any(|i| i.severity == ValidationSeverity::Error && i.path.contains("rules/AGENTS.md")));

    // 5. YAML frontmatter in rules/AGENTS.md fails validation
    let p_frontmatter = temp.path().join("frontmatter_rules");
    create_minimal_valid_plugin_dir(&p_frontmatter);
    fs::create_dir_all(p_frontmatter.join("rules")).unwrap();
    fs::write(
        p_frontmatter.join("rules/AGENTS.md"),
        "---\nname: invalid\n---\n# Rules\n",
    )
    .unwrap();
    let fm_res = validate_plugin(&p_frontmatter);
    assert!(!fm_res.valid);
    assert!(fm_res.issues.iter().any(|i| {
        i.severity == ValidationSeverity::Error && i.message.to_lowercase().contains("frontmatter")
    }));

    // 6. Oversized rules/AGENTS.md (> 24,000 bytes) emits Warning while staying valid
    let p_oversized = temp.path().join("oversized_rules");
    create_minimal_valid_plugin_dir(&p_oversized);
    fs::create_dir_all(p_oversized.join("rules")).unwrap();
    let oversized_body = format!("# Rules\n{}", "a".repeat(24_100));
    fs::write(p_oversized.join("rules/AGENTS.md"), oversized_body).unwrap();
    let oversized_res = validate_plugin(&p_oversized);
    assert!(
        oversized_res.valid,
        "Oversized rule should warn rather than fail hard"
    );
    assert!(oversized_res.issues.iter().any(|i| {
        i.severity == ValidationSeverity::Warning
            && (i.message.contains("24,000") || i.message.contains("24000"))
    }));

    // 7. Valid rules/GEMINI.md alternative passes with zero issues
    let p_gemini = temp.path().join("gemini_rules");
    create_minimal_valid_plugin_dir(&p_gemini);
    fs::create_dir_all(p_gemini.join("rules")).unwrap();
    fs::write(
        p_gemini.join("rules/GEMINI.md"),
        "# Gemini Rules\nFollow strict TDD.\n",
    )
    .unwrap();
    let gemini_res = validate_plugin(&p_gemini);
    assert!(
        gemini_res.valid && gemini_res.issues.is_empty(),
        "Valid rules/GEMINI.md must pass without issues: {:?}",
        gemini_res.issues
    );
}

// ============================================================================
// AC3: Slim Default .agents/AGENTS.md & --standalone in scaffold + CLI
// ============================================================================

#[test]
fn test_ac3_scaffold_default_slim_vs_standalone_and_non_destructive() {
    let temp = TempDir::new("scaffold_modes");
    let ws_slim = temp.path().join("slim_ws");
    let ws_standalone = temp.path().join("standalone_ws");

    // 1. Default (standalone: false) produces slim .agents/AGENTS.md without local HUD card
    let slim_res = run_scaffold(&ScaffoldOptions {
        workspace: ws_slim.clone(),
        stack: Some("rust".to_string()),
        force: false,
        dry_run: false,
        project_name: Some("slim-demo".to_string()),
        standalone: false,
    })
    .expect("slim scaffold must succeed");
    assert!(slim_res.is_success);

    let slim_agents = fs::read_to_string(ws_slim.join(".agents/AGENTS.md")).unwrap();
    let slim_lines = slim_agents.lines().count();
    assert!(
        slim_lines <= 35,
        "Default slim .agents/AGENTS.md should be concise (<= 35 lines), got {slim_lines}"
    );
    assert!(slim_agents.contains("slim-demo"));
    assert!(
        slim_agents.contains("rules/AGENTS.md") && slim_agents.contains("--standalone"),
        "Slim .agents/AGENTS.md must point to global plugin rules/AGENTS.md and --standalone"
    );
    assert!(
        !slim_agents.contains("> ### 🛡️") && !slim_agents.contains("**Status**: `Phase:"),
        "Slim .agents/AGENTS.md must NOT duplicate the HUD blockquote template"
    );

    let slim_gov = check_governance(&ws_slim);
    assert!(
        !slim_gov
            .iter()
            .any(|c| c.name == "governance_agents_hud_template"),
        "Doctor must emit zero governance_agents_hud_template warnings for default slim scaffold"
    );

    // 2. Standalone (standalone: true) produces full self-contained .agents/AGENTS.md
    let standalone_res = run_scaffold(&ScaffoldOptions {
        workspace: ws_standalone.clone(),
        stack: Some("rust".to_string()),
        force: false,
        dry_run: false,
        project_name: Some("standalone-demo".to_string()),
        standalone: true,
    })
    .expect("standalone scaffold must succeed");
    assert!(standalone_res.is_success);

    let standalone_agents = fs::read_to_string(ws_standalone.join(".agents/AGENTS.md")).unwrap();
    assert!(standalone_agents.contains("standalone-demo"));
    assert!(standalone_agents.contains("> ### 🛡️"));
    assert!(standalone_agents.contains("Session: <Optimal|Aging|Saturated|Critical>"));
    assert!(standalone_agents.contains("🗺️ [Arch](architecture.md)"));
    assert!(standalone_agents.contains("xgauntlet checkpoint --phase done"));
    assert!(standalone_agents.contains("Intent-to-Task"));

    // Template helper parity check
    let tpl_standalone =
        generate_templates_for_workspace_with_options(None, "rust", "standalone-demo", true)
            .into_iter()
            .find(|t| t.relative_path == ".agents/AGENTS.md")
            .unwrap()
            .content;
    assert_eq!(standalone_agents, tpl_standalone);

    let tpl_slim = generate_templates_for_workspace_with_options(None, "rust", "slim-demo", false)
        .into_iter()
        .find(|t| t.relative_path == ".agents/AGENTS.md")
        .unwrap()
        .content;
    assert_eq!(slim_agents, tpl_slim);

    // 3. Non-destructive guarantee: existing custom .agents/AGENTS.md is never overwritten without force
    let ws_custom = temp.path().join("custom_ws");
    fs::create_dir_all(ws_custom.join(".agents")).unwrap();
    let custom_agents = "# Custom Team Guidelines\nDo not overwrite.\n";
    fs::write(ws_custom.join(".agents/AGENTS.md"), custom_agents).unwrap();

    run_scaffold(&ScaffoldOptions {
        workspace: ws_custom.clone(),
        stack: Some("rust".to_string()),
        force: false,
        dry_run: false,
        project_name: Some("custom-demo".to_string()),
        standalone: true,
    })
    .unwrap();
    assert_eq!(
        fs::read_to_string(ws_custom.join(".agents/AGENTS.md")).unwrap(),
        custom_agents,
        "Standalone scaffold without --force must preserve existing .agents/AGENTS.md"
    );

    run_scaffold(&ScaffoldOptions {
        workspace: ws_custom.clone(),
        stack: Some("rust".to_string()),
        force: true,
        dry_run: false,
        project_name: Some("custom-demo".to_string()),
        standalone: true,
    })
    .unwrap();
    assert_ne!(
        fs::read_to_string(ws_custom.join(".agents/AGENTS.md")).unwrap(),
        custom_agents,
        "Scaffold with --force must overwrite existing .agents/AGENTS.md"
    );
}

#[test]
fn test_ac3_cli_init_standalone_flag_and_repo_dogfooding() {
    // 1. Dogfooding check on xGauntlet repository's own .agents/AGENTS.md
    let root = repo_root();
    let repo_agents = fs::read_to_string(root.join(".agents/AGENTS.md")).unwrap();
    let repo_lines = repo_agents.lines().count();
    assert!(
        repo_lines <= 35,
        "Repo .agents/AGENTS.md must be slim (<= 35 lines), got {repo_lines}"
    );
    assert!(
        !repo_agents.contains("> ### 🛡️") && !repo_agents.contains("**Status**: `Phase:"),
        "Repo .agents/AGENTS.md must NOT duplicate the local HUD blockquote template"
    );
    assert!(
        repo_agents.contains(".agents/plugins/xgauntlet/rules/AGENTS.md")
            || repo_agents.contains("rules/AGENTS.md"),
        "Repo .agents/AGENTS.md must reference global plugin rules/AGENTS.md"
    );
    assert!(
        repo_agents.contains("cargo run -p xgauntlet-cli -- verify"),
        "Repo .agents/AGENTS.md must retain repo-specific verification commands"
    );

    let repo_gov = check_governance(&root);
    assert!(
        !repo_gov
            .iter()
            .any(|c| c.name == "governance_agents_hud_template"),
        "Repo doctor governance check must have zero governance_agents_hud_template warnings"
    );

    // 2. CLI `xgauntlet init` vs `xgauntlet init --standalone`
    let bin = find_xgauntlet_binary();
    if !bin.is_file() {
        return;
    }

    let temp = TempDir::new("cli_standalone");
    let ws_slim = temp.path().join("cli_slim");
    let ws_standalone = temp.path().join("cli_standalone");

    let out_slim = std::process::Command::new(&bin)
        .args([
            "init",
            "--workspace",
            ws_slim.to_str().unwrap(),
            "--stack",
            "rust",
        ])
        .output()
        .expect("execute xgauntlet init");
    assert!(
        out_slim.status.success(),
        "xgauntlet init failed: {}",
        String::from_utf8_lossy(&out_slim.stderr)
    );
    let cli_slim_agents = fs::read_to_string(ws_slim.join(".agents/AGENTS.md")).unwrap();
    assert!(!cli_slim_agents.contains("> ### 🛡️"));

    let out_standalone = std::process::Command::new(&bin)
        .args([
            "init",
            "--workspace",
            ws_standalone.to_str().unwrap(),
            "--stack",
            "rust",
            "--standalone",
        ])
        .output()
        .expect("execute xgauntlet init --standalone");
    assert!(
        out_standalone.status.success(),
        "xgauntlet init --standalone failed: {}",
        String::from_utf8_lossy(&out_standalone.stderr)
    );
    let cli_standalone_agents =
        fs::read_to_string(ws_standalone.join(".agents/AGENTS.md")).unwrap();
    assert!(cli_standalone_agents.contains("> ### 🛡️"));
    assert!(cli_standalone_agents.contains("Session:"));
    assert!(cli_standalone_agents.contains("🗺️ [Arch](architecture.md)"));
}
