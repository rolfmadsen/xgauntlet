//! Google Antigravity IDE vertical slice harness adapter.
//!
//! Translates Google Antigravity IDE tool calls and lifecycle hooks into
//! canonical gauntlet operations and enforces fail-closed policy gates.

use serde::Deserialize;
use serde_json::Value;
use std::fs;
use std::path::Path;

use crate::features::adapters::models::{
    evaluate_invocation_in_workspace, AdapterHookVerdict, AdapterValidationResult, HarnessAdapter,
    NormalizedToolCall,
};
use crate::features::policy::ToolActionType;

pub mod hud;
pub mod telemetry;
pub mod validation;
pub mod workspace;

pub use telemetry::{
    extract_telemetry_state_key, prepare_pre_invocation_payload,
    should_suppress_duplicate_telemetry,
};
pub use validation::VALID_ANTIGRAVITY_EVENTS;
pub use workspace::resolve_effective_workspace;

/// Canonical command string for the Antigravity PreInvocation telemetry hook (single source of truth).
pub const CANONICAL_PRE_INVOCATION_CMD: &str = "xgauntlet telemetry --format antigravity-hook";

/// Alias for the canonical Antigravity PreInvocation command.
pub const ANTIGRAVITY_PRE_INVOCATION_CMD: &str = CANONICAL_PRE_INVOCATION_CMD;

/// Tolerant optional subagent metadata extracted from Antigravity hook stdin payloads.
///
/// Antigravity's documented `PreToolUse` protojson schema currently emits only common fields
/// (`conversationId`, `workspacePaths`, `transcriptPath`, `artifactDirectoryPath`, `modelName`,
/// `lastUserInput`, `hookEventName`, `cwd`), `toolCall`, and `stepIdx`. This struct deserializes
/// optional subagent discriminator fields tolerantly so diagnostics and policy hooks automatically
/// surface subagent identity if Antigravity emits them now or in future releases.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct AntigravitySubagentMetadata {
    #[serde(alias = "agentType", alias = "agent_type")]
    agent_type: Option<String>,
    #[serde(alias = "subagentRole", alias = "subagent_role")]
    subagent_role: Option<String>,
    #[serde(alias = "isSubagent", alias = "is_subagent")]
    is_subagent: Option<bool>,
    #[serde(alias = "parentConversationId", alias = "parent_conversation_id")]
    parent_conversation_id: Option<String>,
}

impl AntigravitySubagentMetadata {
    fn from_payload(payload: &Value) -> Option<Self> {
        let parsed: Self = serde_json::from_value(payload.clone()).ok()?;
        let has_signal = parsed.is_subagent == Some(true)
            || parsed
                .agent_type
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || parsed
                .subagent_role
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || parsed
                .parent_conversation_id
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
        has_signal.then_some(parsed)
    }

