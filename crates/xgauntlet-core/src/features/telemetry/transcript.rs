//! Local JSONL transcript parsing for accurate session turn and context token telemetry.

use std::fs;
use std::path::Path;

use super::session::estimate_tokens_from_chars;

/// Compact snapshot derived from a local harness JSONL transcript file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TranscriptSnapshot {
    pub turns_count: usize,
    pub payload_bytes: usize,
    pub context_tokens: usize,
}

fn json_value_char_len(val: &serde_json::Value) -> usize {
    match val {
        serde_json::Value::String(s) => s.chars().count(),
        serde_json::Value::Null => 0,
        other => other.to_string().chars().count(),
    }
}

fn is_user_turn_step(val: &serde_json::Value) -> bool {
    let type_match = val
        .get("type")
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case("USER_INPUT") || s.eq_ignore_ascii_case("user"))
        .unwrap_or(false);
    let role_match = val
        .get("role")
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case("user"))
        .unwrap_or(false);
    let source_match = val
        .get("source")
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case("USER_EXPLICIT"))
        .unwrap_or(false);
    type_match || role_match || source_match
}

fn is_model_transcript_step(val: &serde_json::Value) -> bool {
    let type_match = val
        .get("type")
        .and_then(|v| v.as_str())
        .map(|s| {
            s.eq_ignore_ascii_case("PLANNER_RESPONSE")
                || s.eq_ignore_ascii_case("assistant")
                || s.eq_ignore_ascii_case("model")
        })
        .unwrap_or(false);
    let role_match = val
        .get("role")
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case("assistant") || s.eq_ignore_ascii_case("model"))
        .unwrap_or(false);
    let source_match = val
        .get("source")
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case("MODEL"))
        .unwrap_or(false);
    type_match || role_match || source_match
}

fn extract_step_chars(val: &serde_json::Value) -> usize {
    let mut total = 0usize;
    for key in ["content", "thinking", "tool_calls", "output"] {
        if let Some(field) = val.get(key) {
            total += json_value_char_len(field);
        }
    }
    total
}

fn extract_context_tokens_from_step(val: &serde_json::Value) -> Option<usize> {
    let source = val.get("usage").unwrap_or(val);
    let input = source.get("input_tokens").and_then(|v| v.as_u64())?;
    let cache_read = source
        .get("cache_read_tokens")
        .or_else(|| source.get("cache_read_input_tokens"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    Some(input.saturating_add(cache_read) as usize)
}

/// Parses a local JSONL transcript file into user turns, payload chars, and latest context tokens.
///
/// Prefers explicit `USER_INPUT` counts over internal `PLANNER_RESPONSE` tool steps and prefers
/// the latest `input_tokens + cache_read_tokens` reading over character-length heuristics.
pub(crate) fn parse_transcript_snapshot(transcript_path: &Path) -> Option<TranscriptSnapshot> {
    if !transcript_path.is_file() {
        return None;
    }
    let content = fs::read_to_string(transcript_path).ok()?;
    let mut user_turns = 0usize;
    let mut model_steps = 0usize;
    let mut model_chars = 0usize;
    let mut total_json_lines = 0usize;
    let mut all_chars = 0usize;
    let mut last_context_tokens: Option<usize> = None;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
            total_json_lines += 1;
            let step_chars = extract_step_chars(&val);
            all_chars += step_chars;
            if is_user_turn_step(&val) {
                user_turns += 1;
            }
            if is_model_transcript_step(&val) {
                model_steps += 1;
                model_chars += step_chars;
            }
            if let Some(ctx) = extract_context_tokens_from_step(&val) {
                last_context_tokens = Some(ctx);
            }
        }
    }

    if total_json_lines == 0 {
        return None;
    }

    let turns_count = if user_turns > 0 {
        user_turns
    } else if model_steps > 0 {
        model_steps
    } else {
        total_json_lines
    };
    let payload_bytes = if all_chars > 0 {
        all_chars
    } else {
        model_chars
    };
    let context_tokens =
        last_context_tokens.unwrap_or_else(|| estimate_tokens_from_chars(payload_bytes));

    Some(TranscriptSnapshot {
        turns_count,
        payload_bytes,
        context_tokens,
    })
}
