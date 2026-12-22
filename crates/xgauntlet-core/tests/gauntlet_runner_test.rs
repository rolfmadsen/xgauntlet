//! Integration tests for Gauntlet Runner streaming capture, bounded tail-logs, and timeouts (Task 113).

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xgauntlet_core::features::gauntlet::{execute_layer, LayerDefinition, LayerExecutionStatus};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "xgauntlet_runner_{prefix}_{}_{count}_{nanos}",
            std::process::id(),
        ));
        let _ = fs::remove_dir_all(&path);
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

#[tokio::test]
async fn test_streaming_capture_preserves_partial_output_and_writes_log_on_timeout() {
    let tmp = TempDir::new("timeout_stream");
    let command = common::probe_cmd(&["stream-timeout", "5000"]);

    let layer = LayerDefinition::new("slow-layer", command).with_timeout(0.5);
    let res = execute_layer(&layer, tmp.path()).await;

    assert_eq!(res.status, LayerExecutionStatus::TimedOut);
    assert_eq!(res.exit_code, 124);
    assert!(!res.passed);
    assert_eq!(res.timeout_seconds, 0.5);
    assert!(
        res.output.contains("STREAM_LINE_ALPHA") && res.output.contains("STREAM_LINE_BETA"),
        "Timed-out layer must preserve streamed partial output, got:\n{}",
        res.output
    );
    assert!(
        res.output.contains("timed out"),
        "Timed-out layer output must include timeout message, got:\n{}",
        res.output
    );
    assert_eq!(
        res.log_file.as_deref(),
        Some(".xgauntlet/logs/slow-layer.log")
    );

    let log_path = tmp.path().join(".xgauntlet/logs/slow-layer.log");
    assert!(
        log_path.is_file(),
        "Expected timeout log file at {:?}",
        log_path
    );
    let log_content = fs::read_to_string(&log_path).unwrap();
    assert!(
        log_content.contains("STREAM_LINE_ALPHA"),
        "Log file must contain streamed output, got:\n{log_content}"
    );
}

#[tokio::test]
async fn test_streaming_capture_does_not_deadlock_on_large_stdout_and_stderr() {
    let tmp = TempDir::new("large_pipes");
    let command = common::probe_cmd(&["large-pipes", "2500"]);

    let layer = LayerDefinition::new("noisy-fail", command).with_timeout(10.0);
    let res = execute_layer(&layer, tmp.path()).await;

    assert_eq!(res.status, LayerExecutionStatus::Failed);
    assert!(!res.passed);
    assert!(
        res.output.contains("FINAL_STDOUT_MARKER"),
        "Expected FINAL_STDOUT_MARKER without pipe deadlock"
    );
    assert!(
        res.output.contains("FINAL_STDERR_MARKER"),
        "Expected FINAL_STDERR_MARKER without pipe deadlock"
    );
    let rel_log = res
        .log_file
        .as_deref()
        .expect("Failed layer with output must record log_file");
    assert!(tmp.path().join(rel_log).is_file());
}

#[tokio::test]
async fn test_layer_result_records_configured_timeout_seconds() {
    let tmp = TempDir::new("pass_timeout_record");
    let command = common::probe_cmd(&["ok"]);
    let layer = LayerDefinition::new("quick-pass", command).with_timeout(42.5);
    let res = execute_layer(&layer, tmp.path()).await;

    assert_eq!(res.status, LayerExecutionStatus::Passed);
    assert!(res.passed);
    assert_eq!(res.timeout_seconds, 42.5);
    assert!(res.log_file.is_none());
}
