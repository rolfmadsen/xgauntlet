//! Acceptance tests for Task 103: Cargo release profile and Dependabot grouping
//! to reduce GitHub Actions storage and compute usage.

use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn test_cargo_toml_defines_size_optimized_release_profile() {
    let cargo_toml = fs::read_to_string(repo_root().join("Cargo.toml"))
        .expect("Failed to read root Cargo.toml");

    let profile_idx = cargo_toml
        .find("[profile.release]")
        .expect("Cargo.toml must define [profile.release]");
    let profile_section = &cargo_toml[profile_idx..];

    assert!(
        profile_section.contains("strip = \"symbols\""),
        "[profile.release] must set strip = \"symbols\""
    );
    assert!(
        profile_section.contains("lto = \"thin\""),
        "[profile.release] must set lto = \"thin\""
    );
    assert!(
        profile_section.contains("codegen-units = 1"),
        "[profile.release] must set codegen-units = 1"
    );
}

#[test]
fn test_dependabot_groups_weekly_updates_by_ecosystem() {
    let dependabot = fs::read_to_string(repo_root().join(".github/dependabot.yml"))
        .expect("Failed to read .github/dependabot.yml");

    let groups_count = dependabot.matches("\n    groups:").count();
    assert_eq!(
        groups_count, 3,
        ".github/dependabot.yml must configure groups: for all 3 ecosystems (cargo, npm, github-actions)"
    );
}
