//! Acceptance and contract tests for Task 114: Deterministic Structural God-File Detection.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xgauntlet_core::features::architecture::{
    analyze_file_structure, run_architecture_check, ArchitectureConfig, ArchitectureExemption,
    ArchitectureFindingCategory,
};
use xgauntlet_core::features::config::{load_config, load_config_from_str};

static TEST_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let unique = format!(
            "{}_{}_{}_{}",
            prefix,
            std::process::id(),
            count,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(format!("xgauntlet_godfile_test_{}", unique));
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

fn write_file(ws: &Path, rel: &str, content: &str) {
    let p = ws.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, content).unwrap();
}

fn run_git(cwd: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|e| panic!("git {:?} failed: {}", args, e));
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn default_god_file_cfg() -> ArchitectureConfig {
    ArchitectureConfig {
        max_file_lines: Some(2000),
        max_test_file_lines: Some(2000),
        max_production_sloc: Some(400),
        max_internal_imports: Some(10),
        max_cohesion_clusters: Some(3),
        ..Default::default()
    }
}

fn make_long_body(prefix: &str, lines: usize, semi: &str) -> String {
    let mut s = String::new();
    for i in 0..lines {
        s.push_str(&format!("    let {prefix}_{i} = {i}{semi}\n"));
    }
    s
}

#[test]
fn test_rust_production_sloc_excludes_comments_and_inline_cfg_test() {
    let temp = TempDir::new("rust_sloc");
    let ws = temp.path();

    let mut content = String::new();
    for i in 0..450 {
        content.push_str(&format!("// Documentation line {i}\n\n"));
    }
    content.push_str("use std::collections::HashMap;\n");
    content.push_str("pub struct Ledger { pub total: i64 }\n");
    content.push_str("impl Ledger {\n");
    for i in 0..20 {
        content.push_str(&format!(
            "    pub fn add_{i}(&mut self) {{ self.total += {i}; }}\n"
        ));
    }
    content.push_str("}\n\n");
    content.push_str("#[cfg(test)]\nmod tests {\n    use crate::features::other::Helper;\n");
    for i in 0..500 {
        content.push_str(&format!(
            "    #[test] fn t_{i}() {{ let _h = Helper::new(); assert_eq!({i}, {i}); }}\n"
        ));
    }
    content.push_str("}\n");

    let rel = "src/ledger.rs";
    write_file(ws, rel, &content);
    let metrics = analyze_file_structure(ws, rel, &content);
    assert!(
        metrics.production_sloc <= 40,
        "Expected Rust production SLOC <= 40 (excluding comments and #[cfg(test)]), got {}",
        metrics.production_sloc
    );
    assert!(
        metrics.internal_imports.is_empty(),
        "Imports inside #[cfg(test)] and std:: must not count as internal fan-out: {:?}",
        metrics.internal_imports
    );

    let cfg = ArchitectureConfig {
        max_file_lines: Some(2000),
        ..default_god_file_cfg()
    };
    let report = run_architecture_check(ws, &cfg).unwrap();
    assert!(
        report.is_valid,
        "Expected no findings: {:?}",
        report.findings
    );
}

#[test]
fn test_polyglot_sloc_and_internal_fan_out_across_ts_py_go_java() {
    let temp = TempDir::new("polyglot_sloc_fanout");
    let ws = temp.path();

    // TypeScript: ignores //, /* */, and npm imports; counts ./, ../, @/
    let ts_content = r#"
// Header comment
/* Block comment
   with multiple lines */
import React from 'react';
import { alpha } from './alpha';
import { beta } from '../shared/beta';
import { gamma } from '@/core/gamma';

export function runTs(): string {
    return "http://example.com//not-a-comment";
}
"#;
    write_file(ws, "src/app.ts", ts_content);
    let ts_metrics = analyze_file_structure(ws, "src/app.ts", ts_content);
    assert_eq!(ts_metrics.production_sloc, 7);
    assert_eq!(ts_metrics.internal_imports.len(), 3);

    // Python: ignores # and standalone """...""" docstrings; counts local workspace/relative imports
    write_file(ws, "src/local_pkg/__init__.py", "");
    write_file(ws, "src/local_pkg/helper.py", "x = 1\n");
    let py_content = r#"# Module comment
"""
Multi-line module docstring
that must not inflate SLOC
"""
import os
import json
from .sibling import thing
from local_pkg import helper

def compute():
    """Function docstring."""
    return helper.x
"#;
    write_file(ws, "src/service.py", py_content);
    let py_metrics = analyze_file_structure(ws, "src/service.py", py_content);
    assert_eq!(py_metrics.production_sloc, 6);
    assert_eq!(py_metrics.internal_imports.len(), 2);

    // Go: uses go.mod module path to separate internal vs stdlib imports
    write_file(ws, "go.mod", "module github.com/acme/app\n\ngo 1.22\n");
    let go_content = r#"package main
// Comment
import (
    "fmt"
    "strings"
    "github.com/acme/app/internal/auth"
    "github.com/acme/app/pkg/billing"
)
func Run() {
    /* inline comment */
    fmt.Println(strings.TrimSpace("ok"), auth.Ok(), billing.Ok())
}
"#;
    write_file(ws, "cmd/main.go", go_content);
    let go_metrics = analyze_file_structure(ws, "cmd/main.go", go_content);
    assert_eq!(go_metrics.production_sloc, 10);
    assert_eq!(go_metrics.internal_imports.len(), 2);

    // Java: uses package root prefix (first 2 segments) to distinguish internal imports
    let java_content = r#"package com.acme.orders;
import java.util.List;
import java.time.Instant;
import com.acme.billing.Invoice;
import com.acme.inventory.Stock;
// Comment
public class OrderService {
    public void process() {
        System.out.println("ok");
    }
}
"#;
    write_file(
        ws,
        "src/main/java/com/acme/orders/OrderService.java",
        java_content,
    );
    let java_metrics = analyze_file_structure(
        ws,
        "src/main/java/com/acme/orders/OrderService.java",
        java_content,
    );
    assert_eq!(java_metrics.production_sloc, 10);
    assert_eq!(java_metrics.internal_imports.len(), 2);
}

