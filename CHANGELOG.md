# Changelog

All notable changes to the `xGauntlet` project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

## [0.19.1] - 2026-12-22

### 🐛 Fixed
- **Read-Only `topology` Policy, Chronological Provenance Order & `verify --layer` (`Task 132`, `crates/gauntlet-policy-engine`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Allowed read-only `xgauntlet topology` subcommands (`outline`, `find`, `blast-radius`, `path`, `inspect`, `ascii`, `neighbors`, `--help`) for `xgauntlet`, `npx xgauntlet`, and `cargo run -p xgauntlet-cli --` in `Task: NONE` (Read-Only) mode while keeping mutating subcommands/flags (`export`, `open`, `scan`, `-o`, `--out`, `--output`, `--save`, `--write`) denied fail-closed (`4033`) with updated denial/recovery text and rebuilt `gauntlet_policy.wasm`.
  - Fixed chronological ordering in `merge_task_test_provenance` (existing entries first, freshly collected entries last, updated duplicates moved to the newest position) so the 50-entry cap drops the oldest entries and `evidence.md` displays the latest 25.
  - Enabled `xgauntlet verify --layer <name>` to execute the selected layer diagnostically (`save_evidence = false`) even when acceptance criteria (`- [ ]`) remain unchecked, while preserving fail-fast `[INCOMPLETE]` for full `xgauntlet verify`.

### 🛠️ Tooling & CI
- **CI Tag-Trigger Deduplication & Dependency Maintenance (`.github/workflows/ci.yml`, `Cargo.lock`)**:
  - Removed the redundant `tags: ['v*.*.*']` push trigger from `.github/workflows/ci.yml` (already invoked by `.github/workflows/release.yml` via `workflow_call`) to prevent duplicate 4-OS CI matrices competing for GitHub Actions runners during tag releases.
  - Updated yanked `serde` and `pin-project-lite` versions in `Cargo.lock`.

## [0.19.0] - 2026-12-22

### 🚀 Added & Enhanced
- **Polyglot Topology Navigation — Path-Unique Graph, Line Spans, `find` & `outline` (`Task 131`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`, `.agents/`)**:
  - Replaced stem-based module IDs with normalized path-unique module IDs across Rust, TypeScript/JS, Python, Go, and Java (eliminating file overwrites on duplicate stems like `mod.rs`, `models.rs`, `index.ts`, `__init__.py`).
  - Added deterministic polyglot internal import resolution (`import_resolver.rs`) and modularized `features/topology/` (`rust_parser.rs`, `polyglot_parser.rs`, `query.rs`) within ADR 0015 structural limits.
  - Recorded 1-indexed `start_line..=end_line` spans and concise signatures on symbols (preserving duplicate method names such as multiple `fn fmt`), added path/directory/alias resolution to `blast-radius` and `path`, added token-compact `xgauntlet topology find <symbol>` and `xgauntlet topology outline <path-or-dir>` CLI commands, and integrated navigation guidance into bundled `AGENTS.md` and `spec`/`tdd`/`diagnose` skills.
- **Atomic Checkpoint Scope Check & Verify Pipeline Hygiene (`Task 123`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Validated working-tree scope *before* `git add` in `checkpoint` so `.git/index` is never left dirty on `ScopeViolation`.
  - Synchronized `architecture.mermaid`, `architecture.md`, and `docs/architecture/*.md` *before* `manifest_pre` in `verify` so verification never makes its own evidence stale.
  - Made `verify` fail fast as `[INCOMPLETE]` without running layers when `- [ ]` criteria remain unchecked (override via `--allow-incomplete`), injected `XGAUNTLET_VERIFY_ACTIVE=1` into child layer environments, and surfaced non-blocking shift-left `check-architecture` warnings (incl. `StructuralGodFileDetected`) in `checkpoint --phase green`/`refactor`.
- **Bounded Evidence Reports & Antigravity `PreToolUse` Hygiene (`Task 124`, `crates/xgauntlet-core`, `.agents/`)**:
  - Scoped `test_provenance` in `verification-report.json` to the current task (max 50 entries) and replaced raw multi-line logs in `failure_output` with a single-line summary (`<= 240` chars) paired with SHA-256 `failure_digest`.
  - Rendered windowed views in `evidence.md` (latest 20 lineage / 25 provenance entries with total count and chain anchor digest) while preserving the full cryptographically chained `SessionLineageTrail` in `verification-report.json`.
  - Added a zero-WASM fast-path for non-mutating Antigravity UI/control tools in `PreToolUse` (keeping filesystem, shell, and unknown tools fail-closed through WASM) and aligned `.agents/hooks.json` / plugin `hooks.json` timeout (`5000` -> `10` seconds).
- **Session Saturation Visibility, Calibrated Telemetry & Mid-Task Handoff (`Task 116`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`, `.agents/`)**:
  - Extracted transcript parsing to `telemetry/transcript.rs` counting real `USER_INPUT` turns and `input_tokens + cache_read_tokens` (adding `Critical` threshold at `>= 300k`), added one-shot inline Antigravity `PreInvocation` saturation escalation during tool loops, refined cockpit freshness and OOS hygiene for `tasks/*.md`, expanded `xgauntlet status` (`--workspace`, `--json`) with a compact cockpit overview, and introduced state-aware `⏸️ SESSION PAUSE & HANDOFF` vs. `🏁 SESSION HANDOFF` cards.

### 🐛 Fixed
- **Cross-Platform Integration Test Probe & CRLF Parity (`Task 125`, `Task 126`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`, `CODING_STANDARDS.md`)**:
  - Replaced all 18 Windows `cmd /C` test layer commands across 6 integration test files with a shared zero-dependency Node test probe (`crates/xgauntlet-core/tests/fixtures/test_probe.mjs`) and shared `common/mod.rs` git-init helper (`core.autocrlf = false`), added a mechanical `cmd /C` prohibition in `cross_platform_ci_parity_test.rs`, and documented the invariant in `CODING_STANDARDS.md`.

### 🛠️ Tooling & CI
- **GitHub Actions Node 24 Runtime Upgrade (`Task 127`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`)**:
  - Upgraded `actions/checkout` and `actions/setup-node` (`node-version: 22`) to `v6` and SHA-pinned `Swatinem/rust-cache` to `v2.9.3` (`d1527c8f67ef9af357290475d4af4b0fab8f12e0`), locked with regression checks in `cross_platform_ci_parity_test.rs` and `packages/cli/test/workflow_billing.test.js`.

### 📚 Documentation
- **Public Documentation Sync & Runtime Sequence Diagram (`Task 128`, `Task 129`, `README.md`, `packages/cli/README.md`, `CHANGELOG.md`)**:
  - Synchronized public documentation with v0.18.x capabilities and added an end-to-end runtime sequence diagram to `README.md`.

## [0.18.3] - 2026-12-13

### 🐛 Fixed
- **Windows `cmd /C` Quoted Redirection in Verification Counter Tests (`Task 122`, `crates/xgauntlet-cli`, `crates/xgauntlet-core`)**:
  - Replaced inline Windows `cmd /C echo x>>"..."` test layer commands (which Rust's Windows `Command::args` escapes with `\"`, causing `cmd.exe` redirection failure) with a sidecar `bump.cmd` script (`@echo x>>"%~dp0runs.txt"`) invoked via `['cmd', '/C', 'call', '<script>']` across `cli_args_test.rs` and `rust_build_and_verification_dx_test.rs`.
  - Added a mechanical source-tree invariant in `cross_platform_ci_parity_test.rs` forbidding embedded-quote `echo x>>"` inside `cmd /C` test commands and surfaced full `stdout` diagnostics in `test_checkpoint_done_force_verify_flag_forces_rerun`.

## [0.18.2] - 2026-12-13

### 🐛 Fixed
- **Cross-Platform CI Parity & TOML Command Escape Parsing (`Task 121`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Fixed `parse_str_list` and `serialize_config_toml` in `crates/xgauntlet-core/src/features/config/loader.rs` to properly unescape/escape `\"` and `\\` inside double-quoted TOML arrays while keeping single-quoted TOML literal strings verbatim, fixing broken Windows `cmd /C` redirection parsing in `gauntlet.toml`.
  - Fixed Windows `cmd.exe` `for /L ... & exit /b 1` precedence bugs in `cli_args_test.rs` and `gauntlet_runner_test.rs`, switched Windows file-redirection test commands to native backslashes inside TOML literal strings (`cli_args_test.rs`, `rust_build_and_verification_dx_test.rs`), and stripped Windows `\\?\` verbatim prefixes before `git worktree add` in `task_108_human_only_bind_and_fallback_test.rs`.
  - Hardened `test_verify_timeout_margin_warning_at_85_percent` in `cli_args_test.rs` with generous cross-platform timing windows (`3.00s`/`sleep 2.70` on Unix and `3.45s`/`ping -n 4` on Windows without PowerShell cold-start jitter).

## [0.18.1] - 2026-12-13

### 🐛 Fixed
- **GitHub Actions CI Matrix Expression (`Task 120`, `.github/workflows/ci.yml`, `packages/cli/test/workflow_billing.test.js`)**:
  - Removed invalid `matrix.os` reference from job-level `jobs.test.if` (which caused GitHub Actions YAML validation failure `Unrecognized named-value: 'matrix'` across both `CI` and `Release & Distribution Pipeline`) and replaced it with a valid `fromJSON(...)` expression in `strategy.matrix.os` preserving Linux-only PR runs and full 4-OS runs on `main`, tags, and `workflow_call`.
  - Hardened `packages/cli/test/workflow_billing.test.js` to explicitly forbid `matrix.` inside job-level `if:` conditions and validate both JSON matrix branches.

## [0.18.0] - 2026-11-29

### 🚀 Added & Enhanced
- **Rust Build & Verification DX (`Task 118`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - **Manifest-Digest Reuse in `checkpoint --phase done` & Default `save_evidence`**: `checkpoint --phase done` now reuses a fresh `PASSED` or `PARTIAL` `verification-report.json` when all mandatory layers passed, `unresolved_criteria` is empty, `source_manifest_digest_pre == source_manifest_digest_post`, and strict `verify_workspace_state_match` (`source_manifest_digest_post`, `config_digest`, `policy_digest`, `task_digest`) plus full-layer `check_definitions_digest` match (with `--force-verify` for forced full re-runs). Full `xgauntlet verify` (without `--layer`) now defaults `save_evidence` to `gauntlet.toml` (`save_evidence = true`) with `--no-save` for dry runs and preserved `--save`.
  - **Single-Binary Rust Test-Harness Discovery**: Scoped preflight (`RED`/`GREEN`/`REFACTOR`) now recognizes `tests/<harness>.rs`, `tests/<harness>/main.rs`, and `tests/<harness>_acceptance.rs` harnesses, passes `<submodule>::` filters (omitting `main::` on the harness entrypoint), propagates layer `timeout_seconds`, and prioritizes explicit `[[test]]` targets in `Cargo.toml`.
  - **Proactive `build.rs` Guard**: `xgauntlet check-architecture` (CLI + JSON `notices`) and `xgauntlet verify` (early `stderr` warning when `!json`) detect Rust `build.rs` scripts (root or workspace crates) missing `cargo:rerun-if-changed` / `cargo::rerun-if-changed` outside comments to prevent full Cargo rebuilds when xGauntlet writes `evidence.md`, `verification-report.json`, or `tasks/*.md`.
  - **Compile-Timeout vs. Hanging Test-Timeout Diagnosis**: `DiagnosticParser` now classifies `exit 124` timeouts chronologically between active compilation/linking/file-lock (`Compiling ...`, `Checking ...`, `Building ...`, `Linking ...`, `Blocking waiting for file lock`) and test execution (`running N test`, `Running unittests`), surfacing actionable remediation hints (`timeout_seconds`, `cargo test --no-run`, single-binary harness, `build.rs`).

## [0.17.0] - 2026-11-28

### 🚀 Added & Enhanced
- **Deterministic Structural God-File Detection (`Task 114`, `ADR 0015`, `crates/xgauntlet-core`, `crates/gauntlet-policy-engine`, `crates/xgauntlet-cli`)**:
  - Added a zero-dependency polyglot structural scanner calculating Production SLOC (excluding blank lines, comments, Python docstrings, and Rust `#[cfg(test)]` blocks), Internal Import Fan-Out, and LCOM4 Cohesion Clusters across Rust, TypeScript/JS, Python, Go, and Java.
  - Enforced the composite AND-gate (`max_production_sloc = 400` AND [`max_internal_imports = 10` OR `max_cohesion_clusters = 3`]) alongside preserved raw `max_file_lines = 800`, explicit ADR 0015 god-file ratchets, and dogfooding in `gauntlet.toml`.
  - Decomposed `crates/gauntlet-policy-engine/src/command.rs`, `crates/xgauntlet-cli/src/render.rs`, and `crates/xgauntlet-cli/src/checkers.rs` into domain-aligned submodules so the entire workspace passes with zero structural god-file violations.
- **Verify `[INCOMPLETE]` Reasons, Timeout/Failure Tail-Logs & 85% Margin Warning (`Task 113`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Prints concrete `unresolved_criteria` when `xgauntlet verify` yields `INCOMPLETE` (plus an early warning if criteria remain unchecked).
  - Streams child stdout/stderr continuously into `.xgauntlet/logs/` so both failures and timeouts (`exit 124`) retain output and display the last ~25–30 lines + log path, warns at `>= 85%` of `timeout_seconds`, and uses configured layer counts in `Invariants: X/Y`.
- **Bundled Global Plugin `rules/AGENTS.md` & `--standalone` Init (`Task 110`, `crates/xgauntlet-core`, `.agents/`)**:
  - Bundled global `rules/AGENTS.md` in the xGauntlet plugin installer and slimmed repo-local `.agents/AGENTS.md` while adding `--standalone` support to `xgauntlet init`.
- **Secure Multi-Root Workspace Resolution & Antigravity Hook Hardening (`Task 106`, `Task 109`, `Task 111`, `crates/xgauntlet-core`)**:
  - Extended `resolve_effective_workspace` for safe multi-root `workspacePaths` resolution in Antigravity, allowlisted non-mutating UI/control tools (`enter_plan_mode`, `update_focus`, `update_steps`, `manage_task` list/status/kill), and removed raw 40-char git SHA leaks from checkpoint stdout.
- **Unpinned Plugin Hook Paths & Extended `doctor` Drift Diagnostics (`Task 107`, `crates/xgauntlet-core`)**:
  - Avoids version-pinned `~/.cache/xgauntlet/vX.Y.Z/` paths in `plugin install` and expands `xgauntlet doctor` to detect plugin drift, duplicate hooks, stale `.xgauntlet/active_task` bindings, and outdated HUD templates.

### 🔒 Security
- **Human-Only `task bind`/`unbind` Policy & Safe Primary Checkout Fallback (`Task 108`, `ADR 0014`, `crates/gauntlet-policy-engine`, `crates/xgauntlet-core`)**:
  - Blocked agent invocation of `xgauntlet task bind` and `task unbind` across `xgauntlet`, `npx`, `cargo run`, and `node` while keeping `task list`/`status` read-only and adding deterministic primary-checkout fallback for stale terminal task bindings.

### 🐛 Fixed
- **Deterministic Topology Mermaid Sorting & Write-If-Changed (`Task 112`, `crates/xgauntlet-core`)**:
  - Sorted AST-derived Mermaid fields, variants, and dependency edges deterministically via `BTreeMap`/`BTreeSet` and updated `architecture.mermaid`, `architecture.md`, and `docs/architecture/*.md` only on actual content changes.

## [0.16.3] - 2026-11-21

### 🚀 Added & Enhanced
- **Ergonomic Read-Only Policy for Subagents & `Task: NONE` (`Task 104`, `ADR 0014`, `crates/gauntlet-policy-engine`, `crates/xgauntlet-core`)**:
  - Expanded the `Task: NONE` read-only command allowlist with `wc`, `head`, `tail`, `stat`, `file`, `cut`, `tr`, `jq`, safe `find` (blocking `-delete`, `-exec*`, `-ok*`, `-fprint*`, `-fls`), safe `sort` (blocking `-o`/`--output`/`--compress-program`), safe `tree` (blocking `-o`/`--output`), safe `uniq` (blocking 2nd positional output file), read-only `git` (`ls-files`, `rev-parse`, read-only `branch`/`branch --list`, blocking `--output`/`--ext-diff`), and `xgauntlet --version`/`-V`/`--help`/`-h`.
  - Enabled fail-closed composition of read-only pipelines (`|`) and chains (`&&`, `;`) when every segment passes the read-only allowlist while continuing to reject redirections (`>`, `<`, `tee`), command substitution (`$(...)`/backticks), `||`, single `&`, wrappers (`xargs`, `env`, `eval`, `sh -c`, `bash -c`), and mutating commands.
  - Replaced generic `4033`/`4038`/`4039` denial messages with exact command/construct reasons and actionable `Recovery` hints (concrete single-line hint for newline injection, wrapper guidance for `xargs`/`env`/`bash -c`, and allowed read-only alternatives for `Task: NONE`), and added tolerant `#[serde(default)]` subagent metadata deserialization in `AntigravityAdapter`.
- **GitHub Actions Storage & Compute Optimization (`Task 103`, `.github/workflows/`, `Cargo.toml`)**:
  - Added `retention-days: 1` and an automatic `cleanup-artifacts` job to `.github/workflows/release.yml`, `[profile.release]` binary size optimization (`strip = "symbols"`, `lto = "thin"`, `codegen-units = 1`) in `Cargo.toml`, SHA-pinned `Swatinem/rust-cache` across CI/release workflows, Linux-only PR matrix runs (preserving full 4-OS matrix on `main`/tags), and grouped Dependabot schedules.

### 🔒 Security
- **Closed `git diff --output=...` Prefix Bypass (`Task 104`, `crates/gauntlet-policy-engine/src/lib.rs`)**:
  - Removed the redundant legacy `safe_prefixes` fallback so all commands are validated strictly through structured tokenization and per-flag checks in `is_safe_command_segment`.

## [0.16.2] - 2026-11-16

### 🐛 Fixed
- **Auto-Unbind Done `.xgauntlet/active_task` & Deadlock-Free `PreToolUse` on `Task: NONE` (`Task 100`, `crates/xgauntlet-core`, `crates/gauntlet-policy-engine`)**:
  - Added `unbind_active_task_if_matching` in `tasks/parser.rs` and wired it into `checkpoint/engine.rs` so `xgauntlet checkpoint --phase done` automatically removes `.xgauntlet/active_task` when it matches the completed task (while preserving the binding on checkpoint failure/rollback or mismatched explicit task IDs).
  - Preserved fail-closed task resolution in `resolve_active_task_path` (`ADR 0014`) while adding `StaleTaskBinding` diagnostics and exact `xgauntlet task unbind` / `xgauntlet task bind --task <id>` recovery hints across task resolution, `IdleWorkspaceTelemetry` (`cockpit.rs`), `PreInvocation` HUD (`hud.rs`), and `PreToolUse` denial messages (`stderr`) across all four harness adapters (`antigravity`, `claude_code`, `codex`, `mistral`).
  - Updated `crates/gauntlet-policy-engine/src/command.rs` and recompiled `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` so `status`, `telemetry`, `task list`, `task status`, `task unbind`, and `task bind` are permitted without an active task (`has_active_task: false`) across `xgauntlet`, `npx xgauntlet`, and `cargo run -p xgauntlet-cli --` without shell metacharacters.

## [0.16.1] - 2026-11-15

### 🐛 Fixed
- **Windows `git worktree add` Verbatim Path Failure (`Task 098`, `crates/xgauntlet-core/src/features/tasks/worktree.rs`, `crates/xgauntlet-cli/tests/worktree_cli_test.rs`)**:
  - Added `strip_windows_verbatim_prefix` and `normalize_git_path` to strip `\\?\` and `\\?\UNC\` extended-length prefixes returned by `std::fs::canonicalize()` before passing `primary_root` / `worktree_path` to `git worktree add` and `git worktree remove`, fixing Windows CI failure (`//?/C:/.../.git: Invalid argument`).

## [0.16.0] - 2026-11-15

### 🚀 Added & Enhanced
- **Multi-Agent Worktree Workflow, Coexistence & Runtime Hygiene (`Task 093`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Excluded `.xgauntlet/` and `.worktrees/` from `verify` manifests and `checkpoint` staging to guarantee clean working trees after `checkpoint --phase done`, isolated per-session telemetry under `.xgauntlet/sessions/`, extended branch/worktree resolution, and added opt-in coordinated inherit coexistence, shared `CARGO_TARGET_DIR`, and `xgauntlet worktree create`.
- **Cockpit HUD Truthfulness & Antigravity Smart Start-HUD (`Task 094`, `crates/xgauntlet-core`, `.agents/`)**:
  - Fixed `session_id`-aware lookup in `inspect_task_telemetry`, grounded Cockpit HUD telemetry in empirical signals (`VerificationFreshness`, Scope Hygiene out-of-scope dirty counts, `commits_ahead`), and upgraded Antigravity `PreInvocation` to `systemMessage` + `metadata.user_markdown` with Smart Kadence and a compact Read-Only `Task: NONE` banner.
- **1-Click Mermaid DX, Feature-Scoped Diagrams & Pele Integration (`Task 095`, `Task 096`, `crates/xgauntlet-core/src/features/topology/`, `docs/architecture/`)**:
  - Added auto-synced `architecture.md` and feature-scoped `docs/architecture/<feature>.md` slices (`xgauntlet topology export --feature <name>`), Zero-Daemon static HTML viewer (`xgauntlet topology open`) powered by `obsidianmd/pele` (`https://cdn.jsdelivr.net/npm/pele@1/dist/pele.js`), `🗺️ [Arch]` Cockpit HUD links, and deterministic 1-click `https://pele.run/playground#source=...` links (`pele_playground_url`).

### 🧹 Removed
- **Obsolete Root Docs (`Task 095`)**:
  - Removed legacy `README_OLD.md` and `ROADMAP.md` alongside obsolete governance test assertions.

## [0.15.1] - 2026-11-14

### 🐛 Fixed
- **Windows CLI 1 MiB Debug Stack Overflow (`Task 091`, `crates/xgauntlet-cli/src/main.rs`, `crates/xgauntlet-cli/src/handlers.rs`)**:
  - Replaced `#[tokio::main] async fn main()` with a synchronous `fn main()` that runs `Cli::parse()` and `dispatch_command()` on an explicit **8 MiB stack** worker thread, extracting heavy subcommand handlers (`check-attestation`, `verify`, `checkpoint`) into [crates/xgauntlet-cli/src/handlers.rs](crates/xgauntlet-cli/src/handlers.rs) and running async `verify`/`checkpoint` futures inside `run_async_on_large_stack`.
  - Resolves Windows CI failures (`rustc 1.100.0`) where unoptimized debug builds exceeded the 1 MiB Windows PE main-thread stack before printing `--help` or JSON output, verified down to 256 KB host stack (`prlimit --stack=262144`) and covered by `test_cli_check_attestation_help_within_1mb_stack_limit` in `crates/xgauntlet-cli/tests/check_attestation_test.rs`.
- **Workspace Manifest Cleanup (`Task 092`, `Cargo.toml`)**:
  - Removed unused `workspace.package.authors` and `workspace.dependencies.ed25519-dalek` entries flagged by `cargo 1.100.0`.

### 🛠️ Tooling & Dependencies
- **Dependabot Automation (`Task 092`, `.github/dependabot.yml`)**:
  - Added weekly Dependabot monitoring and PR automation for `cargo`, `npm`, and `github-actions`.

## [0.15.0] - 2026-11-14

### 🚀 Added & Enhanced
- **Worktree-Isolated Multi-Agent & Subagent Supervision (`Task 088`, `ADR 0014`, `wit/`, `crates/gauntlet-policy-engine`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - **Worktree-Local Active Task Binding:** Added `.xgauntlet/active_task` resolution priority with fail-closed invalid-binding protection and `xgauntlet task bind` / `unbind` CLI subcommands, enabling concurrent independent tasks in isolated `git worktree`s without `4037` collisions.
  - **Shared Multi-Harness Worktree Resolution:** Elevated `resolve_effective_workspace` to `features/adapters/workspace.rs` with pure-filesystem Git `commondir` verification and wired it into `AntigravityAdapter`, `ClaudeCodeAdapter`, `CodexAdapter`, and `MistralAdapter` while rejecting unrelated repositories per `ADR 0006`.
  - **WASM Delegation Policy (`ToolActionType::Delegate`):** Extended `wit/gauntlet_policy.wit`, `gauntlet-policy-engine`, embedded `gauntlet_policy.wasm`, and shared `classify_delegation_tool` normalization so read-only exploration (`research`, `Explore`, `Plan`) runs freely, isolated mutating workers (`share`, `branch`, `worktree`) require an active task, and shared mutating workers (`workspace: "inherit"`) are denied fail-closed (`4040`).
  - **Session- & Workspace-Scoped Telemetry:** Updated `.xgauntlet/session_state.json` to track independent per-`session_id` turns/tokens and hashed Antigravity `PreInvocation` dedup caches by `(canonical_workspace, session_id)` without background daemons.
- **Public Docs & NPM Package Parity Sync (`Task 089`, `README.md`, `packages/cli/README.md`, `CHANGELOG.md`)**:
  - Updated root `README.md` and synchronized `packages/cli/README.md` byte-for-byte with multi-agent/worktree documentation, `xgauntlet task bind`/`unbind` CLI reference entries, and `ADR 0014` linking for GitHub and npmjs publication.

### 🔄 Changed & Simplified
- **Fast-Track 2-Step `RED -> DONE` & Ultralight Bugfix DX (`Task 056`, `ADR 0011`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`, `.agents/`)**:
  - Retired the 1-step `Worktree Inverse Proof` (`evaluate_fast_track_inverse_proof` and `target/xgauntlet-preflight` recompilation) and standardized Fast-Track Bugfix Lane on the deterministic 2-step `RED -> DONE` flow (`proof_mode = "fast_track_red_to_done"`), requiring concrete non-wildcard `scope` (`<= 3` files) and a preceding `[RED]` commit.
  - Added `--scope` and `--test` flags (repeatable and comma-separated) to `xgauntlet task new` for single-step `ACTIVE` bugfix task scaffolding.
  - Exempted bounded small bugfixes (`intent: bug`, `scope.len() <= 3`, no wildcards, no explicit `feature`/`spec_ref`) from `MISSING_TASK_FEATURE_MAPPING` in `check-spec`.
  - Updated `ADR 0011`, `CONTEXT.md`, `spec.md`, `specs/checkpoint.md`, `specs/tasks.md`, and bundled `tdd`/`diagnose` skills.

## [0.14.0] - 2026-11-08

### 🚀 Added & Enhanced
- **Domain AST Field, Relationship & Trait Extraction (`Task 071`, `Task 074`, `crates/xgauntlet-core`)**:
  - Native Rust AST scanner extracts struct fields, enum variants, and inter-model composition relations (`*--`) directly from source files.
  - Added AST trait realization detection (`impl <Trait> for <Struct>`) rendering implementation relationships (`Concrete ..|> Interface`), connecting all harness adapters (`ClaudeCodeAdapter`, `AntigravityAdapter`, `MistralAdapter`, `CodexAdapter`) to `HarnessAdapter`.
  - Replaced primitive obsession with strongly-typed domain enums across `AdapterHookVerdict.decision` (`DecisionVerdict`), `CheckSummary.status` (`CheckStatus`), and `VerificationReport.verdict` (`VerificationVerdict`).
- **Conceptual Domain Model Filtering & Orphan Resolution (`Task 073`, `Task 075`, `crates/xgauntlet-core`, `features/policy/models.rs`)**:
  - Cleaned up `--level conceptual` visualization in `architecture.mermaid` by filtering out technical operational errors, CLI options, and noise structs, leaving a pure business domain class diagram.
  - Implemented AST symbol-table shadowing immunity in `parser.rs` preventing test-mocks in `tests/` from overriding production domain models.
  - Extracted policy domain models into `features/policy/models.rs`, integrated `AttestationReport` into `evidence/models.rs`, and connected ephemeral DTOs, eliminating all 13 orphan types in the conceptual domain architecture.
- **AST Doc-Comment Parsing Resilience (`Task 072`, `crates/xgauntlet-core`)**:
  - Hardened struct field and enum variant brace body extraction against multi-line doc comments (`///`), inner comments, and compiler annotations (`#[...]`), ensuring 100% field completeness in Mermaid exports.

## [0.13.2] - 2026-11-08

### 🚀 Added & Enhanced
- **DDD & Vertical Slice Taxonomy, 1- and 2-Level Slice Isolation & Dogfooding (`Task 069`, `ADR 0012`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Aligned conceptual hierarchy across `CONTEXT.md`, `ADR 0012`, `CODING_STANDARDS.md`, and bundled sovereign skills (`discover`, `spec`, `tdd`): `Domain (Problem Space) -> Subdomain (Optional Grouping) -> Bounded Context (CONTEXT.md) -> Shared Kernel (core/) & Vertical Slice (features/<slice>/ or features/<subdomain>/<slice>/)`.
  - Extended Gate B (`extract_slice_identity` / `extract_import_slice_identity`) to auto-detect both 1-level (`features/<slice>/`, including internal subfolders when the slice contains direct source files) and 2-level (`features/<subdomain>/<slice>/`) slice layouts.
  - Added `/**` directory glob matching and multi-exemption `allow_imports` merging in `xgauntlet check-architecture` (`resolve_file_exemptions`).
  - Added support for 1-level task slice bindings (`slice: <slice>`, `spec_ref: "specs/<slice>.md"` without requiring `domain`/`subdomain`) and `--subdomain` alias on `xgauntlet task new`.
  - Extended `validate_glossary_drift` (`xgauntlet check-spec --context`) to parse parenthetical slash-separated model aliases in `CONTEXT.md`, and enabled full dogfooding (`isolate_slices = true` and `check-spec --context`) in `xgauntlet`'s own `gauntlet.toml`.

## [0.13.1] - 2026-11-08

### 🚀 Added
- **Automatic Architecture Mermaid Diagram Synchronization (`Task 066`, `crates/xgauntlet-core`)**:
  - `xgauntlet verify --save` automatically generates and updates `architecture.mermaid` in the repository root from AST domain models.
  - Added declarative `[paths] diagram_file = "architecture.mermaid"` configuration in `gauntlet.toml`.
  - Linked `architecture.mermaid` directly from `spec.md` as the visual domain model reference.
  - Extended Rust AST topology parser to detect and extract `enum` and `pub enum` variants (`<<enumeration>>`).
- **NPM Package README Parity Gate & Regression Test (`Task 067`, `crates/xgauntlet-core`, `packages/cli`)**:
  - Synchronized `packages/cli/README.md` to be byte-for-byte identical with root `README.md` to ensure the NPM registry displays the modernized documentation.
  - Added mechanical parity test `test_npm_cli_readme_identical_to_root_readme` in `release_manifest_parity_test.rs`.
  - Added automated README parity validation in `ReleaseReadinessEngine` (`xgauntlet check-release`).

## [0.13.0] - 2026-11-08

### 🚀 Added
- **Deterministic AST Mermaid Class Diagram Export (`Task 062`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - `xgauntlet topology export --format mermaid [--level conceptual|detailed]`: Deterministic native Rust extraction of structs, enums, variants, and relationships (`*--`, `o--`, `<|--`) directly from domain models.
  - Automatic boundary separation: `--level conceptual` (default) filters out serializers, infrastructure, and technical boilerplate to preserve pure business information models, while `--level detailed` includes all technical types.
- **Two-Way Domain Glossary Drift Gate (`Task 062`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - `xgauntlet check-spec --context`: Mechanical gate verifying that all domain entities in `models.rs` files are defined according to Aristotle's formula in `CONTEXT.md` (Orphan Model Detection: Code $\to$ Context).
  - Prohibited Synonym Guard: Rejects fields and identifiers that utilize banned synonyms declared under `_Avoid_:` in `CONTEXT.md`.

### 🔄 Changed & Enhanced
- **Static Checkpoint Commands & Universal Harness Auto-Approval (`Task 064`, `.agents/`, `crates/xgauntlet-core`)**:
  - Eliminated variable task ID flags from standard checkpoint instructions across scaffolded templates (`templates.rs`), agent guidelines (`AGENTS.md`), and sovereign skills (`tdd/SKILL.md`, `release/SKILL.md`).
  - Standardized on 100% static invocations (`xgauntlet checkpoint --phase <spec|red|green|refactor|done>`) using built-in active task resolution (`resolve_active_task_id`), enabling seamless prefix-matching and permanent auto-approval in Google Antigravity IDE and Claude Code without recurring user permission dialogs.
- **Software Architecture Terminology Alignment (`Task 063`, `README.md`, `packages/cli/README.md`)**:
  - Replaced clumsy literal translations ("røntgenbillede") with established industry terminology ("Architecture Baseline Audit" / "Status Quo Snapshot") in documentation and regression suites.
- **Narrative Storytelling Documentation Restructuring (`Task 061`, `README.md`)**:
  - Restructured `README.md` into a 5-act narrative flow (Hensigten $\to$ Strukturen $\to$ Processen $\to$ Hands-on $\to$ Dybden) with collapsible technical deep dives, cleaner readability, and zero alert fatigue.
- **Brownfield Architecture Migration Blueprint (`Task 060`, `README.md`, `packages/cli/README.md`)**:
  - Documented a concrete 4-step pragmatic brownfield migration guide: Audit Baseline $\to$ Baseline Exemptions $\to$ Gate C/B/A cleanup order $\to$ Slice-by-slice migration without risky Big Bang rewrites.


## [0.12.2] - 2026-11-07

## [0.12.1] - 2026-11-07

## [0.12.0] - 2026-11-07

### 🚀 Added & Hardened
- **Deterministic Vertical Slice & 4-Layer Architecture Gates (`Task 057`, `ADR 0012`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Udvidet `[architecture]` i `gauntlet.toml` med `layers` (`["app", "features", "core", "shared"]`), `slice_root` (`"src/features"`), `isolate_slices`, `forbid_core_imports` og `allow_imports` på `[[architecture.exemptions]]`.
  - Implementeret tre deterministiske grænse-gates i `xgauntlet check-architecture` (`boundaries.rs`) på tværs af Rust, TypeScript/React, Java, Python og Go:
    - **Gate A (`LayerDirectionViolation`):** Forhindrer baglæns imports fra lavere lag (`features`, `core`, `shared`) til højere lag (`app`).
    - **Gate B (`CrossSliceImportViolation`):** Sikrer Black-Box Vertical Slice-isolation (`<slice_root>/<domain>/<slice>`) uden at påtvinge intern mappestruktur-rigiditet indeni slicen.
    - **Gate C (`ForbiddenCoreImportViolation`):** Beskytter `core`-laget mod UI- og framework-lækage (`forbid_core_imports`).
- **Deterministic `Domain -> Slice -> Task` Mapping & Living Slice Specifications (`Task 057`, `ADR 0012`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Udvidet OKF v0.2 task-frontmatter (`check-spec` og `xgauntlet task new --domain <domain> --slice <slice>`) med `domain`, `slice` og `spec_ref: "specs/<domain>/<slice>.md"` samt automatisk scaffolding af levende slice-specifikationer med 100% bagudkompatibilitet for eksisterende `status: done` tasks.
- **4-State ADR Lifecycle Governance (`Task 057`, `ADR 0012`, `crates/xgauntlet-core`)**:
  - Udvidet `xgauntlet check-adr` og `xgauntlet check-release` med 4-trins ADR-livscyklus (`proposed | accepted | superseded | deprecated`) og krav om `superseded_by` ved `status: superseded`, så kun gældende `accepted` ADRs kræves refereret i `README.md` og `spec.md`.
- **Polyglot Vertical Slice Guidance in Sovereign Skills (`Task 057`, `.agents/plugins/xgauntlet/skills/`)**:
  - Opdateret `discover`, `spec`, `tdd`, `review`, `release`, `ADR-FORMAT.md` og `CODING_STANDARDS.md` med pædagogiske mønstre (*Stateful UI-Slice* og *Stateless Pipeline-Slice*) for Rust/Iced, TypeScript/React og Java.

## [0.11.3] - 2026-11-02

### 🐛 Fixed & Hardened
- **Windows CI Parity & Scoped Platform-Conditional Imports (`Task 055`, `crates/xgauntlet-core`)**:
  - Rettet `windows-latest` CI-fejl under `cargo clippy --workspace --all-targets -- -D warnings`, hvor ubenyttede imports i `crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs` fejlede med compiler-fejl, fordi symlink-testen var afgrænset med `#[cfg(unix)]`, mens tilhørende imports lå i toppen af filen.
  - Flyttet Unix-specifikke symboler (`json`, `AntigravityAdapter`, `HarnessAdapter`, `run_checkpoint`, `CheckpointOptions`, `CheckpointPhase`, `WorkspaceRelativePath`) direkte ind i testfunktionen, så de udelukkende kompileres på Unix-mål.
  - Etableret en ny mekanisk invariant-test (`test_no_unguarded_top_level_imports_in_platform_gated_tests`) i CI-paritetssuiten, som lokalt på Linux automatisk scanner alle integrationstests og forhindrer top-level imports, der kun refereres i platform-betingede funktioner.

## [0.11.2] - 2026-11-01

### 🐛 Fixed & Hardened
- **Collision-Free `IsolatedWorktree`, Symlinked Workspace Sanitization & Local Cross-Platform CI Parity Suite (`Task 054`, `crates/xgauntlet-core`)**:
  - Rettet `macos-latest` (`aarch64-apple-darwin`) CI-fejl i parallelle inverse-preflight tests, hvor `SystemTime::now()` har `1 µs` opløsning på macOS (mod `1 ns` på Linux x86_64), så samtidige tråde tidligere ramte identisk `xgauntlet-preflight-{pid}-{nanos}` sti og korrumperede hinandens `.git`-gitfile. `IsolatedWorktree::create` og alle øvrige `temp_dir()`-stier bruger nu proces-globale `AtomicU64`-sekvenstællere, kanoniseret temp-rod med fjernelse af Windows `\\?\`-præfiks samt atomisk `rename`-opdatering af telemetri-cache.
  - Hærdet `WorkspaceRelativePath::sanitize` til at opløse dybeste eksisterende forældresti via kanonisering (og Windows `//?/`-normalisering), så macOS `/var -> /private/var` og `/tmp -> /private/tmp` symlinkede workspaces og filstier fungerer symmetrisk uden at svække workspace-escape afvisning.
  - Etableret en permanent lokal CI-paritets-testsuite (`crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs`) med 16-tråds `Barrier`-synkroniseret concurrency-stresstest, macOS symlink-simulering på Linux samt statisk kildekode-invariant mod fremtidige `temp_dir()`-kollisioner, manglende `USERPROFILE`-fallback og eksterne POSIX `grep`-kald.

## [0.11.1] - 2026-11-01

### 🐛 Fixed & Hardened
- **Cross-Platform Windows `USERPROFILE` Whitelist & Backslash Traversal Hardening (`Task 053`, `crates/xgauntlet-core`)**:
  - Rettet Windows CI-fejl (`windows-latest` / PowerShell uden `HOME`), hvor `is_harness_whitelisted_path` og `is_session_brain_artifact_path` samt tilhørende accepttests nu evaluerer alle gyldige ikke-tomme, ikke-rod kandidat-hjemmemapper (`HOME` og `USERPROFILE`) med deterministisk lexikal normalisering af Windows drevbogstaver (`C:` / `c:`), skråstreger (`\` / `/`) og `\\?\`-præfikser.
  - Hærdet mod krydsplatform backslash-baseret `..`-traversal (`.agents\..\..\...` og `C:\Users\...\..\...`) i både `policy::has_path_traversal` og `HarnessAdapter::evaluate_invocation`, samt automatisk anførselstegn omkring binær-stier med mellemrum ved `xgauntlet plugin install`.

## [0.11.0] - 2026-11-01

### 🚀 Added & Optimized
- **Scoped `test_refs` Preflight Execution (`Task 052`, `ADR 0011`, `crates/xgauntlet-core`)**:
  - `xgauntlet checkpoint` i faserne `red`, `green` og `refactor` parser opgavens `test_refs` fra OKF v0.2 frontmatter og afvikler målrettet kun de erklærede test-targets via `resolve_scoped_test_command` (selvstændige `[[test]]`-binærer, samlede test-harnesses `tests/features/<submod>.rs` og modul-tests i `src/` inkl. `[package].name` i multi-crate workspaces).
  - Kvalificeret `RED`-preflight skelner nu mellem reelle testfejl og syntaks-/manifestfejl i produktionskode (`src/` / `Cargo.toml`), mens fuld multi-layer verifikation fastholdes uafkortet ved `xgauntlet verify` og `checkpoint -p done`.
- **Fast-Track Bugfix Protocol & Atomic Worktree Inverse Proof (`Task 052`, `ADR 0011`, `crates/xgauntlet-core`)**:
  - Afgrænsede fejlrettelser (`intent: bug`, `scope.len() <= 3`, nul ændringer i `docs/adr/` eller `gauntlet.toml`) kvalificerer automatisk til både et 2-trins `RED -> DONE` flow og 1-trins atomisk Worktree Inverse Proof (`proof_mode: "worktree_inverse_proof"`).
  - Under 1-trins Fast-Track udcheckes en isoleret midlertidig `git worktree` mod `HEAD` med kun opgavens `test_refs` synkroniseret; passerer testen mod uændret `HEAD`, afvises den fail-closed som `BornGreenTestDetected`. Ikke-kvalificerede opgaver (`feature` / `refactor` / `scope > 3`) blokeres fortsat uden forudgående `RED`-commit.
- **Dedupliceret Rust Stack-Profil & Schema Migration (`Task 052`, `crates/xgauntlet-core`)**:
  - Standard Rust-profilen i `xgauntlet init` og `xgauntlet migrate` fjerner det redundante `types` (`cargo check`) lag når `clippy` er aktiv, strammer `invariants` mod `tests/proptests.rs` når filen eksisterer, og advarer i `xgauntlet doctor` ved `> 10` separate `[[test]]`-binærer i `Cargo.toml`.

### 🛡️ Security Hardening & Telemetry
- **Hook Policy Hardening, Harness Whitelist & Actionable `stderr` (`Task 052`, `crates/gauntlet-policy-engine`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Eksplicit read-only whitelist for agent-harness skill- og konfigurationsmapper under `$HOME` (`~/.gemini/config/plugins/`, `~/.gemini/antigravity/builtin/`, `~/.agents/`, `~/.claude/`, `~/.codex/`) samt read/write for konversationsspecifikke session brain-artefakter (`~/.gemini/antigravity/brain/<id>/`) med streng `..`-traversal-afvisning.
  - Hærdet `gauntlet-policy-engine` mod shell-redirection og kommandosubstitution (`>`, `<`, `$(...)`, backticks, `&`) på ikke-kædede kommandoer uden aktiv opgave og udvidet sikre `xgauntlet` governance-subcommands (`checkpoint`, `check-release`, `check-adr`, `check-architecture`, `handoff`, `lineage`).
  - Indført obligatorisk struktureret `[XGAUNTLET POLICY BLOCKED] Tool: ... | Task: ... | Reason: ... | Recovery: ...` kontrakt på `stderr` ved policy-afvisning og korrupt/tom `stdin` på tværs af harness-adaptere.
- **Semantisk Telemetri-Deduplikering & Direkte Native Binær Hook (`Task 052`, `crates/xgauntlet-core`)**:
  - Kontekstbesparende `state_key`-deduplikering over 120s i `PreInvocation`-telemetri når `Task | Phase | Verdict` er uændret, automatisk oprydning af dublerede hooks i `~/.gemini/settings.json` samt direkte binding til den native Rust-executable (`current_exe()`) ved `xgauntlet plugin install`.

## [0.10.0] - 2026-11-01

### 🚀 Added & Hardened
- **Google Antigravity IDE 2.6.0 Tool Schema Support (`Task 050`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Tilføjet adaptiv understøttelse af opdaterede værktøjsnavne og argument-nøgler (`read_file`, `write_file`, `edit_file`, `ask_question`, `list_plugin_accounts`, `manage_task`).
  - Hærdet sti-normalisering og containment mod absolutte stier inden for workspace-roden jf. fail-closed invarianten (ADR 0006).
- **Effective Workspace Resolution & Telemetry Resilience (`Task 050`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Implementeret deterministisk udledning af det effektive workspace fra stdin-payload (`workspacePaths`, `cwd`, og fallback via målressourcens forældrestier).
  - Sikret fail-safe telemetri ved uoprettede opgaver eller kald uden for workspace-kontekst, så `PreInvocation` returnerer tomme `injectSteps` i stedet for at fejle.
- **Architectural Decomposition & Codebase Formatting (`Task 050`, `crates/xgauntlet-cli`, `crates/xgauntlet-core`)**:
  - Dekomponeret `AntigravityAdapter` i fokuserede delmoduler (`workspace.rs`, `validation.rs`) og etableret isoleret testsuite (`antigravity_adapter_test.rs`).
  - Udtrukket CLI-kontrolrutiner i `checkers.rs` for at overholde filstørrelsesgrænserne jf. ADR 0010.
  - Formateret samtlige kildekodefiler jf. `cargo fmt` og release gatekeeper kravene.

## [0.9.0] - 2026-10-25

### 🚀 Added & Hardened
- **Multi-Session Lineage & Evidence Traceability (`Task 045`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Implementeret kryptografisk, append-only `SessionLineageTrail` i Two-Tier evidensmodellen (ADR 0005) med deterministisk sporing af session nonce, ingeniørrolle, fase og commit OID i `verification-report.json` og `evidence.md`.
  - Tilføjet CLI-kommandoen `xgauntlet lineage --task <id>` til lynhurtig inspektion og validering af sessionsintegritet.
- **Session Health, Turn & Token Telemetry (`Task 044`, `crates/xgauntlet-core`)**:
  - Etableret letvægts Session Health telemetri (`Healthy`, `AttentionNeeded`, `Fatigued`) baseret på turn-historik, payload-volumen og deterministisk tokenforbrug for proaktivt at modvirke context rot og attention dilution i Cockpit HUD.
- **Single-Agent Governance & Sovereign Agentic SDLC Alignment (`Task 043`, `.agents/plugins/xgauntlet`)**:
  - Afstemt guidelines, skills (`discover`, `spec`, `tdd`, `review`, `release`) og roadmap mod disciplineret Human-in-the-Loop single-agent software engineering uden subagent-dogmer.
- **ADR-Bound Architectural Exemptions & Monotonic Ratchet Governance (`Task 046`, `Task 049`, `crates/xgauntlet-core`, `gauntlet.toml`)**:
  - Håndhævet obligatorisk ADR-attribution (`docs/adr/0010-...`) på samtlige arkitekturundtagelser (`allowed_exemptions`).
  - Implementeret mekanisk fail-closed håndhævelse i `check-architecture`, der forhindrer autonom inflation af fil- og kompleksitetslofter (`ratchets.max_lines`).
- **Autonomous RED-to-GREEN TDD Transition & Test Provenance (`Task 030`, `Task 032`, `crates/xgauntlet-core`)**:
  - Fail-closed detektion af born-green tests via preflight assertions og automatisk overgang fra RED til GREEN ved bekræftet rød accepttest.
- **ADR OKF Frontmatter Validation & Composite TypeScript Detection (`Task 031`, `Task 029`, `crates/xgauntlet-core`)**:
  - Validering af OKF v0.2 frontmatter på tværs af alle ADRs og understøttelse af sammensatte TypeScript-projekter (`tsc -b`).

### 🐛 Fixed & Resilient
- **Worktree-Isolated Inverse Preflight Testing (`Task 047`, `crates/xgauntlet-core`)**:
  - Afværget datatabsrisiko under inverse preflight-testning ved at udføre baseline-fejltesten i et isoleret Git worktree i stedet for det aktive working tree.
- **Canonical Antigravity Hook Migration & Doctor Auto-Remediation (`Task 048`, `Task 026`, `crates/xgauntlet-core`)**:
  - Rettet in-migration af Antigravity `PreInvocation` hook, standardiseret canonical hook schema og fjernet tavs fejlhåndtering i `xgauntlet doctor --fix`.

## [0.8.5] - 2026-10-18

### 🚀 Added & Hardened
- **Workspace Agnosticism & Generic Root Manifest Scanning (`Task 041`, `crates/xgauntlet-core`)**:
  - Generaliseret `compute_workspace_manifest` så den, når `scopes` er `None`, scanner samtlige filer i workspace-roden rekursivt (udelukker git og build-artefakter) i stedet for at være bundet til hårdkodede xGauntlet-specifikke stier (`DEFAULT_SCOPES`). Gør det muligt for eksterne projekter (som fx Kant) at anvende xGauntlets manifest-, evidens- og driftkontrol.
- **Fail-Closed Git Checkpoint Scoping (`Task 041`, `crates/xgauntlet-core`)**:
  - Tilføjet `validate_staged_files_scope` i `CheckpointEngine::run_checkpoint` der håndhæver, at stagede filer matcher opgavens erklærede scopes (`allowed_scopes`), og fail-closer med `CheckpointError::ScopeViolation` for at forhindre utilsigtede stagede filer i lokale commits.
- **Harness Adapter PreToolUse Parity (`Task 041`, `crates/xgauntlet-core`)**:
  - Udvidet `merge_lifecycle_hook` for `ClaudeCodeAdapter` og `CodexAdapter` til også at konfigurere `PreToolUse` gatekeeper-hooks parallelt med `PostToolUse` telemetri, hvilket giver ensartet gatekeeper-beskyttelse på tværs af alle 4 understøttede harnesses (Antigravity, Claude Code, Codex, Mistral Vibe).
- **Sovereign Review Skill Definition of Enough (`Task 041`, `.agents/plugins/xgauntlet/skills/review/SKILL.md`)**:
  - Indført explicit trusselsmodel (hjælpsom, stokastisk AI-assistent vs. ekstern angriber), faste alvorsgrad-tærskler (kun reelle nedbrud og kontraktbrud) og obligatorisk `STATUS: SHIP IT` konklusion for at forhindre endeløs LLM fejlfinder-bias.

## [0.8.4] - 2026-10-17

### 🐛 Fixed & Hardened
- **Bootstrapper Attestation Fallback & Dual-Asset Release Parity (`Task 040`, `packages/cli`, `.github/workflows`, `crates/xgauntlet-cli`)**:
  - Implementeret transparent fallback i `fetchAttestationBundle` (`packages/cli/bin/xgauntlet.js`), så den automatisk henter `attestation.bundle` eller `attestation.json` uden 404-fejl under første kørsel efter global npm-installation.
  - Hærdet bootstrapperens cache-håndtering, så der ikke efterlades tomme cachemapper i `~/.cache/xgauntlet/vX.Y.Z/` ved afbrudte downloads.
  - Tilføjet dual-asset staging i `.github/workflows/release.yml`, så fremtidige GitHub Releases publicerer både `attestation.bundle` og `attestation.json`.
  - Tilføjet automatisk fallback til `attestation.json` i `xgauntlet check-attestation` CLI-kommandoen, når default bundt-sti mangler.

## [0.8.3] - 2026-10-17

### 🛡️ Security Hardening & Gatekeeper (v0.8.3 Release Package)
- **Release Gatekeeper Fail-Closed Hardening & Evidence Integrity (`Task 036`, `crates/xgauntlet-core`, `.github/workflows`)**:
  - Hærdet `xgauntlet check-release` mod tavse fejl; formatering og WASM-policy valideres nu obligatorisk fail-closed.
  - Tilføjet portabel `fail_on_output` til `LayerConfig` for platformsuafhængig `gofmt`-validering.
  - Genoprettet standardprofiler for eksterne projekter (`optional: true` for format, lint og types) for at undgå fejlagtige afbrydelser i udrullede miljøer.
  - Etableret strict evidens- og driftgate i `check-release --strict` med deterministisk udelukkelse af cirkulære artefakter (`verification-report.json`, `evidence.md`, `attestation.bundle`).
  - Implementeret transaktionel `release bump` med fuld `wasm32-unknown-unknown` build, isoleret disk-staging backup og automatisk rollback ved fejl uden brug af destruktive git-handlinger.
  - Opdelt GitHub Actions release-workflowet i en formaliseret DAG (`ci` -> `gate-check-release` -> `build-binaries` -> `create-github-release` -> `publish-npm`).
  - Hærdet Node-bootstrapperen til at returnere exit-kode 1 ved manglende native engine under `status` og `doctor`.
  - Tilføjet CLI-alias `--task-id` på `verify`, `check-spec` og `handoff`.
- **Structured Command Tokenization & Wrapper Rejection (`Task 037`, `crates/gauntlet-policy-engine`)**:
  - Erstattet naiv delstrengsmatching med fuld kommandotokenisering, quote-parsing og flag-håndtering.
  - Afvist eksekverings-wrappers (`env`, `sudo`, `eval`, `bash -c`, `sh -c`, `xargs`, `doas`, `su`, `exec`) fail-closed med grundkode `4039`.
  - Forhindret omgåelser af destruktive git-operationer (`push`, `reset --hard`, `clean -f`, `branch -D`) uanset whitespace-variationer og globale flag (`-C`, `-c`, `--no-pager`, osv.).
- **Fail-Closed Task Scope & Test Scope Isolering (`Task 037`, `crates/gauntlet-policy-engine`, `crates/xgauntlet-core`)**:
  - Obligatorisk opgavescope for alle filmodifikationer (`WriteFile`): tomme scopes afvises altid med `4037: Deny`.
  - Hvis `allowed_scopes` er tom, giver `allowed_test_targets` udelukkende skriveadgang til verificerede testfiler; modifikation af kildekode afvises altid strengt med `4037: Deny`.
- **Fail-Closed Context Loading (`Task 037`, `crates/xgauntlet-core`)**:
  - `EnforcementContext::from_workspace()` sluger ikke længere parsefejl; korrupte eller ugyldige task-filer sætter `has_active_task = false` og efterlader scopes tomme, så enhver modificerende operation efterfølgende afvises med `Deny`.
- **Google Antigravity Hook Schema Compliance & Scaffolding Resilience (`Task 038`, `crates/xgauntlet-core`)**:
  - Tilpasset `PreInvocation` konfiguration til det officielle Antigravity schema (fladt array af handlers uden `matcher`).
  - Hærdet `scaffold_hooks` mod korrupt JSON med struktureret afvisning (`ErrorKind::InvalidData`) uden dataoverskrivning.
  - Forhindret group-key hijacking i roden af `.agents/hooks.json`.
- **Cryptographic Release Attestation & Bootstrapper Integrity Verification (`Task 039`, `packages/cli`, `.github/workflows`, `crates/xgauntlet-cli`)**:
  - Implementeret ADR 0005 Tier 2 Sigstore attestation for native distributionsarkiver i CI via SHA-pinned `actions/attest`.
  - Forankret Node-bootstrapperens (`packages/cli/bin/xgauntlet.js`) integritetskontrol i en streng trust policy med forud forankret numerisk repository-ID (`1359184794`), repository og workflow validering via officiel `sigstore` npm-pakke før udpakning.
  - Udvidet CLI med `xgauntlet check-attestation` subcommand til lokal og ekstern verifikation af attesteringsbundter mod release-artefakter.

## [0.8.2] - 2026-10-16

### 🛡️ Hardened & Fixed
- **Universal Code Formatting Layer & Release Gatekeeper (`gauntlet.toml`, `crates/xgauntlet-core`)**:
  - Tilføjet obligatorisk `format` lag (`cargo fmt --check`) og `npm` verifikationslag til `gauntlet.toml`.
  - Opdateret standard stack-profiler for Rust, Python, Node/TypeScript og Go til automatisk at inkludere format-lag som ikke-valgfrit.
  - Hærdet `xgauntlet check-release` så den aktivt eksekverer kildekode-formatering og fail-closer ved syntaktiske eller linter afvigelser (`UNFORMATTED_CODE`).
  - Hærdet `--strict` mode til at afvise release-evaluering ved ucommittede ændringer (`DIRTY_WORKTREE`).
- **Synchronized WebAssembly Policy Verifier (`crates/gauntlet-policy-engine`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Genkompileret ren WebAssembly-binær motor (`wasm32-unknown-unknown`) synkroniseret med version 0.8.2.
  - Tilføjet automatiseret WASM-kompilering og distribution ved `xgauntlet release bump`.
  - Tilføjet Release Gatekeeper verifikation i `check-release`, der validerer at det indlejrede WebAssembly-bytecode matcher workspace-releasens version (`CONFIG_VERSION_MISMATCH`).
- **Idempotent NPM Publishing Pipeline (`.github/workflows/release.yml`)**:
  - Tilføjet registry-opslag (`npm view`) i GitHub Actions release pipeline før `npm publish`, hvilket forhindrer fatale `E403 Forbidden` fejl ved gentagne CI-kørsler over allerede udgivne versioner.
- **Task Lifecycle Status Harmony (`tasks/`)**:
  - Synkroniseret OKF v0.2 frontmatter status for historiske opgaver (002–011 til `done`, 029–032 til `todo`), så `check-spec` og `verify` kører med 100% grøn overholdelse.
- **Release Evidence & Integrity Note**:
  - Evidens- og driftkontrol er yderligere hærdet i v0.8.3 med streng forsegling af Tier 1 lokal evidens (`verification-report.json`) og transaktionel validering ved release.

## [0.8.1] - 2026-10-16
- Initial patch attempt (superseded by 0.8.2).

## [0.8.0] - 2026-10-16

### 🚀 Added
- **Declarative Architecture Ratchet Gatekeeper (`Task 034`, `crates/xgauntlet-core`)**:
  - `gauntlet.toml` schema udvidet med `[architecture]` sektion for deterministisk håndhævelse af kodestruktur.
  - Håndhæver filstørrelsesgrænser: kildekode (`max_file_lines = 800`) og tests (`max_test_file_lines = 1000`).
  - Monitored ratchet exemptions (`[[architecture.exemptions]]`) med spærrehage: filer på undtagelseslisten må kun falde i linjetal, aldrig stige.
  - Statisk forbudte tokens og imports (`forbidden_tokens`) til forebyggelse af utypede/forældede API-kald.
  - CLI subcommand: `xgauntlet check-architecture` samt integration i `xgauntlet verify`.
- **Mechanical Session Handoff & Semantic Release Engine (`Task 035`, `crates/xgauntlet-core`, `crates/xgauntlet-cli`)**:
  - Automatisk generering af deterministisk `🏁 SESSION HANDOFF` kort ved `xgauntlet checkpoint --phase done` og `xgauntlet handoff`.
  - To-niveau Git governance: Niveau A (daglig task-synkronisering med `git push origin <branch>` uden tag-forurening) og Niveau B (officiel udgivelse med SemVer tags).
  - Deterministisk SemVer 2.0.0 release manager via `xgauntlet release bump [patch|minor|major]`.
  - Manifest harmony synkronisering på tværs af Rust (`Cargo.toml`, alle crates) og npm (`package.json`, `packages/cli/package.json`).
  - Automatisk Keep a Changelog rotation og release readiness audit via `xgauntlet check-release`.
- **OKF v0.2 Task Scope & Test Reference Enforcement (`Task 033`, `crates/gauntlet-policy-engine`)**:
  - WebAssembly policy engine udvidet med `4037: Deny` gatekeeper, der forhindrer ændringer uden for den aktive opgaves erklærede `scope`-stier.
  - Validering af `test_refs` og krav om isolerede testsuiter før produktionstildelinger.
- **Sovereign Agent Skills**:
  - Etableret 6 suveræne skills: `discover`, `spec`, `tdd`, `review`, `diagnose`, `release`.

### 🛡️ Hardened & Refactored
- **CLI Codebase Modular Decomposition**:
  - Opdelt monolitisk CLI kildekode i fokuserede moduler (`render.rs` m.fl.) for streng overholdelse af 800-linjers arkitekturgrænsen.

## [0.7.3] - 2026-09-21

### 🚀 Added
- **Open Knowledge Format (OKF v0.2) Task Management Protocol (`crates/xgauntlet-core`)**:
  - Opdateret scaffold-skabelonen i `crates/xgauntlet-core/src/features/scaffold/templates.rs` og `.agents/AGENTS.md` til obligatorisk OKF v0.2 YAML frontmatter for opgavepakker i `tasks/`.
  - Tilføjet opgavespecifikationer for composite TypeScript project references detektion (`Task 029`), autonom RED-til-GREEN TDD-transition (`Task 030`) og ADR OKF v0.2 frontmatter-validering (`Task 031`).

### 📖 Documentation & Ergonomics
- **CLI Native Engine Pre-fetch (`README.md`)**:
  - Tilføjet `xgauntlet status` i installationsvejledningen til forhåndsafhentning af seneste native platform-binære motor til `~/.cache/xgauntlet/` før plugin-installation.

### 🛡️ Hardened & Synchronized
- **Wasm Policy Engine Synchronized (`crates/gauntlet-policy-engine`)**:
  - Genkompileret deterministisk WebAssembly policy verifier (`crates/xgauntlet-core/wasm/gauntlet_policy.wasm`) synkroniseret med version 0.7.3.

## [0.7.2] - 2026-09-14

### 🐛 Fixed
- **Windows PowerShell Hook Stdin BOM Immunity (`Task 028`)**:
  - Implementeret `clean_stdin` hjælpefunktion der fjerner UTF-8 Byte Order Mark (`\u{FEFF}` / `0xEF, 0xBB, 0xBF`) og normaliserer whitespace på alle harness hook inputs.
  - Opdateret samtlige 4 harness-adaptere (`ClaudeCodeAdapter`, `CodexAdapter`, `AntigravityAdapter`, `MistralAdapter`) til robust at afvise/acceptere payloads med BOM uden `serde_json` parsefejl ved linje 1 kolonne 1 (`Corrupt JSON payload on stdin`).
  - Sikret `$OutputEncoding = [System.Text.UTF8Encoding]::new($false)` i PowerShell shell-piping tests for ren binær UTF-8 proceskommunikation.

## [0.7.1] - 2026-09-14

### 🐛 Fixed
- **Windows CI Native Shell Piping Resilience (`Task 027`)**:
  - Gjort integrationstesten `test_subprocess_hook_via_native_shell_piping` robust på Windows CI-runners ved at anvende PowerShell til subprocess-piping og korrekt udbredelse af proces-exitkoder.
  - Omgået Windows `cmd.exe /C` citat-stripping (Rust issue #29494) der forårsagede syntaksfejl 255 ved piping af JSON-payloads til eksekverbare filer med mellemrum i stien.

## [0.7.0] - 2026-09-14

### 🚀 Added
- **Multi-Harness Hook Contracts & Schema Validation (`Task 027`)**:
  - Determinisk snapshot-fixtures og schema-overensstemmelsestests for samtlige 4 harness-konfigurationer (`.agents/hooks.json`, `.claude/settings.json`, `.vibe/hooks.toml`, `.codex/hooks.json`) samt deres telemetri- og gatekeeper-payloads.
  - End-to-end mock-proces livscyklustests med rigtig subprocess-spawning over native shell (`sh -c` og `cmd.exe /c`) der verificerer stdin-piping, stdout-parsing og konsistente exit-koder (0, 1, 2).
  - Wasm policy engine determinisme-tests for absolutte Windows-stier, backslashes og indlejrede CRLF-linjeskift.
  - Filsystem- og checkpoint-resilience tests under `.git/index.lock` filsystem-konflikter og afbrudte preflight-valideringer.
  - HUD og terminal rendering resilience: verificeret præcis 64-kolonners rammestruktur ved multi-byte UTF-8 og sikker omdirigering til non-TTY uden panics.

### 🛡️ Hardened & Fixed
- **Claude Code Gatekeeper Blocking Contract**:
  - Justeret `ClaudeCodeAdapter::handle_hook` til den officielle Claude Code standard: Returnerer Exit Code 2 ved afvisninger med struktureret JSON `hookSpecificOutput.permissionDecision = "deny"` og `permissionDecisionReason` på stdout, samt Exit Code 0 med `"permissionDecision": "allow"` ved godkendte værktøjskald.
- **Wasm Policy CRLF Command Injection Defense**:
  - Flyttet kontrol mod indlejrede ny-linjer (`\r` og `\n`) til før `.trim()` i `ToolActionType::ExecuteCommand`, så trailing CRLF-sekvenser i hvidlistede kommando-præfikser ikke kan omgå sikkerhedskontrollen.

## [0.6.0] - 2026-09-13

### 🚀 Added
- **Native ARM64 Linux CI Pipeline & Release Distribution (`Task 025`)**:
  - Tilføjet `ubuntu-24.04-arm` runner til GitHub Actions CI-matrix i `.github/workflows/ci.yml` for native ARM64 Linux testkørsler.
  - Tilføjet `aarch64-unknown-linux-gnu` target og `ubuntu-24.04-arm` runner til `.github/workflows/release.yml` for automatisk distribution af `xgauntlet-linux-arm64.tar.gz` på GitHub Releases.
  - Eksporteret og enhedstestet deterministisk platform- og arkitekturopløsning i Node.js launcheren (`packages/cli/bin/xgauntlet.js` og `packages/cli/test/launcher.test.js`).

## [0.5.2] - 2026-09-13

### 🐛 Fixed
- **Policy Engine Embedded WASM Synchronization**:
  - Recompiled deterministic WebAssembly policy verifier component (`crates/xgauntlet-core/wasm/gauntlet_policy.wasm`) from `crates/gauntlet-policy-engine` to match declared workspace version.
  - Resolves unit test assertion failure in `test_policy_version_matches_crate_version` on multi-platform CI pipelines.

## [0.5.1] - 2026-09-13

### 🐛 Fixed
- **Windows CI Line Endings & Frontmatter Detection (`Task 024`)**:
  - Gjort YAML frontmatter-validering i `plugin_distribution_test.rs` robust overfor både Unix LF (`\n`) og Windows CRLF (`\r\n`).
  - Tilføjet explicit regressionstest `test_crlf_frontmatter_detection`.
  - Konfigureret rod `.gitattributes` med `* text=auto eol=lf` og binære filtyper for at sikre ensartede LF-linjeskift på tværs af platforme og forhindre Git i at omskrive line endings på Windows CI.

## [0.5.0] - 2026-09-13

### 🚀 Added
- **AST Codebase Topology & Discovery Engine (`Task 021`)**:
  - Polyglot, zero-token AST og modul-ekstraktionsmotor i `crates/xgauntlet-core` for Rust, TypeScript/Node, Python og Go.
  - In-memory graf-traversering med BFS nabosøgning, DFS blast-radius konsekvensanalyse, shortest path beregninger og ASCII-trævisualisering.
  - Deterministisk audit-artefakt i `.xgauntlet/topology.json`.
  - CLI subcommand `xgauntlet topology` (`inspect`, `path`, `blast-radius`, `--json`).
  - Sub-3ms koldstarts-garanti med Cockpit HUD `Scope` injektion inden for Pococks <45-token budget.
- **Mistral Vibe Harness Adapter & Hooks Integration (`Task 022`)**:
  - Autonom vertikal feature-slice i `crates/xgauntlet-core/src/features/adapters/mistral/` for Mistral Vibe.
  - Normalisering af Mistral Vibe tool calls (`bash`, `write_file`, `edit`, `read`, `grep`, `task`, `ask_user_question`).
  - Fail-closed `pre_tool` gatekeeper hook der returnerer `{"decision": "allow"}` eller `{"decision": "deny", "reason": "..."}`.
  - Post-tool telemetri-injektion der udstiller `hook_specific_output.additional_context`.
  - Scaffolding og ikke-destruktiv merging for `.vibe/hooks.toml`.
  - CLI-understøttelse af `--harness mistral` i `hook`, `init`, `doctor` og `telemetry`.
- **7-Step Pipeline JIT Governance & Global Plugin Distribution (`Task 023`)**:
  - Global cross-platform plugin-installer (`xgauntlet plugin install`) der distribuerer den komplette 11-skill suite til Antigravity, Claude Code, OpenAI Codex og Mistral Vibe.
  - Batteries-included indlejring direkte i Rust-binæren via `include_str!`.
  - 7 specialiserede JIT fasedirektiver med distinkte AI-personaer og token-effektive nudges (<45 tokens).
  - Cross-platform harness discovery for Linux, macOS og Windows.
  - Afkobling af forretnings-ADR'er med neutral skabelon (`docs/adr/template.md`).
  - Udvidet `xgauntlet doctor` med dedikeret `Harnesses` diagnostisk kategori.

### 🛡️ Hardened & Refactored
- **Brand-Harmonisering & CLI Parameter-Fleksibilitet**:
  - Komplet kodebase-dækkende harmonisering fra det historiske `agent-gauntlet` navn til `xgauntlet`.
  - Dobbelt syntaks-understøttelse i `xgauntlet hook`: accepterer både `--harness <HARNESS>` og positionelt `[HARNESS]`.
  - Automatisk udvælgelse af hook-format via `--harness <HARNESS>` i `xgauntlet telemetry`.
  - Fuldt formateret testsuite og 100% compliance med `cargo fmt --check`.

## [0.4.0] - 2026-09-09

### 🚀 Added
- **Multi-Harness Dynamic HUD Adapters (`Task 016`, `Task 017`, `Task 018`)**:
  - **Claude Code**: `PostToolUse` event-interception der udskriver live Variant B Unicode box-drawing telemetri-kort efter tool-kald.
  - **OpenAI Codex**: `PostToolUse` integration og response-wrapping (`wrap_response`) med adaptiv terminal/agent-telemetri.
  - **Google Antigravity**: `PreInvocation` hook-interceptor via `xgauntlet hook antigravity`, der injicerer dynamisk Blockquote HUD forud for agent-prompts.
  - CLI subcommand flags: Tilføjet `--harness <HARNESS>` til `verify` og `checkpoint` med automatisk telemetri-indkapsling.

### 🛡️ Hardened & Refactored
- **HUD & Harness Adapter Hardening & OS Resilience (`Task 019`)**:
  - Garanteret fast 64-tegns linjebredde i `render_box_card` via deterministisk felt-budgettering og `truncate_with_ellipsis`.
  - Sti-normalisering af Windows backslashes (`\`) til standard POSIX (`/`) i telemetri og task-referencer.
  - DRY konsolidering af fælles `PostToolUse` JSON hook merge-logik mellem Claude Code og Codex.
  - Typesikker `HarnessKind` med understøttelse af gængse aliaser (`claude`, `claude_code`, `codex`, `openai`, `openai_codex`, `antigravity`, `google_antigravity`).
  - Robust fejlhåndtering (`?`) og registrering af scaffoldede filer under `xgauntlet init`.
  - Automatisk opgradering af forældede python-hooks i `.agents/hooks.json` til `xgauntlet hook antigravity`.

## [0.3.0] - 2026-09-07

### 📚 Documentation & Universal Distribution
- **Universal Global Installation Model**:
  - Streamlined global CLI installation (`npm install -g xgauntlet`) as the single canonical standard across all tech stacks (Python, Go, Rust, TypeScript).
  - Clarified sub-3ms PreToolUse gatekeeper hook execution latency in `$PATH` without Node.js startup overhead.
- **Poly-Harness Sameksistens & Scaffolding Scope**:
  - Documented in `README.md` and `packages/cli/README.md` the clear boundary between the 7 universal in-repo governance files and the 2 harness-specific agent configs (`CLAUDE.md`, `.agents/`).
- **Surgical In-Repo Cleanup & Zero Lock-in**:
  - Added dedicated de-installation guide distinguishing between surgical in-repo governance cleanup (`rm -f gauntlet.toml .agents/hooks.json ...`) without touching developer tasks or ADRs, and global CLI uninstallation (`npm uninstall -g xgauntlet`).

## [0.2.0] - 2026-09-07

### 🚀 Added
- **Dynamic Cockpit HUD & TDD Checkpoint Protocol (`Task 012`)**:
  - Live 5-line status card HUD for agent responses with phase, criteria progress, git telemetry, and quick-links.
  - Strict local git commit protocol on TDD phase transitions (`SPEC`, `RED`, `GREEN`, `REFACTOR`, `DONE`) adhering to ADR 0003.
- **Task Lifecycle & Intent Scaffolding (`Task 013`)**:
  - CLI subcommand `xgauntlet task init <title>` with automatic slugification, number allocation, and OKF frontmatter template.
  - CLI subcommand `xgauntlet task list` displaying active/done status, intent, criteria progress, and metadata.
- **Phase Bound TDD Checkpoint Engine (`Task 014`)**:
  - CLI subcommand `xgauntlet checkpoint <phase>` enforcing phase transitions, clean working tree, test state verification, and atomic git commit creation.

### 🛡️ Hardened & Security
- **P0 Security & Policy Boundary Hardening (`Task 015`)**:
  - Integrated `WasmPolicyEngine` directly into harness adapters (`HarnessAdapter::evaluate_invocation`) executing in-memory Wasmtime evaluation with fail-closed semantics.
  - Path traversal and workspace containment defense via `WorkspaceRelativePath` blocking escape attempts across all adapters.
  - Command chaining defense (`&&`, `;`, `|`) blocking privilege escalation behind whitelisted command prefixes.
  - Fail-closed task binding eliminating synthetic default-task fallbacks in the gauntlet pipeline.
  - Typesafe serde deserialization inside the WebAssembly policy engine security boundary.
  - Expanded anti-tamper manifest scopes (`.agents/`, `.github/`, `CONTEXT.md`, `CODING_STANDARDS.md`) and exact digest matching.

## [0.1.0] - 2026-09-06

### 🚀 Added
- **Zero-Daemon WASM Policy Verifier (`Task 002`)**:
  - Embedded zero-ambient-authority WebAssembly policy engine (`crates/gauntlet-policy-engine`) evaluated via in-memory Wasmtime host (`WasmRuntimeHost`).
  - Strict denials for destructive commands (`git push`, `rm -rf`, `git reset --hard`) and task-bound write authorizations.
- **Specification, Task & Aristotelian Glossary Gatekeeper (`Task 003`)**:
  - Shift-left CLI subcommand `check-spec` validating Open Knowledge Format (OKF) task packages and glossary invariants.
- **Evidence & Workspace Manifest Engine (`Task 004`)**:
  - Deterministic Canonical Workspace Manifest with Git-blob SHA-256 multi-digests and CRLF/LF line-ending immunity.
  - Two-Tier Trust Model (`LOCAL_UNATTESTED` vs `CI_ATTESTED`) and CLI subcommand `check-evidence`.
- **Gauntlet Execution Engine (`Task 005`)**:
  - Multi-layer fail-closed verification pipeline (`xgauntlet verify`) with timeouts and self-mutation invariant enforcement.
- **Vertical Slice Harness Adapters (`Task 006`)**:
  - Universal Pre-Tool Use interceptors and plugin validators for Google Antigravity, Claude Code, and OpenAI Codex.
- **Declarative Configuration & Multi-Stack Profiles (`Task 007`)**:
  - Schema validation for `gauntlet.toml` with presets for Rust, TypeScript/Node.js, Python, and Go via `check-config`.
- **Safe Non-Destructive Project Bootstrap Engine (`Task 008`)**:
  - Safe scaffolding subcommand `xgauntlet init` generating in-repo governance files without overwriting existing assets unless `--force` is given.
- **Fast Environment, Git & Toolchain Diagnostics (`Task 009`)**:
  - High-speed subcommand `xgauntlet doctor` performing sub-50ms host, git, governance, toolchain, and engine inspections.
- **Release Readiness Gatekeeper & Manifest Harmony Engine (`Task 010`)**:
  - Mechanical release gate `xgauntlet check-release` validating version harmony across manifests (`Cargo.toml`, `package.json`, `pyproject.toml`), `CHANGELOG.md` synchronization, and ADR coverage across `README.md` and `spec.md`.

### 🛡️ Hardened & Refactored
- **Code Review & Architecture Audit Remediation (`Task 011`)**:
  - Eliminated `.unwrap()` calls in production code across evidence manifest and release engine.
  - Consolidated ISO 8601 UTC timestamp generation into `features/evidence/time.rs`.
  - Fixed rustdoc intra-doc link warnings in `features/release/models.rs`.
  - Removed deprecated daemon documentation (`docs/supervisor-systemd.md`) aligning strictly with Zero-Daemon architecture (ADR 0007).
