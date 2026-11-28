# Living Feature Specification: `gauntlet`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/gauntlet/`  
**Type**: `Stateless Multi-Layer Verification Pipeline Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0005](../docs/adr/0005-two-tier-verification-and-attestation-model.md), [ADR 0007](../docs/adr/0007-local-transparent-supervisor-and-wasm-verifier.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md)

---

## 🎯 Purpose & Capability Boundary
The `gauntlet` feature executes sequential, fail-closed multi-layer verification pipelines (`runner.rs`, `pipeline.rs`, `models.rs`):
- **Sequential Fail-Closed Execution & Self-Mutation Guard**: Runs configured verification layers with per-layer timeouts (`exit 124` on timeout), compares pre- and post-execution `CanonicalWorkspaceManifest` digests, and halts on required layer failures or self-mutation.
- **Streaming Capture & Bounded Tail-Logs (`runner.rs`)**: Continuously drains child `stdout`/`stderr` into bounded tail buffers (4 MiB cap) so partial output is preserved on both failure and timeout, persisted under `.xgauntlet/logs/`, and surfaced as the last ~30 lines + log path in CLI output.
- **Diagnostic Verdicts & Margin Warnings (`verify`)**: Prints explicit `unresolved_criteria` when `Verdict: [INCOMPLETE]` (plus an early `stderr` warning when `!json`) and highlights passing layers at `>= 85%` of `timeout_seconds` with a yellow margin warning.

## 🚫 Invariants
- Never spawns background daemons or external service managers.
- Never deadlocks on child `stdout`/`stderr` OS pipe buffers.
- Caps capture buffers (4 MiB tail) and keeps `.xgauntlet/logs/` gitignored and excluded from Self-Mutation workspace manifests and checkpoint staging.
- Fails closed on required layer failure, timeout, or workspace self-mutation.

## 📋 Relaterede Tasks
- [Task 113: Verify `[INCOMPLETE]`-årsager, Timeout/Failure Tail-Logs & Margin-Advarsel](../tasks/archive/113-verify-incomplete-reasons-and-timeout-tail-logs.md)