#[test]
fn test_rust_internal_import_fan_out_normalizes_modules_and_triggers_gate() {
    let temp = TempDir::new("rust_fanout");
    let ws = temp.path();

    let mut content = String::new();
    for i in 0..12 {
        content.push_str(&format!(
            "use crate::features::mod_{i}::{{Alpha{i}, Beta{i}}};\n"
        ));
    }
    content.push_str("use crate::features::tasks::cockpit::{collect_git_details, evaluate_scope_hygiene, CockpitTelemetry};\n");
    content.push_str("use std::fs;\n");
    content.push_str("pub struct Hub;\nimpl Hub {\n    pub fn run() {\n");
    content.push_str(&make_long_body("step", 410, ";"));
    content.push_str("    }\n}\n");

    let rel = "src/hub.rs";
    write_file(ws, rel, &content);
    let metrics = analyze_file_structure(ws, rel, &content);
    assert_eq!(metrics.internal_imports.len(), 13);
    assert!(metrics.production_sloc > 400);
    assert!(metrics.cohesion_clusters.len() <= 1);

    let report = run_architecture_check(ws, &default_god_file_cfg()).unwrap();
    assert!(!report.is_valid);
    let finding = report
        .findings
        .iter()
        .find(|f| f.category == ArchitectureFindingCategory::StructuralGodFileDetected)
        .expect("Expected StructuralGodFileDetected finding");
    assert!(finding.message.contains("mod_0") || finding.remediation_hint.contains("mod_0"));
}

#[test]
fn test_composite_and_gate_prevents_false_positives_on_short_or_cohesive_files() {
    let temp = TempDir::new("composite_no_fp");
    let ws = temp.path();

    // 1. Short file (<= 400 SLOC) with 12 internal imports AND 5 independent clusters -> MUST PASS
    let mut short_content = String::new();
    for i in 0..12 {
        short_content.push_str(&format!("use crate::mod_{i}::Item{i};\n"));
    }
    for i in 0..5 {
        short_content.push_str(&format!("pub fn independent_{i}() -> usize {{ {i} }}\n"));
    }
    write_file(ws, "src/short_router.rs", &short_content);

    // 2. Long cohesive file (> 400 SLOC, <= 800 raw) with 1 cluster and 2 internal imports -> MUST PASS
    let mut cohesive = String::from("use crate::core::A;\nuse crate::core::B;\npub struct Engine;\nimpl Engine {\n    pub fn run(&self) {\n");
    cohesive.push_str(&make_long_body("v", 430, ";"));
    cohesive.push_str("    }\n}\n");
    write_file(ws, "src/cohesive_engine.rs", &cohesive);

    let report = run_architecture_check(ws, &default_god_file_cfg()).unwrap();
    assert!(
        report.is_valid,
        "Short or cohesive files must not trigger StructuralGodFileDetected: {:?}",
        report.findings
    );
}

