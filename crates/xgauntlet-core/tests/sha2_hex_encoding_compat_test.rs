//! Acceptance tests for Task 133: SHA-256 hex encoding compatibility for sha2 0.11.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xgauntlet_core::features::checkpoint::provenance::{
    compact_provenance_entry, TestProvenanceEvidence, TestProvenanceStatus,
};
use xgauntlet_core::features::gauntlet::pipeline::compute_check_definitions_digest;
use xgauntlet_core::features::gauntlet::{LayerDefinition, LayerRequirement};
use xgauntlet_core::{compute_file_raw_hash, verify_attestation_file, TrustPolicy};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("xgauntlet_sha2_compat_{prefix}_{pid}_{id}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("failed to create temp dir");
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

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn test_ac1_no_lower_hex_formatting_on_sha2_digests() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect_rs_files(&manifest_dir.join("src"), &mut files);
    collect_rs_files(&manifest_dir.join("tests"), &mut files);
    files.sort();

    let mut violations = Vec::new();
    for file in files {
        if file.file_name().and_then(|n| n.to_str()) == Some("sha2_hex_encoding_compat_test.rs") {
            continue;
        }
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        let lines: Vec<&str> = content.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            if line.contains("\"{:x}\"") || line.contains("\"{:X}\"") {
                let end = (idx + 4).min(lines.len());
                let window = lines[idx..end].join(" ");
                if window.contains("Sha256::digest") || window.contains(".finalize()") {
                    let rel = file
                        .strip_prefix(&manifest_dir)
                        .unwrap_or(&file)
                        .to_string_lossy()
                        .replace('\\', "/");
                    violations.push(format!("{rel}:{}", idx + 1));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Found sha2 LowerHex formatting incompatible with sha2 0.11:\n{}",
        violations.join("\n")
    );
}

#[test]
fn test_ac2_migrated_sha2_hex_digests_match_known_vectors() {
    let empty_sha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let abc_sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    // compute_file_raw_hash
    assert_eq!(compute_file_raw_hash(b""), empty_sha256);

    // compute_check_definitions_digest
    let layer = LayerDefinition {
        name: "unit".to_string(),
        command: vec!["cargo".to_string(), "test".to_string()],
        optional: false,
        requirement: LayerRequirement::Required,
        fail_on_output: false,
        timeout_seconds: 60.0,
    };
    let expected_defs_digest = compute_file_raw_hash(b"unit:cargo test:false\n");
    let actual_defs_digest = compute_check_definitions_digest(&[layer]);
    assert_eq!(actual_defs_digest.len(), 64);
    assert_eq!(actual_defs_digest, expected_defs_digest);

    // compact_provenance_entry
    let mut entry = TestProvenanceEvidence {
        test_identifier: "sample_test".to_string(),
        failure_output: "abc".to_string(),
        failure_digest: String::new(),
        verified_at: "2026-12-23T12:30:00Z".to_string(),
        status: TestProvenanceStatus::RedCheckpointVerified,
        task_id: Some("133".to_string()),
    };
    compact_provenance_entry(&mut entry);
    assert_eq!(entry.failure_digest, abc_sha256);

    // verify_attestation_file
    let temp = TempDir::new("attestation");
    let artifact_path = temp.path().join("artifact.bin");
    let bundle_path = temp.path().join("bundle.json");
    fs::write(&artifact_path, b"abc").expect("failed to write artifact");
    // base64("{}") == "e30="
    let bundle_json = r#"{"dsseEnvelope":{"payload":"e30="}}"#;
    fs::write(&bundle_path, bundle_json).expect("failed to write bundle");

    let report = verify_attestation_file(&bundle_path, &artifact_path, &TrustPolicy::default())
        .expect("verify_attestation_file should succeed on minimal valid bundle");
    assert_eq!(report.artifact_digest, abc_sha256);
}
