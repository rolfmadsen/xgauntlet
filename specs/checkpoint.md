# Living Feature Specification: `checkpoint`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/checkpoint/`  
**Type**: `Stateless Phase-Bound TDD Checkpoint & Provenance Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0003](../docs/adr/0003-surgical-gatekeeper-and-no-remote-push.md), [ADR 0009](../docs/adr/0009-autonomous-tdd-inner-loop-and-boundary-human-gates.md), [ADR 0011](../docs/adr/0011-fast-track-worktree-inverse-proof-and-scoped-preflight.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md)

---

## 🎯 Purpose & Capability Boundary
The `checkpoint` feature enforces phase-bound TDD invariant verification (`SPEC`, `RED`, `GREEN`, `REFACTOR`, `DONE`) and creates atomic, strictly local conventional Git commits:
- **Orchestrator (`engine.rs`)**: `run_checkpoint(options)` resolves the target task, validates pending working-tree scope via `collect_pending_workspace_changes` + `validate_staged_files_scope` *before* invoking `git add -A` (ensuring `.git/index` is never dirtied on `ScopeViolation`), re-verifies staged files after staging, executes local commits, automatically unbinds matching `.xgauntlet/active_task` bindings after successful `DONE` sealing (preserving bindings on failure/rollback), generates state-aware `SessionHandoff` cards (`⏸️ SESSION PAUSE & HANDOFF` with remaining unchecked criteria for active mid-task handoffs vs. `🏁 SESSION HANDOFF` with manual user-only `git push` note on `DONE`), and appends `SessionLineageEntry` and test provenance into `verification-report.json`.
- **Pre-Flight Engine (`preflight.rs`, `scoped_tests.rs`, `reuse.rs`)**: `run_preflight_check(options)` validates phase-specific invariants before commit creation:
  - `SPEC`: Validates OKF v0.2 task specification readiness (`check_task_specification`).
  - `RED`: Runs scoped `test_refs` targets (`resolve_preflight_test_layers` / `resolve_scoped_test_command`) — prioritizing explicit `[[test]]` entries in `Cargo.toml`, resolving single-binary harnesses (`tests/<harness>.rs`, `tests/<harness>/main.rs`, `tests/<harness>_acceptance.rs`) with `<submodule>::` filter (without `main::` on the harness entrypoint itself), and propagating layer timeouts — and verifies that expected test assertions fail rather than production syntax/manifest errors.
  - `GREEN` / `REFACTOR`: Verifies born-green test provenance (`enforce_born_green_provenance`: `detect_born_green_tests` + `verify_inverse_test_failure`), confirms all scoped `test_refs` pass, enforces the Self-Mutation Invariant in `REFACTOR`, and surfaces non-blocking shift-left `check-architecture` warnings (including `StructuralGodFileDetected`, excluding `RatchetBaselineUnreadable`) via `CheckpointResult.details`.
  - `DONE`: Confirms preceding `RED` commit (for both standard TDD and 2-step Fast-Track `RED -> DONE` bugfixes with `intent: bug`, `scope.len() <= 3`, no wildcards). Reuses a matching `PASSED` or `PARTIAL` `verification-report.json` (`can_reuse_verified_report`) when all mandatory layers passed, `unresolved_criteria` is empty, `source_manifest_digest_pre == source_manifest_digest_post`, and strict `verify_workspace_state_match` (`source_manifest_digest_post`, `config_digest`, `policy_digest`, `task_digest`) plus full-layer `check_definitions_digest` match current state (unless `--force-verify` is set); otherwise runs the full `execute_gauntlet_pipeline` verification.
- **Git & Provenance (`git.rs` & `provenance.rs`)**: Formats conventional commit messages (`compose_commit_message`), stages and commits locally without remote publication (capturing internal git command stdout so raw `git rev-parse` SHAs never leak to CLI stdout), and extracts/verifies test provenance.

## 🚫 Invariants
- Never executes `git push`, `git reset --hard`, `git clean -f`, or any remote publication action (ADR 0003).
- Never bypasses full Gauntlet pipeline verification or evidence sealing in `DONE` unless `--skip-verify` is explicitly requested.
- Never commits files outside the active task's declared `scope` / `test_refs` (apart from canonical governance/evidence files).

## 📋 Relaterede Tasks
- [Task 014: Phase Checkpoint Engine](../tasks/archive/014-phase-checkpoint-engine.md)
- [Task 032: Enforce RED-First Test Provenance and Born-Green Detection](../tasks/archive/032-enforce-red-first-test-provenance-and-born-green-detection.md)
- [Task 052: DX Fast-Track and Hook Hardening](../tasks/archive/052-dx-fast-track-and-hook-hardening.md)
- [Task 056: Simplify Fast-Track and Retire Worktree Inverse Proof](../tasks/archive/056-simplify-fast-track-and-retire-worktree-inverse-proof.md)
- [Task 064: Static Checkpoint Commands and Harness Auto-Allow](../tasks/archive/064-static-checkpoint-commands-and-harness-auto-allow.md)
- [Task 084: Reduce Policy Hook, Done-Transition & Sandbox Checkpoint Friction](../tasks/archive/084-reduce-policy-and-checkpoint-sandbox-friction.md)
- [Task 093: Multi-Agent Worktree Workflow, Coexistence Policy & Runtime/Evidence Hygiene](../tasks/archive/093-multi-agent-worktree-and-runtime-hygiene.md)
- [Task 100: Auto-unbind done active_task and prevent hook deadlock on Task NONE](../tasks/archive/100-auto-unbind-done-task-and-avoid-hook-deadlock.md)
- [Task 111: Antigravity UI/Control Tool Allowlist & Checkpoint Stdout Hygiene](../tasks/archive/111-antigravity-ui-control-allowlist-and-checkpoint-stdout-hygiene.md)
- [Task 118: Rust Build- og Verifikations-DX: Digest-reuse ved DONE, Single-Binary Scoped Tests & build.rs-guard](../tasks/archive/118-rust-build-and-verification-dx.md)
- [Task 116: Session Saturation Visibility, Accurate Telemetry & Mid-Task Handoff Boundaries](../tasks/archive/116-session-saturation-visibility-and-handoff-boundaries.md)
- [Task 123: Atomic Checkpoint Scope Check & Verify Pipeline Hygiene](../tasks/archive/123-atomic-checkpoint-scope-and-verify-pipeline-hygiene.md)
- [Task 132: Read-Only Topology Policy, Provenance Order & Verify --layer Fix](../tasks/archive/132-readonly-topology-provenance-order-and-verify-layer.md)