#[test]
fn test_polyglot_lcom4_cohesion_clusters_detect_god_files_in_all_5_languages() {
    let temp = TempDir::new("polyglot_clusters");
    let ws = temp.path();

    // 1. Rust: 4 disjoint clusters + >400 SLOC
    let mut rs = String::new();
    for c in ["Alpha", "Beta", "Gamma", "Delta"] {
        rs.push_str(&format!(
            "pub struct {c} {{ pub val: i32 }}\nimpl {c} {{\n    pub fn run_{c}(&self) -> i32 {{\n{}        self.val\n    }}\n}}\n",
            make_long_body(&c.to_lowercase(), 110, ";")
        ));
    }
    write_file(ws, "src/god.rs", &rs);

    // 2. TypeScript: 4 disjoint functions + >400 SLOC
    let mut ts = String::new();
    for c in [
        "alphaHandler",
        "betaHandler",
        "gammaHandler",
        "deltaHandler",
    ] {
        ts.push_str(&format!(
            "export function {c}() {{\n{}\n    return 1;\n}}\n",
            make_long_body(c, 110, ";")
        ));
    }
    write_file(ws, "src/god.ts", &ts);

    // 3. Python: 4 disjoint top-level functions + >400 SLOC
    let mut py = String::new();
    for c in ["alpha_task", "beta_task", "gamma_task", "delta_task"] {
        py.push_str(&format!("def {c}():\n"));
        for i in 0..110 {
            py.push_str(&format!("    {c}_{i} = {i}\n"));
        }
        py.push_str("    return 1\n\n");
    }
    write_file(ws, "src/god.py", &py);

    // 4. Go: 4 disjoint functions + >400 SLOC
    let mut go = String::from("package god\n");
    for c in ["AlphaWork", "BetaWork", "GammaWork", "DeltaWork"] {
        go.push_str(&format!("func {c}() int {{\n"));
        for i in 0..110 {
            go.push_str(&format!("    {c}_{i} := {i}\n    _ = {c}_{i}\n"));
        }
        go.push_str("    return 1\n}\n");
    }
    write_file(ws, "pkg/god.go", &go);

    // 5. Java: 1 class with 4 disjoint field/method clusters + >400 SLOC
    let mut java = String::from("package com.acme.god;\npublic class MegaManager {\n");
    for c in ["alpha", "beta", "gamma", "delta"] {
        java.push_str(&format!("    private int {c}State = 0;\n"));
        java.push_str(&format!("    public int run{c}() {{\n"));
        for i in 0..110 {
            java.push_str(&format!("        int {c}_{i} = {i};\n"));
        }
        java.push_str(&format!("        return {c}State;\n    }}\n"));
    }
    java.push_str("}\n");
    write_file(ws, "src/main/java/com/acme/god/MegaManager.java", &java);

    let report = run_architecture_check(ws, &default_god_file_cfg()).unwrap();
    assert!(!report.is_valid);

    for expected_path in [
        "src/god.rs",
        "src/god.ts",
        "src/god.py",
        "pkg/god.go",
        "src/main/java/com/acme/god/MegaManager.java",
    ] {
        let finding = report
            .findings
            .iter()
            .find(|f| {
                f.file_path == expected_path
                    && f.category == ArchitectureFindingCategory::StructuralGodFileDetected
            })
            .unwrap_or_else(|| {
                panic!(
                    "Expected StructuralGodFileDetected for {}, got {:?}",
                    expected_path, report.findings
                )
            });
        assert!(
            finding.message.contains("clusters") && !finding.remediation_hint.is_empty(),
            "Diagnostic must explain clusters and remediation for {}",
            expected_path
        );
    }
}

