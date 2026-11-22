# Living Feature Specification: `plugin`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/plugin/`  
**Type**: `Stateless Global Plugin Distribution Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0003](../docs/adr/0003-surgical-gatekeeper-and-no-remote-push.md), [ADR 0008](../docs/adr/0008-sovereign-agentic-sdlc-task-scoping-and-design-tokens.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md)

---

## 🎯 Purpose & Capability Boundary
The `plugin` feature packages and distributes xGauntlet's embedded sovereign skill suite, plugin manifest, and hook configuration across local AI harnesses (`run_plugin_install(options)` $\to$ `Result<PluginInstallReport, PluginError>`):
- **Embedded Assets (`bundle.rs`)**: Exposes the 6 canonical sovereign skills (`discover`, `spec`, `tdd`, `review`, `diagnose`, `release`), companion format specs, `plugin.json`, and `hooks.json` via `include_str!`.
- **Harness Discovery (`discovery.rs`)**: Detects installed Antigravity, Claude Code, OpenAI Codex, and Mistral Vibe directories cross-platform (`Linux`, `macOS`, `Windows`).
- **Installer & Hook Path Resolution (`installer.rs`)**: Installs plugin manifests, hooks, and skills into target directories. When `std::env::current_exe()` points inside a version-pinned bootstrapper cache directory (`~/.cache/xgauntlet/vX.Y.Z/...`, `$XDG_CACHE_HOME/xgauntlet/vX.Y.Z/...`, `%LOCALAPPDATA%\xgauntlet\vX.Y.Z\...`), `hooks.json` falls back to the unpinned launcher commands (`xgauntlet hook antigravity` and `xgauntlet telemetry --format antigravity-hook`). Explicit non-cached stable binary paths are preserved (and quoted if containing whitespace). Also cleans duplicate Antigravity `settings.json` hook registrations.
- **Visual Diagram**: [docs/architecture/plugin.md](../docs/architecture/plugin.md) • [Full Architecture](../architecture.md)

## 🚫 Invariants
- Never embed version-pinned cache paths (`xgauntlet/vX.Y.Z/...`) into global `hooks.json`.
- Non-destructive installation preserves user-customized skills when `force = false`.
- `dry_run = true` performs zero filesystem writes.

## 📋 Relaterede Tasks
- [Task 107: Unpinned Plugin Hook Paths & Extended Doctor Drift Diagnostics](../tasks/107-plugin-unpinned-hooks-and-doctor-drift-diagnostics.md)