    fn diagnostic_label(&self) -> String {
        if let Some(kind) = self
            .agent_type
            .as_deref()
            .or(self.subagent_role.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            kind.to_string()
        } else {
            "subagent".to_string()
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct AntigravityAdapter;

impl AntigravityAdapter {
    pub const CANONICAL_PRE_INVOCATION_CMD: &str = CANONICAL_PRE_INVOCATION_CMD;
    pub const ANTIGRAVITY_PRE_INVOCATION_CMD: &str = ANTIGRAVITY_PRE_INVOCATION_CMD;

    pub fn new() -> Self {
        Self
    }

    /// Resolves the true workspace directory from stdin hook payload, falling back to workspace or path ancestor traversal.
    pub fn resolve_effective_workspace(workspace: &Path, payload: &Value) -> std::path::PathBuf {
        workspace::resolve_effective_workspace(workspace, payload)
    }

    /// Synchronizes active task session telemetry and builds the canonical Antigravity `PreInvocation` payload.
    pub fn prepare_pre_invocation_payload(
        workspace: &Path,
        explicit_task: Option<&str>,
        stdin_json: Option<&Value>,
        raw_stdin: &str,
    ) -> Result<serde_json::Value, crate::features::tasks::TaskError> {
        telemetry::prepare_pre_invocation_payload(workspace, explicit_task, stdin_json, raw_stdin)
    }

    /// Formats the canonical Google Antigravity PreInvocation JSON payload on stdout with injectSteps.
    pub fn format_pre_invocation_payload(system_message: &str) -> serde_json::Value {
        if should_suppress_duplicate_telemetry(system_message) {
            return serde_json::json!({
                "injectSteps": []
            });
        }

        hud::format_pre_invocation_system_message(system_message, Some(system_message))
    }

    /// Formats TaskTelemetry into truthful model-injected telemetry context.
    pub fn format_ephemeral_telemetry(telemetry: &crate::features::tasks::TaskTelemetry) -> String {
        hud::format_ephemeral_telemetry(telemetry)
    }

    /// Renders the 5-line human-facing blockquote HUD card with clickable Markdown links.
    pub fn render_blockquote_hud(
        telemetry: &crate::features::tasks::TaskTelemetry,
        next_action: Option<&str>,
    ) -> String {
        hud::render_blockquote_hud(telemetry, next_action)
    }

    /// Generates or merges the PreInvocation and PreToolUse hook configuration for .agents/hooks.json.
    pub fn generate_hooks_json(existing_json: Option<&serde_json::Value>) -> serde_json::Value {
        let pre_tool_cmd = "xgauntlet hook antigravity";
        let pre_invocation_cmd = CANONICAL_PRE_INVOCATION_CMD;

        // Keep `"matcher": "*"` fail-closed: Antigravity RE2 regex lacks negative lookahead, so a
        // positive allowlist would fail-open on unknown/new/MCP mutating tools and bypass read_file
        // containment. Pure UI/control tools short-circuit in `is_fast_path_ui_control_tool`.
        // `timeout` is in seconds per Antigravity's hooks specification.
        let pre_tool_entry = serde_json::json!({
            "matcher": "*",
            "hooks": [
                {
                    "type": "command",
                    "command": pre_tool_cmd,
                    "timeout": 10
                }
            ]
        });

        let pre_invocation_entry = serde_json::json!({
            "type": "command",
            "command": pre_invocation_cmd
        });

        match existing_json {
            Some(existing) => {
                let mut root = match existing.as_object() {
                    Some(obj) => obj.clone(),
                    None => serde_json::Map::new(),
                };

                let group_key = if root.contains_key("xgauntlet") {
                    "xgauntlet".to_string()
                } else if root.contains_key("agent-gauntlet-gatekeeper") {
                    "agent-gauntlet-gatekeeper".to_string()
                } else if root.contains_key("gauntlet-gatekeeper") {
                    "gauntlet-gatekeeper".to_string()
                } else {
                    "xgauntlet".to_string()
                };

                let mut group = root
                    .get(&group_key)
                    .and_then(|v| v.as_object())
                    .cloned()
                    .unwrap_or_else(|| {
                        let mut m = serde_json::Map::new();
                        m.insert("enabled".to_string(), serde_json::Value::Bool(true));
                        m
                    });

                // Update PreToolUse
                let mut pre_tool_vec = group
                    .get("PreToolUse")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();

                let mut has_canonical_pre_tool = false;
                for item in pre_tool_vec.iter_mut() {
                    if let Some(hooks_arr) = item.get_mut("hooks").and_then(|h| h.as_array_mut()) {
                        for h in hooks_arr.iter_mut() {
                            if let Some(cmd_val) = h.get_mut("command") {
                                if let Some(cmd_str) = cmd_val.as_str() {
                                    if cmd_str.contains("xgauntlet hook antigravity") {
                                        has_canonical_pre_tool = true;
                                    } else if cmd_str.contains("agent_gauntlet")
                                        || cmd_str.contains("agent-gauntlet")
                                    {
                                        *cmd_val = serde_json::Value::String(
                                            "xgauntlet hook antigravity".to_string(),
                                        );
                                        has_canonical_pre_tool = true;
                                    }
                                }
                            }
                        }
                    }
                }

                if !has_canonical_pre_tool {
                    pre_tool_vec.push(pre_tool_entry);
                }
                group.insert(
                    "PreToolUse".to_string(),
                    serde_json::Value::Array(pre_tool_vec),
                );

                // Update PreInvocation: flat list of handlers, normalizing legacy grouped format
                let raw_pre_inv = group
                    .get("PreInvocation")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();

                let mut pre_inv_vec = Vec::new();
                let mut has_telemetry = false;

                for item in raw_pre_inv {
                    if let Some(hooks_arr) = item.get("hooks").and_then(|h| h.as_array()) {
                        for h in hooks_arr {
                            if let Some(cmd) = h.get("command").and_then(|c| c.as_str()) {
                                if cmd.contains("xgauntlet telemetry")
                                    || cmd.contains("agent_gauntlet telemetry")
                                {
                                    if !has_telemetry {
                                        pre_inv_vec.push(pre_invocation_entry.clone());
                                        has_telemetry = true;
                                    }
                                } else {
                                    let mut flat_h = h.clone();
                                    if let Some(obj) = flat_h.as_object_mut() {
                                        obj.remove("matcher");
                                    }
                                    pre_inv_vec.push(flat_h);
                                }
                            }
                        }
                    } else if let Some(cmd) = item.get("command").and_then(|c| c.as_str()) {
                        if cmd.contains("xgauntlet telemetry")
                            || cmd.contains("agent_gauntlet telemetry")
                        {
                            if !has_telemetry {
                                pre_inv_vec.push(pre_invocation_entry.clone());
                                has_telemetry = true;
                            }
                        } else {
                            pre_inv_vec.push(item);
                        }
                    } else {
                        pre_inv_vec.push(item);
                    }
                }

                if !has_telemetry {
                    pre_inv_vec.push(pre_invocation_entry);
                }
                group.insert(
                    "PreInvocation".to_string(),
                    serde_json::Value::Array(pre_inv_vec),
                );

                root.insert(group_key, serde_json::Value::Object(group));
                serde_json::Value::Object(root)
            }
            None => {
                let mut root = serde_json::Map::new();
                let mut group = serde_json::Map::new();
                group.insert("enabled".to_string(), serde_json::Value::Bool(true));
                group.insert(
                    "PreToolUse".to_string(),
                    serde_json::Value::Array(vec![pre_tool_entry]),
                );
                group.insert(
                    "PreInvocation".to_string(),
                    serde_json::Value::Array(vec![pre_invocation_entry]),
                );
                root.insert("xgauntlet".to_string(), serde_json::Value::Object(group));
                serde_json::Value::Object(root)
            }
        }
    }

    /// Scaffolds or updates .agents/hooks.json in the specified workspace with PreToolUse and PreInvocation hooks.
    pub fn scaffold_hooks(workspace: &Path) -> Result<std::path::PathBuf, std::io::Error> {
        let agents_dir = workspace.join(".agents");
        if !agents_dir.exists() {
            std::fs::create_dir_all(&agents_dir)?;
        }
        let hooks_path = agents_dir.join("hooks.json");
        let existing = if hooks_path.is_file() {
            let content = std::fs::read_to_string(&hooks_path)?;
            if content.trim().is_empty() {
                None
            } else {
                let val: serde_json::Value = serde_json::from_str(&content).map_err(|e| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!(
                            "Existing hooks configuration '{}' contains invalid JSON ({}). Manual remediation required before scaffolding to avoid data loss.",
                            hooks_path.display(),
                            e
                        ),
                    )
                })?;
                Some(val)
            }
        } else {
            None
        };
        let updated = Self::generate_hooks_json(existing.as_ref());
        let json_str = serde_json::to_string_pretty(&updated)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(&hooks_path, json_str + "\n")?;
        Ok(hooks_path)
    }

    /// Returns `true` strictly for non-mutating, non-filesystem Antigravity UI/control tools
    /// that can safely short-circuit before workspace resolution, disk reads, or WASM policy startup.
    pub fn is_fast_path_ui_control_tool(payload: &Value) -> bool {
        let (tool_name, args) = Self::extract_tool_name_and_args(payload);
        let name_lower = tool_name.to_ascii_lowercase();

        if matches!(
            name_lower.as_str(),
            "ask_question"
                | "enter_plan_mode"
                | "exit_plan_mode"
                | "list_plugin_accounts"
                | "search_marketplace"
                | "search_web"
                | "update_focus"
                | "update_steps"
        ) {
            return true;
        }

        if name_lower == "manage_task" {
            let action = args
                .get("Action")
                .or_else(|| args.get("action"))
                .and_then(|a| a.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            return matches!(action.as_str(), "list" | "status" | "kill");
        }

        false
    }

    fn extract_tool_name_and_args(payload: &Value) -> (String, Value) {
        let mut tool_name = String::new();
        let mut args = Value::Object(serde_json::Map::new());

        // 1. Canonical Antigravity PreToolUse payload format
        if let Some(tool_call) = payload.get("toolCall").and_then(|t| t.as_object()) {
            if let Some(name) = tool_call.get("name").and_then(|n| n.as_str()) {
                tool_name = name.trim().to_string();
            }
            if let Some(call_args) = tool_call
                .get("args")
                .or_else(|| tool_call.get("parameters"))
            {
                args = call_args.clone();
            }
        }
        // 2. Legacy / flat format
        else if let Some(name) = payload
            .get("tool_name")
            .or_else(|| payload.get("name"))
            .and_then(|n| n.as_str())
        {
            tool_name = name.trim().to_string();
            if let Some(input) = payload
                .get("parameters")
                .or_else(|| payload.get("args"))
                .or_else(|| payload.get("tool_input"))
            {
                args = input.clone();
            }
        }

        // 3. Fallback: parameters or args at top level
        if args.as_object().is_none_or(|o| o.is_empty()) {
            if let Some(p) = payload.get("parameters").or_else(|| payload.get("args")) {
                args = p.clone();
            }
        }

        (tool_name, args)
    }

    /// Wraps response output with the 5-line Markdown Blockquote HUD card.
    pub fn wrap_response(blockquote_hud: &str, body: &str) -> String {
        crate::features::adapters::wrap_response_with_hud(blockquote_hud, body)
    }
}

impl HarnessAdapter for AntigravityAdapter {
    fn name(&self) -> &'static str {
        "antigravity"
    }

    fn normalize_tool_call(&self, payload: &Value) -> NormalizedToolCall {
        let (tool_name, args) = Self::extract_tool_name_and_args(payload);

        let name_lower = tool_name.to_ascii_lowercase();

        if matches!(
            name_lower.as_str(),
            "run_command" | "bash" | "exec" | "command" | "execute_command"
        ) {
            let cmd = args
                .get("CommandLine")
                .or_else(|| args.get("command"))
                .or_else(|| args.get("cmd"))
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .trim()
                .to_string();

            return NormalizedToolCall {
                action_type: ToolActionType::ExecuteCommand,
                target_resource: cmd,
                raw_tool_name: tool_name,
                payload: args,
            };
        }

        if matches!(
            name_lower.as_str(),
            "write_to_file"
                | "replace_file_content"
                | "multi_replace_file_content"
                | "write_file"
                | "edit_file"
                | "create_file"
        ) {
            let target = args
                .get("TargetFile")
                .or_else(|| args.get("Path"))
                .or_else(|| args.get("path"))
                .or_else(|| args.get("file_path"))
                .or_else(|| args.get("target_file"))
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .trim()
                .to_string();

            return NormalizedToolCall {
                action_type: ToolActionType::WriteFile,
                target_resource: target,
                raw_tool_name: tool_name,
                payload: args,
            };
        }

        if matches!(
            name_lower.as_str(),
            "view_file"
                | "list_dir"
                | "grep_search"
                | "find_by_name"
                | "read_url_content"
                | "read_file"
        ) {
            let target = args
                .get("AbsolutePath")
                .or_else(|| args.get("Path"))
                .or_else(|| args.get("path"))
                .or_else(|| args.get("file_path"))
                .or_else(|| args.get("SearchPath"))
                .or_else(|| args.get("SearchDirectory"))
                .or_else(|| args.get("DirectoryPath"))
                .or_else(|| args.get("Url"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();

            return NormalizedToolCall {
                action_type: ToolActionType::ReadFile,
                target_resource: target,
                raw_tool_name: tool_name,
                payload: args,
            };
        }

        if matches!(
            name_lower.as_str(),
            "ask_question"
                | "enter_plan_mode"
                | "exit_plan_mode"
                | "list_plugin_accounts"
                | "search_marketplace"
                | "search_web"
                | "update_focus"
                | "update_steps"
        ) {
            return NormalizedToolCall {
                action_type: ToolActionType::ReadFile,
                target_resource: String::new(),
                raw_tool_name: tool_name,
                payload: args,
            };
        }

        if name_lower == "manage_task" {
            let action = args
                .get("Action")
                .or_else(|| args.get("action"))
                .and_then(|a| a.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();

            if matches!(action.as_str(), "list" | "status" | "kill") {
                return NormalizedToolCall {
                    action_type: ToolActionType::ReadFile,
                    target_resource: String::new(),
                    raw_tool_name: tool_name,
                    payload: args,
                };
            }
        }

        if let Some(classification) =
            crate::features::adapters::classify_delegation_tool(&tool_name, &args)
        {
            return NormalizedToolCall {
                action_type: ToolActionType::Delegate,
                target_resource: classification.to_string(),
                raw_tool_name: tool_name,
                payload: args,
            };
        }

        NormalizedToolCall {
            action_type: ToolActionType::Other,
            target_resource: String::new(),
            raw_tool_name: tool_name,
            payload: args,
        }
    }

    fn evaluate_invocation(&self, workspace: &Path, payload: &Value) -> AdapterHookVerdict {
        if Self::is_fast_path_ui_control_tool(payload) {
            return AdapterHookVerdict {
                allowed: true,
                decision: crate::features::policy::DecisionVerdict::Allow,
                reason: "Fast-path non-mutating Antigravity UI/control tool".to_string(),
                reason_code: Some(2000),
            };
        }
        let effective_ws = Self::resolve_effective_workspace(workspace, payload);
        evaluate_invocation_in_workspace(self, &effective_ws, payload)
    }

    fn validate_plugin(&self, plugin_dir: &Path) -> AdapterValidationResult {
        validation::validate_plugin(plugin_dir)
    }

    fn handle_hook(&self, workspace: &Path, stdin_content: &str) -> (i32, String) {
        let content = crate::features::adapters::clean_stdin(stdin_content);
        if content.is_empty() {
            let formatted_denial = "[XGAUNTLET POLICY BLOCKED] Tool: unknown | Task: NONE (Phase: SPEC) | Reason: Empty payload received on stdin | Recovery: Provide valid hook JSON on stdin".to_string();
            let res = serde_json::json!({
                "decision": "deny",
                "reason": formatted_denial,
                "system_instruction": formatted_denial
            });
            return (1, res.to_string());
        }

        let payload: Value = match serde_json::from_str(content) {
            Ok(v) => v,
            Err(e) => {
                let formatted_denial = format!("[XGAUNTLET POLICY BLOCKED] Tool: unknown | Task: NONE (Phase: SPEC) | Reason: Corrupt JSON payload on stdin: {e} | Recovery: Provide valid hook JSON on stdin");
                let res = serde_json::json!({
                    "decision": "deny",
                    "reason": formatted_denial,
                    "system_instruction": formatted_denial
                });
                return (1, res.to_string());
            }
        };

        let is_pre_invocation = payload
            .get("hookEventName")
            .and_then(|v| v.as_str())
            .map(|s| s.eq_ignore_ascii_case("PreInvocation"))
            .unwrap_or(false)
            || payload
                .get("event")
                .and_then(|v| v.as_str())
                .map(|s| s.eq_ignore_ascii_case("PreInvocation"))
                .unwrap_or(false)
            || payload
                .get("eventName")
                .and_then(|v| v.as_str())
                .map(|s| s.eq_ignore_ascii_case("PreInvocation"))
                .unwrap_or(false);

        if !is_pre_invocation && Self::is_fast_path_ui_control_tool(&payload) {
            return (0, serde_json::json!({ "decision": "allow" }).to_string());
        }

        let effective_ws = Self::resolve_effective_workspace(workspace, &payload);

        let hooks_path = effective_ws.join(".agents").join("hooks.json");
        if hooks_path.is_file() {
            if let Ok(content) = fs::read_to_string(&hooks_path) {
                if content.contains("\"agent-gauntlet-gatekeeper\"") {
                    eprintln!("⚠️ Legacy hook namespace 'agent-gauntlet-gatekeeper' detected in .agents/hooks.json. Run 'xgauntlet migrate' to upgrade.");
                }
            }
        }

        if is_pre_invocation {
            let out_payload = match Self::prepare_pre_invocation_payload(
                &effective_ws,
                None,
                Some(&payload),
                content,
            ) {
                Ok(p) => p,
                Err(_) => {
                    let idle =
                        crate::features::tasks::inspect_idle_workspace_telemetry(&effective_ws);
                    let sys = hud::format_idle_telemetry(&idle);
                    let banner = hud::render_idle_banner(&idle);
                    hud::format_pre_invocation_system_message(&sys, Some(&banner))
                }
            };
            let json_str = serde_json::to_string_pretty(&out_payload)
                .unwrap_or_else(|_| out_payload.to_string());
            return (0, json_str);
        }

        let verdict = evaluate_invocation_in_workspace(self, &effective_ws, &payload);
        if verdict.allowed {
            let res = serde_json::json!({
                "decision": "allow"
            });
            (0, res.to_string())
        } else {
            let tool_name = payload
                .get("toolCall")
                .and_then(|t| t.get("name"))
                .or_else(|| payload.get("tool_name"))
                .and_then(|n| n.as_str())
                .unwrap_or("unknown");

            let task_info =
                crate::features::tasks::inspect_task_telemetry(&effective_ws, None).ok();
            let task_id = task_info
                .as_ref()
                .map(|t| t.task_id.as_str())
                .unwrap_or("NONE");
            let phase = task_info
                .as_ref()
                .and_then(|t| t.phase.as_deref())
                .unwrap_or("SPEC");

            let subagent_meta = AntigravitySubagentMetadata::from_payload(&payload);
            let reason_with_context = match subagent_meta {
                Some(ref meta) => {
                    format!("{} [Subagent: {}]", verdict.reason, meta.diagnostic_label())
                }
                None => verdict.reason.clone(),
            };

            let recovery = crate::features::adapters::format_recovery_hint_for_workspace(
                &effective_ws,
                task_id,
                &verdict,
            );

            let formatted_denial = crate::features::adapters::format_policy_denial(
                tool_name,
                task_id,
                phase,
                &reason_with_context,
                &recovery,
            );

            let res = serde_json::json!({
                "decision": "deny",
                "reason": formatted_denial,
                "system_instruction": formatted_denial
            });

            (1, res.to_string())
        }
    }
}
