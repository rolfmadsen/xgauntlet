# Living Feature Specification: `doctor`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/doctor/`  
**Type**: `Stateless Workspace Diagnostics Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0003](../docs/adr/0003-surgical-gatekeeper-and-no-remote-push.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md), [ADR 0014](../docs/adr/0014-worktree-isolated-multi-agent-and-subagent-supervision.md)

---

## 🎯 Purpose & Capability Boundary
The `doctor` feature provides fast (<50ms), side-effect-free host, repository, governance, toolchain, WASM engine, and AI harness diagnostics (`run_doctor(options)` $\to$ `Result<DoctorReport, DoctorError>`):
- **Host & Git (`checks/host.rs`, `checks/git.rs`)**: Platform OS/arch, engine version, writable temp directory, Git binary, worktree detection, author identity, `push.followTags`, and cleanliness checks.
- **Governance (`checks/governance.rs`)**: Validates `gauntlet.toml`/`gauntlet.json`, composite TypeScript build mode, `spec.md`, `CONTEXT.md` glossary, `tasks/` directory, stale `.xgauntlet/active_task` bindings (via `StaleTaskBinding::warning_message()`), `docs/adr/`, `.agents/hooks.json`, Cargo test harness consolidation, and outdated local HUD templates in `.agents/AGENTS.md` missing the `Session:` telemetry field (without triggering false positives on slim project-only `.agents/AGENTS.md` files).
- **Toolchains & Engine (`checks/toolchains.rs`, `checks/engine_check.rs`)**: Stack profile detection, compiler/linter binary availability, and embedded WASM policy runtime smoke verification.
- **Harnesses (`checks/harnesses.rs`)**: Discovers installed AI harnesses, checks global `plugin.json` version parity against `crate::VERSION`, detects version-pinned cache paths in global `hooks.json`, and detects duplicate xGauntlet hook registrations across `~/.gemini/settings.json`, workspace-local `.agents/hooks.json`, and global plugin `hooks.json`.
- **Visual Diagram**: [docs/architecture/doctor.md](../docs/architecture/doctor.md) • [Full Architecture](../architecture.md)

## 🚫 Invariants
- Never mutate workspace or host files when `options.fix == false` (strictly side-effect-free diagnostics).
- Keep diagnostic inspection sub-50ms without spawning background daemons or network requests.
- Never emit false-positive HUD warnings for slim `.agents/AGENTS.md` files that do not embed a local HUD template.
- Keep individual source files within `max_file_lines = 800`.

## 📋 Relaterede Tasks
- [Task 107: Unpinned Plugin Hook Paths & Extended Doctor Drift Diagnostics](../tasks/archive/107-plugin-unpinned-hooks-and-doctor-drift-diagnostics.md)
