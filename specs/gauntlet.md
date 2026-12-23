# Living Feature Specification: `gauntlet`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/gauntlet/`  
**Type**: `Stateless Multi-Layer Verification Pipeline Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0005](../docs/adr/0005-two-tier-verification-and-attestation-model.md), [ADR 0007](../docs/adr/0007-local-transparent-supervisor-and-wasm-verifier.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md)

---

## 🎯 Purpose & Capability Boundary
The `gauntlet` feature executes sequential, fail-closed multi-layer verification pipelines (`runner.rs`, `pipeline.rs`, `models.rs`):
- **Sequential Fail-Closed Execution, Pre-Manifest Diagram Sync & Self-Mutation Guard**: When `save_evidence` is enabled, synchronizes `architecture.mermaid`, `architecture.md`, and `docs/architecture/<feature>.md` *before* computing `manifest_pre` (never mutating the tree after `manifest_post`), runs configured verification layers with per-layer timeouts (`exit 124` on timeout) and `XGAUNTLET_VERIFY_ACTIVE=1` injected into child layer environments (`VERIFY_ACTIVE_ENV_VAR`), compares pre- and post-execution `CanonicalWorkspaceManifest` digests, and halts on required layer failures or self-mutation.
- **Fail-Fast on Unresolved Criteria (`--allow-incomplete`, `--layer`)**: Returns `[INCOMPLETE]` immediately without executing build/test layers or overwriting `verification-report.json` when the target task still has unchecked `- [ ]` acceptance criteria, unless `allow_incomplete` (`--allow-incomplete`) is explicitly enabled. CLI `xgauntlet verify --layer <name>` runs the selected layer diagnostically even with unchecked `- [ ]` criteria (without saving evidence by default) while full `xgauntlet verify` continues to fail fast.
- **Streaming Capture & Bounded Tail-Logs (`runner.rs`)**: Continuously drains child `stdout`/`stderr` into bounded tail buffers (4 MiB cap) so partial output is preserved on both failure and timeout, persisted under `.xgauntlet/logs/`, and surfaced as the last ~30 lines + log path in CLI output.
- **Diagnostic Verdicts, Auto-Save & Timeout Classification (`verify`, `diagnostics/parser.rs`)**: Full `xgauntlet verify` (without `--layer`) defaults `save_evidence` to the configured `gauntlet.toml` value (`save_evidence = true`), with `--no-save` for read-only dry runs and `--save` preserved for explicit saves (including `--layer` runs). Emits early `stderr` warnings when `!json` for unresolved criteria or unguarded Rust `build.rs` scripts (`cargo::rerun-if-changed`), highlights passing layers at `>= 85%` of `timeout_seconds`, and distinguishes compile/link/file-lock timeouts (`exit 124`) from hanging test-execution timeouts with targeted remediation hints.
- **Bounded Evidence Reports & Lineage Windows (`checkpoint/provenance_summary.rs`, `evidence/report.rs`)**: Scopes `test_provenance` in `verification-report.json` strictly to the current task in chronological order (oldest first, newest last; duplicates updated and moved to the newest position; capped at `MAX_REPORT_PROVENANCE_ENTRIES = 50` by dropping the oldest entries from the front) and replaces raw multi-line compiler/test logs in `failure_output` with a compact single-line summary (`<= 240` chars) paired with the full SHA-256 `failure_digest`. Renders only the latest `MAX_MARKDOWN_LINEAGE_ENTRIES = 20` lineage rows (with total count and preceding chain anchor digest) and `MAX_MARKDOWN_PROVENANCE_ENTRIES = 25` newest provenance rows in `evidence.md` while keeping the entire cryptographically chained `SessionLineageTrail` intact in `verification-report.json`.

## 🚫 Invariants
- Never spawns background daemons or external service managers.
- Never deadlocks on child `stdout`/`stderr` OS pipe buffers.
- Caps capture buffers (4 MiB tail) and keeps `.xgauntlet/logs/` gitignored and excluded from Self-Mutation workspace manifests and checkpoint staging.
- Fails closed on required layer failure, timeout, or workspace self-mutation.

## 📋 Relaterede Tasks
- [Task 113: Verify `[INCOMPLETE]`-årsager, Timeout/Failure Tail-Logs & Margin-Advarsel](../tasks/archive/113-verify-incomplete-reasons-and-timeout-tail-logs.md)
- [Task 118: Rust Build- og Verifikations-DX: Digest-reuse ved DONE, Single-Binary Scoped Tests & build.rs-guard](../tasks/archive/118-rust-build-and-verification-dx.md)
- [Task 123: Atomic Checkpoint Scope Check & Verify Pipeline Hygiene](../tasks/archive/123-atomic-checkpoint-scope-and-verify-pipeline-hygiene.md)
- [Task 124: Bounded Evidence Reports & PreToolUse Matcher Hygiene](../tasks/archive/124-bounded-evidence-reports-and-pretooluse-matcher-hygiene.md)
- [Task 132: Read-Only Topology Policy, Provenance Order & Verify --layer Fix](../tasks/archive/132-readonly-topology-provenance-order-and-verify-layer.md)
- [Task 133: SHA-256 Hex Encoding Compatibility for sha2 0.11](../tasks/133-sha2-hex-encoding-compatibility.md)
