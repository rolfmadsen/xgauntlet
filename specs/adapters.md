# Living Feature Specification: `adapters`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/adapters/`  
**Type**: `Stateless Multi-Harness Adapter & Hook Normalization Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0004](../docs/adr/0004-harness-adapter-slices.md), [ADR 0006](../docs/adr/0006-multi-harness-policy-adapter-contract.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md), [ADR 0014](../docs/adr/0014-worktree-isolated-multi-agent-and-subagent-supervision.md)

---

## 🎯 Purpose & Capability Boundary
The `adapters` feature translates vendor-specific AI harness tool payloads, lifecycle hooks, and plugin manifests into canonical xGauntlet `CapabilityRequest` operations and fail-closed `AdapterHookVerdict` decisions across all supported harnesses:
- **Antigravity (`antigravity/`)**: `PreToolUse` gatekeeper normalization (incl. tolerant `#[serde(default)]` deserialization of optional subagent identity metadata when present; empirically, Antigravity's current protojson `PreToolUse` stdin only emits common fields `conversationId`, `workspacePaths`, `transcriptPath`, `artifactDirectoryPath`, `modelName`, `lastUserInput`, `hookEventName`, `cwd` plus `toolCall` and `stepIdx`; fail-closed `"matcher": "*"` with `timeout: 10` seconds per Antigravity hooks spec because RE2 lacks negative lookahead; zero-I/O/zero-WASM `is_fast_path_ui_control_tool` short-circuit in both `handle_hook` and `evaluate_invocation` strictly for non-mutating UI/control tools `ask_question`, `enter_plan_mode`, `exit_plan_mode`, `list_plugin_accounts`, `search_marketplace`, `search_web`, `update_focus`, `update_steps`, and `manage_task` `list|status|kill`, while keeping `manage_task(send_input)`, filesystem/shell calls, and unknown tools fail-closed through WASM policy at `4038`), target-matched multi-root `workspacePaths` resolution (`resolve_effective_workspace_for_target` for `ReadFile`/`WriteFile` with full `EnforcementContext` isolation and `handle_hook`/`evaluate_invocation` parity), `PreInvocation` `systemMessage` + `metadata.user_markdown` Start-HUD with Smart Kadence (`hud.rs`, plus one-shot compact 1-line `metadata.user_markdown` escalation when `SessionHealth` crosses into `Saturated` or `Critical` during `invocationNum > 1` and explicit task-boundary stop directives for the model) and Read-Only `Task: NONE` banner, `wrap_response` blockquote HUD (incl. `🗺️ [Arch]` scoped diagram link), and `.agents/hooks.json` / plugin scaffolding & validation (`SessionStart`, `rules/AGENTS.md` / `rules/GEMINI.md` without YAML frontmatter and 24,000-byte cap warning).
- **Visual Diagram**: [docs/architecture/adapters.md](../docs/architecture/adapters.md) • [Full Architecture](../architecture.md)
- **Claude Code (`claude_code/`)**: `PreToolUse` / `PostToolUse` hook contract, tool payload normalization, and `.claude/settings.json` scaffolding.
- **OpenAI Codex (`codex/`)**: `PreToolUse` / `PostToolUse` hook contract, function/patch normalization, and `.codex/hooks.json` scaffolding.
- **Mistral Vibe (`mistral/`)**: `pre_tool` / `post_tool` TOML hook contract and tool payload normalization.
- **Shared Adapter Contract (`models.rs`, `workspace.rs`, `delegation.rs`)**: Payload-aware git worktree resolution (`resolve_effective_workspace` verifying matching git common-dir for all harnesses, plus `resolve_effective_workspace_for_target` for Antigravity multi-root `workspacePaths` with primary anchoring, root/`$HOME` exclusion, `is_valid_workspace || .git` qualification, and `symlink_metadata()` dangling/escape rejection), unified multi-harness agent delegation classification (`classify_delegation_tool` → `ToolActionType::Delegate`), path sanitization (`WorkspaceRelativePath`), trusted `EnforcementContext` derivation, stale `.xgauntlet/active_task` recovery hints (`format_recovery_hint_for_workspace` and `PreInvocation` HUD diagnostics), actionable reason-specific recovery hints (`4033`/`4038`/`4039`/`4041`), and embedded WASM policy evaluation permitting composable read-only inspection (`ls`, `grep`, `rg`, `wc`, `head`, `tail`, `stat`, `file`, `sort`/`tree`/`uniq`/`find` without write/exec flags, `cut`, `tr`, `jq`, read-only `git`, read-only `xgauntlet`, and safe `|`/`&&`/`;` compositions) plus read-only task inspection (`status`, `telemetry`, `task list|status`) under `Task: NONE` while unconditionally denying agent `task bind`/`unbind` and direct `.xgauntlet/active_task` mutations as human-only (`4041`).

## 🚫 Invariants
- Never trust caller-supplied authority parameters (`has_active_task`, `read_only`, `allowed_scopes`) from hook payloads ([ADR 0006](../docs/adr/0006-multi-harness-policy-adapter-contract.md)).
- Always fail closed on empty, malformed, or unrecognized tool payloads (`ToolActionType::Other` → `4038`).
- Never resolve workspace boundaries outside valid repository/worktree roots or allow `..` traversal escapes.
- Keep `PreToolUse` hook evaluation sub-5ms without background daemons or network calls.

## 📋 Relaterede Tasks
- [Task 088: Worktree-Isolated Multi-Agent & Subagent Supervision](../tasks/archive/088-worktree-isolated-multi-agent-supervision.md)
- [Task 093: Multi-Agent Worktree Workflow, Coexistence Policy & Runtime/Evidence Hygiene](../tasks/archive/093-multi-agent-worktree-and-runtime-hygiene.md)
- [Task 094: Cockpit HUD Truthfulness, Session Resolution & Antigravity Start-HUD Cadence](../tasks/archive/094-cockpit-hud-truthfulness-and-cadence.md)
- [Task 095: 1-Klik Mermaid DX, Feature-Scoped Diagrammer, Pele Viewer & HUD Links](../tasks/archive/095-mermaid-dx-markdown-scope-and-pele-viewer.md)
- [Task 100: Auto-unbind done active_task and prevent hook deadlock on Task NONE](../tasks/archive/100-auto-unbind-done-task-and-avoid-hook-deadlock.md)
- [Task 104: Ergonomisk read-only policy for subagenter og Task: NONE i Antigravity PreToolUse-hook](../tasks/archive/104-antigravity-subagent-read-only-policy.md)
- [Task 108: Human-Only task bind/unbind Policy & Safe Primary Checkout Fallback](../tasks/archive/108-human-only-task-bind-and-safe-primary-fallback.md)
- [Task 109: Sikker Multi-Root Workspace-Opløsning for Antigravity workspacePaths](../tasks/archive/109-multi-root-workspace-resolution-for-antigravity.md)
- [Task 110: Bundle Global Plugin rules/AGENTS.md & Slim Repo-Local AGENTS.md](../tasks/archive/110-bundle-global-plugin-rules-agents-md.md)
- [Task 111: Antigravity UI/Control Tool Allowlist & Checkpoint Stdout Hygiene](../tasks/archive/111-antigravity-ui-control-allowlist-and-checkpoint-stdout-hygiene.md)
- [Task 116: Session Saturation Visibility, Accurate Telemetry & Mid-Task Handoff Boundaries](../tasks/archive/116-session-saturation-visibility-and-handoff-boundaries.md)
- [Task 124: Bounded Evidence Reports & PreToolUse Matcher Hygiene](../tasks/archive/124-bounded-evidence-reports-and-pretooluse-matcher-hygiene.md)
