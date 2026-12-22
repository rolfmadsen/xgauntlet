//! Multi-layer verification runner executing commands with timeouts and exit codes.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::task::JoinHandle;

use super::models::{
    GauntletReport, LayerDefinition, LayerExecutionStatus, LayerRequirement, LayerResult,
};
use crate::features::adapters::workspace::resolve_primary_repo_root;
use crate::features::config::GauntletConfig;

const MAX_CAPTURE_BYTES: usize = 4 * 1024 * 1024;
const TAIL_TRUNCATION_BANNER: &str = "[... truncated earlier output ...]\n";

/// Environment variable set to `"1"` for child verification layers executed by `run_gauntlet`.
pub const VERIFY_ACTIVE_ENV_VAR: &str = "XGAUNTLET_VERIFY_ACTIVE";

struct BoundedTailBuffer {
    buf: Vec<u8>,
    max_bytes: usize,
    truncated: bool,
}

impl BoundedTailBuffer {
    fn new(max_bytes: usize) -> Self {
        Self {
            buf: Vec::new(),
            max_bytes,
            truncated: false,
        }
    }

    fn push_chunk(&mut self, chunk: &[u8]) {
        if self.max_bytes == 0 {
            self.truncated = true;
            return;
        }
        if chunk.len() >= self.max_bytes {
            self.buf.clear();
            self.buf
                .extend_from_slice(&chunk[chunk.len() - self.max_bytes..]);
            self.truncated = true;
            return;
        }
        self.buf.extend_from_slice(chunk);
        if self.buf.len() > self.max_bytes {
            let excess = self.buf.len() - self.max_bytes;
            self.buf.drain(..excess);
            self.truncated = true;
        }
    }

    fn to_lossy_string(&self) -> String {
        let body = String::from_utf8_lossy(&self.buf);
        if self.truncated {
            format!("{TAIL_TRUNCATION_BANNER}{body}")
        } else {
            body.into_owned()
        }
    }
}

fn spawn_pipe_reader<R: AsyncRead + Unpin + Send + 'static>(
    reader: Option<R>,
    capture: Arc<Mutex<BoundedTailBuffer>>,
) -> Option<JoinHandle<()>> {
    let mut stream = reader?;
    Some(tokio::spawn(async move {
        let mut chunk = [0u8; 8192];
        loop {
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if let Ok(mut guard) = capture.lock() {
                        guard.push_chunk(&chunk[..n]);
                    }
                }
            }
        }
    }))
}

async fn drain_reader_handle(handle: Option<JoinHandle<()>>, grace: Duration) {
    if let Some(mut h) = handle {
        if tokio::time::timeout(grace, &mut h).await.is_err() {
            h.abort();
        }
    }
}

fn sanitize_layer_log_stem(layer_name: &str) -> String {
    let sanitized: String = layer_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if sanitized.is_empty() {
        "layer".to_string()
    } else {
        sanitized
    }
}

fn write_layer_failure_log(cwd: &Path, layer_name: &str, content: &str) -> Option<String> {
    let stem = sanitize_layer_log_stem(layer_name);
    let logs_dir = cwd.join(".xgauntlet").join("logs");
    if std::fs::create_dir_all(&logs_dir).is_err() {
        return None;
    }
    let file_name = format!("{stem}.log");
    let log_path = logs_dir.join(&file_name);
    std::fs::write(&log_path, content).ok()?;
    Some(format!(".xgauntlet/logs/{file_name}"))
}

/// Resolves a shared `CARGO_TARGET_DIR` pointing to `<primary_repo_root>/target` when
/// running inside a linked git worktree with `multi_agent.share_cargo_target_dir = true`
/// and no explicit `CARGO_TARGET_DIR` set in the environment.
fn resolve_shared_cargo_target_dir(cwd: &Path) -> Option<PathBuf> {
    let already_set = std::env::var("CARGO_TARGET_DIR")
        .map(|val| !val.trim().is_empty())
        .unwrap_or(false);
    if already_set {
        return None;
    }

    let config = GauntletConfig::load(cwd).ok()?;
    if !config.multi_agent.share_cargo_target_dir {
        return None;
    }

    if !cwd.join(".git").is_file() {
        return None;
    }

    let primary_root = resolve_primary_repo_root(cwd)?;
    let canon_primary = primary_root
        .canonicalize()
        .unwrap_or_else(|_| primary_root.clone());
    let canon_cwd = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
    if canon_primary == canon_cwd {
        return None;
    }

    Some(canon_primary.join("target"))
}

/// Executes a single verification layer and captures output, exit code, and execution status.
pub async fn execute_layer(layer: &LayerDefinition, cwd: &Path) -> LayerResult {
    execute_layer_with_env(layer, cwd, &[]).await
}

