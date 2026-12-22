//! Compact failure-output summarization and task-scoped provenance merging (Task 124).

use sha2::{Digest, Sha256};

use super::provenance::{TestProvenanceEvidence, TestProvenanceStatus};

/// Maximum character length allowed for a single-line provenance failure summary.
pub const MAX_PROVENANCE_SUMMARY_CHARS: usize = 240;

/// Maximum number of provenance entries retained in `verification-report.json`.
pub const MAX_REPORT_PROVENANCE_ENTRIES: usize = 50;

const NOISY_PREFIXES: &[&str] = &[
    "Compiling ",
    "Checking ",
    "Downloading ",
    "Downloaded ",
    "Updating ",
    "Locking ",
    "Finished ",
    "Running ",
    "Blocking waiting",
    "warning:",
];

const DIAGNOSTIC_MARKERS: &[&str] = &[
    "error[",
    "error:",
    "panicked at",
    "assertion ",
    "FAILED",
    "FAIL:",
];

/// Returns `true` when two task identifiers refer to the same logical task.
pub fn same_task_id(a: &str, b: &str) -> bool {
    let a = a.trim();
    let b = b.trim();
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a == b || a.starts_with(&format!("{b}-")) || b.starts_with(&format!("{a}-")) {
        return true;
    }
    let a_prefix = a.split('-').next().unwrap_or("");
    let b_prefix = b.split('-').next().unwrap_or("");
    !a_prefix.is_empty() && a_prefix == b_prefix && a_prefix.chars().all(|c| c.is_ascii_digit())
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return text.chars().take(max_chars).collect();
    }
    let head: String = text.chars().take(max_chars - 3).collect();
    format!("{head}...")
}

/// Compacts raw multi-line test/compiler logs into a single-line summary bounded by
/// [`MAX_PROVENANCE_SUMMARY_CHARS`] characters while preserving concrete diagnostics.
pub fn summarize_failure_output(raw_output: &str, exit_code: Option<i32>) -> String {
    let trimmed = raw_output.trim();
    if trimmed.is_empty() {
        return format!(
            "Test layer failed with exit code {}",
            exit_code.unwrap_or(1)
        );
    }

    let lines: Vec<&str> = trimmed.lines().collect();
    let line_count = lines.len();
    let is_multiline = line_count > 1 || raw_output.contains('\n') || raw_output.contains('\r');

    let is_noisy = |line: &str| {
        let t = line.trim();
        NOISY_PREFIXES.iter().any(|p| t.starts_with(p))
    };

    let selected = lines
        .iter()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && DIAGNOSTIC_MARKERS.iter().any(|m| l.contains(m)))
        .or_else(|| {
            lines
                .iter()
                .map(|l| l.trim())
                .find(|l| !l.is_empty() && !is_noisy(l))
        })
        .or_else(|| lines.iter().map(|l| l.trim()).find(|l| !l.is_empty()))
        .unwrap_or(trimmed);

    let headline = collapse_whitespace(selected);
    if !is_multiline && headline.chars().count() <= MAX_PROVENANCE_SUMMARY_CHARS {
        return headline;
    }

    let suffix = format!(
        " ({line_count} lines, {} bytes; see failure_digest)",
        raw_output.len()
    );
    let suffix_len = suffix.chars().count();
    if suffix_len >= MAX_PROVENANCE_SUMMARY_CHARS {
        return truncate_chars(&headline, MAX_PROVENANCE_SUMMARY_CHARS);
    }

    let available = MAX_PROVENANCE_SUMMARY_CHARS - suffix_len;
    let compact_head = truncate_chars(&headline, available);
    format!("{compact_head}{suffix}")
}

/// Ensures a provenance entry has a SHA-256 `failure_digest` and a bounded single-line `failure_output`.
pub fn compact_provenance_entry(entry: &mut TestProvenanceEvidence) {
    if entry.failure_digest.is_empty() && !entry.failure_output.is_empty() {
        entry.failure_digest = format!(
            "{:x}",
            Sha256::digest(entry.failure_output.trim().as_bytes())
        );
    }
    if entry.failure_output.contains('\n')
        || entry.failure_output.contains('\r')
        || entry.failure_output.chars().count() > MAX_PROVENANCE_SUMMARY_CHARS
    {
        entry.failure_output = summarize_failure_output(&entry.failure_output, None);
    }
}

/// Merges freshly collected provenance entries with existing report entries scoped strictly to `task_id`.
///
/// Entries are ordered chronologically (oldest first, newest last): existing task-owned entries
/// come first, freshly collected entries follow, and duplicates are moved/replaced at the newest
/// position. Historical entries from other tasks are discarded, oversized `failure_output` logs
/// are compacted with SHA-256 digests preserved, and the total retained list is capped at
/// [`MAX_REPORT_PROVENANCE_ENTRIES`] by dropping the oldest entries from the front.
pub fn merge_task_test_provenance(
    task_id: &str,
    report_task_id: &str,
    existing: Option<Vec<TestProvenanceEvidence>>,
    collected: Vec<TestProvenanceEvidence>,
    include_existing_legacy_red: bool,
) -> Option<Vec<TestProvenanceEvidence>> {
    let mut merged: Vec<TestProvenanceEvidence> = Vec::new();
    let stamp = (!task_id.trim().is_empty()).then(|| task_id.to_string());

    if let Some(existing_list) = existing {
        for mut entry in existing_list {
            let owned_by_task = match entry.task_id.as_deref() {
                Some(entry_tid) => same_task_id(entry_tid, task_id),
                None => same_task_id(report_task_id, task_id),
            };
            if !owned_by_task {
                continue;
            }
            if !include_existing_legacy_red
                && entry.task_id.is_none()
                && entry.status == TestProvenanceStatus::RedCheckpointVerified
            {
                continue;
            }
            compact_provenance_entry(&mut entry);
            if entry.task_id.is_none() {
                entry.task_id = stamp.clone();
            }
            merged.retain(|m| m.test_identifier != entry.test_identifier);
            merged.push(entry);
        }
    }

    for mut entry in collected {
        compact_provenance_entry(&mut entry);
        if entry.task_id.is_none() {
            entry.task_id = stamp.clone();
        }
        merged.retain(|m| m.test_identifier != entry.test_identifier);
        merged.push(entry);
    }

    if merged.len() > MAX_REPORT_PROVENANCE_ENTRIES {
        let drop_count = merged.len() - MAX_REPORT_PROVENANCE_ENTRIES;
        merged.drain(0..drop_count);
    }

    if merged.is_empty() {
        None
    } else {
        Some(merged)
    }
}
