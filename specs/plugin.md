# Living Feature Specification: `plugin`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/plugin/`  
**Type**: `Stateless Global Plugin Distribution Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0003](../docs/adr/0003-surgical-gatekeeper-and-no-remote-push.md), [ADR 0008](../docs/adr/0008-sovereign-agentic-sdlc-task-scoping-and-design-tokens.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md)

---

## 🎯 Purpose & Capability Boundary
The `plugin` feature packages and distributes xGauntlet's embedded sovereign skill suite, plugin manifest, and hook configuration across local AI harnesses (`run_plugin_install(options)` $\to$ `Result<PluginInstallReport, PluginError>`):
- **Embedded Assets (`bundle.rs`)**: Exposes the 6 canonical sovereign skills (`discover`, `spec`, `tdd`, `review`, `diagnose`, `release`), companion format specs, `plugin.json`, `hooks.json`, and always-on global plugin rules (`rules/AGENTS.md` via `get_embedded_rules_agents_md()`, plain Markdown without YAML frontmatter, < 24,000 bytes) via `include_str!`.
- **Harness Discovery (`discovery.rs`)**: Detects installed Antigravity, Claude Code, OpenAI Codex, and Mistral Vibe directories cross-platform (`Linux`, `macOS`, `Windows`).
- **Installer & Hook Path Resolution (`installer.rs`)**: Installs plugin manifests, hooks, always-on `rules/AGENTS.md`, and skills into target directories. Managed plugin assets (`plugin.json`, `hooks.json`, `rules/AGENTS.md`) auto-sync on content drift even when `force = false` (respecting `dry_run`), while user-customized `skills/` remain preserved when `force = false`. When `std::env::current_exe()` points inside a version-pinned bootstrapper cache directory (`~/.cache/xgauntlet/vX.Y.Z/...`, `$XDG_CACHE_HOME/xgauntlet/vX.Y.Z/...`, `%LOCALAPPDATA%\xgauntlet\vX.Y.Z\...`), `hooks.json` falls back to the unpinned launcher commands (`xgauntlet hook antigravity` and `xgauntlet telemetry --format antigravity-hook`). Explicit non-cached stable binary paths are preserved (and quoted if containing whitespace). Also cleans duplicate Antigravity `settings.json` hook registrations.
- **Visual Diagram**: [docs/architecture/plugin.md](../docs/architecture/plugin.md) • [Full Architecture](../architecture.md)

## 🚫 Invariants
- Never embed version-pinned cache paths (`xgauntlet/vX.Y.Z/...`) into global `hooks.json`.
- Always ship `rules/AGENTS.md` as plain Markdown without YAML frontmatter and within Antigravity's 24,000-byte per-file rule cap.
- Non-destructive installation preserves user-customized skills when `force = false`.
- `dry_run = true` performs zero filesystem writes.

## 📋 Relaterede Tasks
- [Task 107: Unpinned Plugin Hook Paths & Extended Doctor Drift Diagnostics](../tasks/archive/107-plugin-unpinned-hooks-and-doctor-drift-diagnostics.md)
- [Task 110: Bundle Global Plugin rules/AGENTS.md & Slim Repo-Local AGENTS.md](../tasks/archive/110-bundle-global-plugin-rules-agents-md.md)