async fn execute_layer_with_env(
    layer: &LayerDefinition,
    cwd: &Path,
    extra_env: &[(&str, &str)],
) -> LayerResult {
    let start_time = Instant::now();
    if layer.command.is_empty() {
        return LayerResult {
            name: layer.name.clone(),
            exit_code: 1,
            passed: false,
            output: "Layer definition contains an empty command".to_string(),
            status: LayerExecutionStatus::Error,
            duration_seconds: 0.0,
            requirement: layer.requirement,
            timeout_seconds: layer.timeout_seconds,
            log_file: None,
        };
    }

    let mut cmd = Command::new(&layer.command[0]);
    if layer.command.len() > 1 {
        cmd.args(&layer.command[1..]);
    }
    cmd.current_dir(cwd);
    if let Some(shared_target_dir) = resolve_shared_cargo_target_dir(cwd) {
        cmd.env("CARGO_TARGET_DIR", shared_target_dir);
    }
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let duration = start_time.elapsed().as_secs_f64();
            let exit_code = if e.kind() == std::io::ErrorKind::NotFound {
                127
            } else {
                1
            };
            return LayerResult {
                name: layer.name.clone(),
                exit_code,
                passed: false,
                output: format!("Layer execution failed (command spawn error): {e}"),
                status: if exit_code == 127 {
                    LayerExecutionStatus::Unavailable
                } else {
                    LayerExecutionStatus::Error
                },
                duration_seconds: duration,
                requirement: layer.requirement,
                timeout_seconds: layer.timeout_seconds,
                log_file: None,
            };
        }
    };

    let capture = Arc::new(Mutex::new(BoundedTailBuffer::new(MAX_CAPTURE_BYTES)));
    let out_task = spawn_pipe_reader(child.stdout.take(), Arc::clone(&capture));
    let err_task = spawn_pipe_reader(child.stderr.take(), Arc::clone(&capture));

    let timeout_duration = Duration::from_secs_f64(layer.timeout_seconds.max(0.001));

    tokio::select! {
        res = child.wait() => {
            let duration = start_time.elapsed().as_secs_f64();
            tokio::join!(
                drain_reader_handle(out_task, Duration::from_millis(500)),
                drain_reader_handle(err_task, Duration::from_millis(500)),
            );
            let combined = capture
                .lock()
                .map(|g| g.to_lossy_string())
                .unwrap_or_default();

            match res {
                Ok(status) => {
                    let mut exit_code = status.code().unwrap_or(if status.success() { 0 } else { 1 });
                    let mut passed = status.success();
                    if layer.fail_on_output && !combined.trim().is_empty() {
                        passed = false;
                        if exit_code == 0 {
                            exit_code = 1;
                        }
                    }
                    let log_file = if !passed && !combined.trim().is_empty() {
                        write_layer_failure_log(cwd, &layer.name, &combined)
                    } else {
                        None
                    };
                    LayerResult {
                        name: layer.name.clone(),
                        exit_code,
                        passed,
                        output: combined,
                        status: if passed {
                            LayerExecutionStatus::Passed
                        } else {
                            LayerExecutionStatus::Failed
                        },
                        duration_seconds: duration,
                        requirement: layer.requirement,
                        timeout_seconds: layer.timeout_seconds,
                        log_file,
                    }
                }
                Err(e) => {
                    let msg = if combined.trim().is_empty() {
                        format!("Layer process wait error: {e}")
                    } else {
                        format!("{combined}\nLayer process wait error: {e}")
                    };
                    let log_file = write_layer_failure_log(cwd, &layer.name, &msg);
                    LayerResult {
                        name: layer.name.clone(),
                        exit_code: 1,
                        passed: false,
                        output: msg,
                        status: LayerExecutionStatus::Error,
                        duration_seconds: duration,
                        requirement: layer.requirement,
                        timeout_seconds: layer.timeout_seconds,
                        log_file,
                    }
                }
            }
        }
        _ = tokio::time::sleep(timeout_duration) => {
            let _ = child.start_kill();
            let _ = tokio::time::timeout(Duration::from_millis(250), child.wait()).await;
            let duration = start_time.elapsed().as_secs_f64();
            tokio::join!(
                drain_reader_handle(out_task, Duration::from_millis(200)),
                drain_reader_handle(err_task, Duration::from_millis(200)),
            );
            let partial = capture
                .lock()
                .map(|g| g.to_lossy_string())
                .unwrap_or_default();
            let timeout_msg = format!(
                "Layer '{}' timed out after {:.2}s",
                layer.name, layer.timeout_seconds
            );
            let combined = if partial.trim().is_empty() {
                timeout_msg
            } else if partial.ends_with('\n') {
                format!("{partial}{timeout_msg}")
            } else {
                format!("{partial}\n{timeout_msg}")
            };
            let log_file = write_layer_failure_log(cwd, &layer.name, &combined);
            LayerResult {
                name: layer.name.clone(),
                exit_code: 124,
                passed: false,
                output: combined,
                status: LayerExecutionStatus::TimedOut,
                duration_seconds: duration,
                requirement: layer.requirement,
                timeout_seconds: layer.timeout_seconds,
                log_file,
            }
        }
    }
}

/// Executes verification layers sequentially with fail-closed semantics on required failures.
pub async fn run_gauntlet(layers: &[LayerDefinition], cwd: &Path) -> GauntletReport {
    let overall_start = Instant::now();
    let mut results = Vec::new();
    let mut success = true;

    for layer in layers {
        let res = execute_layer_with_env(layer, cwd, &[(VERIFY_ACTIVE_ENV_VAR, "1")]).await;
        results.push(res.clone());

        if !res.passed && layer.requirement == LayerRequirement::Required && !layer.optional {
            success = false;
            break;
        }
    }

    let total_duration = overall_start.elapsed().as_secs_f64();
    GauntletReport::new(success, results, total_duration)
}