#[test]
fn test_config_roundtrip_legacy_exemption_non_immunity_and_adr_0015_ratchets() {
    // 1. Config TOML roundtrip
    let raw_toml = r#"
stack = "rust"

[architecture]
max_file_lines = 800
max_test_file_lines = 1000
max_production_sloc = 420
max_internal_imports = 12
max_cohesion_clusters = 4

[[architecture.exemptions]]
path = "src/dispatcher.rs"
reason = "Central dispatcher"
adr = "docs/adr/0015-god.md"
max_lines = 2000
max_production_sloc = 1500
max_internal_imports = 25
max_cohesion_clusters = 8
"#;
    let parsed = load_config_from_str(raw_toml, Path::new("gauntlet.toml")).unwrap();
    assert_eq!(parsed.architecture.max_production_sloc, Some(420));
    assert_eq!(parsed.architecture.max_internal_imports, Some(12));
    assert_eq!(parsed.architecture.max_cohesion_clusters, Some(4));
    assert_eq!(
        parsed.architecture.exemptions[0].max_production_sloc,
        Some(1500)
    );
    assert_eq!(
        parsed.architecture.exemptions[0].max_internal_imports,
        Some(25)
    );
    assert_eq!(
        parsed.architecture.exemptions[0].max_cohesion_clusters,
        Some(8)
    );

    let rendered = parsed.render_toml();
    let reparsed = load_config_from_str(&rendered, Path::new("gauntlet.toml")).unwrap();
    assert_eq!(parsed.architecture, reparsed.architecture);

    // 2. Git repo: legacy max_lines exemption does NOT suppress StructuralGodFileDetected,
    //    and inflating max_production_sloc without ADR ratchet authorization fails.
    let temp = TempDir::new("ratchet_0015");
    let ws = temp.path();
    run_git(ws, &["init", "-b", "main"]);
    run_git(ws, &["config", "user.name", "Test"]);
    run_git(ws, &["config", "user.email", "test@example.com"]);

    write_file(
        ws,
        "docs/adr/0015-test.md",
        "---\ntype: Architectural Decision Record\ntitle: 'ADR 0015: Test'\nstatus: accepted\ntags: [architecture]\n---\n\n# 15. Test\n",
    );

    let mut god_rs = String::new();
    for c in ["One", "Two", "Three", "Four"] {
        god_rs.push_str(&format!(
            "pub fn f_{c}() {{\n{}}}\n",
            make_long_body(c, 110, ";")
        ));
    }
    write_file(ws, "src/dispatcher.rs", &god_rs);

    let baseline_toml = r#"
stack = "rust"

[architecture]
max_file_lines = 2000
max_production_sloc = 400
max_internal_imports = 10
max_cohesion_clusters = 3

[[architecture.exemptions]]
path = "src/dispatcher.rs"
reason = "Legacy line exemption only"
adr = "docs/adr/0015-test.md"
max_lines = 2000
"#;
    write_file(ws, "gauntlet.toml", baseline_toml);
    run_git(ws, &["add", "-A"]);
    run_git(ws, &["commit", "-m", "baseline"]);

    let cfg_legacy = load_config(ws).unwrap();
    let report_legacy = run_architecture_check(ws, &cfg_legacy.architecture).unwrap();
    assert!(
        report_legacy
            .findings
            .iter()
            .any(|f| f.category == ArchitectureFindingCategory::StructuralGodFileDetected),
        "Legacy max_lines exemption must NOT grant immunity to StructuralGodFileDetected"
    );

    // Replace baseline with explicit god-file ceilings at 600, then inflate to 900 without ADR auth
    let explicit_toml = r#"
stack = "rust"

[architecture]
max_file_lines = 2000
max_production_sloc = 400
max_internal_imports = 10
max_cohesion_clusters = 3

[[architecture.exemptions]]
path = "src/dispatcher.rs"
reason = "Dispatcher"
adr = "docs/adr/0015-test.md"
max_lines = 2000
max_production_sloc = 600
max_internal_imports = 20
max_cohesion_clusters = 6
"#;
    write_file(ws, "gauntlet.toml", explicit_toml);
    run_git(ws, &["add", "-A"]);
    run_git(ws, &["commit", "-m", "explicit god-file baseline"]);

    let inflated_toml =
        explicit_toml.replace("max_production_sloc = 600", "max_production_sloc = 900");
    write_file(ws, "gauntlet.toml", &inflated_toml);
    let cfg_inflated = load_config(ws).unwrap();
    let report_inflated = run_architecture_check(ws, &cfg_inflated.architecture).unwrap();
    assert!(
        report_inflated
            .findings
            .iter()
            .any(|f| f.category == ArchitectureFindingCategory::RatchetCeilingInflated),
        "Inflating max_production_sloc without ADR ratchet line must trigger RatchetCeilingInflated"
    );

    // Authorize in ADR -> must pass
    write_file(
        ws,
        "docs/adr/0015-test.md",
        "---\ntype: Architectural Decision Record\ntitle: 'ADR 0015: Test'\nstatus: accepted\ntags: [architecture]\n---\n\n# 15. Test\n\n- ratchet: src/dispatcher.rs sloc <= 900\n",
    );
    let report_authorized = run_architecture_check(ws, &cfg_inflated.architecture).unwrap();
    assert!(
        report_authorized.is_valid,
        "Expected authorized god-file ratchet + exemption to pass, got: {:?}",
        report_authorized.findings
    );

    // Explicit allow_god_file exemption also bypasses structural god-file gate when backed by accepted ADR
    let allow_cfg = ArchitectureConfig {
        exemptions: vec![ArchitectureExemption {
            path: "src/dispatcher.rs".into(),
            reason: "Explicitly allowed god-file".into(),
            adr: "docs/adr/0015-test.md".into(),
            max_lines: Some(2000),
            allow_god_file: true,
            ..Default::default()
        }],
        ..default_god_file_cfg()
    };
    let report_allow = run_architecture_check(ws, &allow_cfg).unwrap();
    assert!(
        !report_allow
            .findings
            .iter()
            .any(|f| f.category == ArchitectureFindingCategory::StructuralGodFileDetected),
        "allow_god_file = true must suppress StructuralGodFileDetected"
    );
}
