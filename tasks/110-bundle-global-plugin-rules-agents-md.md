---
type: Task Package
title: "Task 110: Bundle Global Plugin rules/AGENTS.md & Slim Repo-Local AGENTS.md"
description: "Bundle global rules/AGENTS.md i xGauntlet-pluginen (bundle.rs + installer.rs) jf. Antigravity plugin-specifikationen, så HUD-protokollen (inkl. Session: og 🗺️ [Arch]) og generelle xGauntlet-regler vedligeholdes ét globalt sted og projekternes lokale .agents/AGENTS.md slankes (med --standalone-option i xgauntlet init)."
status: draft
intent: enhancement
generated: { by: process:antigravity-task-init, at: "2026-11-22T15:40:00Z" }
tags: [plugin, rules, agents-md, hud, scaffold, antigravity]
scope:
  - "tasks/110-bundle-global-plugin-rules-agents-md.md"
  - ".agents/plugins/xgauntlet/rules/AGENTS.md"
  - ".agents/AGENTS.md"
  - "crates/xgauntlet-core/src/features/plugin/bundle.rs"
  - "crates/xgauntlet-core/src/features/plugin/installer.rs"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/validation.rs"
  - "crates/xgauntlet-core/src/features/scaffold/models.rs"
  - "crates/xgauntlet-core/src/features/scaffold/engine.rs"
  - "crates/xgauntlet-core/src/features/scaffold/templates.rs"
  - "crates/xgauntlet-cli/src/main.rs"
test_refs:
  - "crates/xgauntlet-core/tests/task_110_plugin_rules_bundle_test.rs"
  - "crates/xgauntlet-core/tests/plugin_distribution_test.rs"
  - "crates/xgauntlet-core/tests/scaffold_engine_test.rs"
---

# Task 110: Bundle Global Plugin `rules/AGENTS.md` & Slim Repo-Local `AGENTS.md`

**Status**: `DRAFT`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-22`

---

## 🎯 Formål

Flyt xGauntlets generelle, tværgående agent-regler og HUD-skabelon ud af hvert enkelt projekts lokale `.agents/AGENTS.md` og ind i Antigravity-pluginens officielle always-on regelsti `plugins/xgauntlet/rules/AGENTS.md` (jf. Antigravity plugin-specifikationen: `rules/AGENTS.md` merges automatisk ind i det aktive regelsæt i alle projekter, i modsætning til `skills/*/SKILL.md` som bruger progressive disclosure):

1. **Single Source of Truth i Global Plugin (`~/.gemini/config/plugins/xgauntlet/rules/AGENTS.md`)**: Indeholder Standard Response HUD Protocol (inkl. `Session: <Optimal|Aging|Saturated> (<N> turns • ~<tok>)`, `🗺️ [Arch](architecture.md)` og Smart Kadence), oversigt over de 6 suveræne skills, `spec.md`- og ADR-governance, OKF v0.2 task-struktur, 4-trins Intent-to-Task sparring, Core Development Loop og Lokal TDD Checkpoint-protokol (ADR 0003). Opdateres én gang via `xgauntlet plugin install` og slår straks igennem på tværs af alle projekter uden drift.
2. **Slank projekt-lokal `.agents/AGENTS.md` + `--standalone` fallback**: `xgauntlet init` opretter som standard en slank, projekt-specifik `.agents/AGENTS.md` (~15–25 linjer med projektkontekst, arkitektur og lokale testkonventioner), mens `xgauntlet init --standalone` genererer den fulde selvstændige `.agents/AGENTS.md` til teams eller harnesses uden global Antigravity-plugin (f.eks. Claude Code/Codex).

---

## 📋 Acceptance Criteria

- [ ] **AC1 (Kanonisk Plugin-regel & Embedding i `bundle.rs`)**: Opret `.agents/plugins/xgauntlet/rules/AGENTS.md` med de komplette, opdaterede xGauntlet-procesregler inkl. aktuel 5-linjers HUD-skabelon (`Session:` + `🗺️ [Arch]`), og eksponér den via `include_str!` i `crates/xgauntlet-core/src/features/plugin/bundle.rs` (f.eks. `get_embedded_rules_agents_md()`).
- [ ] **AC2 (Installation & Auto-Sync i `installer.rs` + Validering i `validation.rs`)**: `install_into_directory` i `crates/xgauntlet-core/src/features/plugin/installer.rs` installerer `rules/AGENTS.md` i plugin-målmappen og opdaterer den ved indholdsændring på linje med `plugin.json`/`hooks.json` (respekterer `dry_run`), så opgraderinger automatisk ruller ud ved `xgauntlet plugin install`. `crates/xgauntlet-core/src/features/adapters/antigravity/validation.rs` validerer `rules/AGENTS.md`, når `rules/` findes.
- [ ] **AC3 (Slank lokal `.agents/AGENTS.md` & `--standalone` i `xgauntlet init`)**: Udvid `ScaffoldOptions` (`crates/xgauntlet-core/src/features/scaffold/models.rs`), `run_scaffold`/`templates.rs` og `Commands::Init` (`crates/xgauntlet-cli/src/main.rs`) med `--standalone`-flaget: standard-scaffoldet `.agents/AGENTS.md` fokuserer på projekt-specifik kontekst og henviser til global xGauntlet-plugin-regel, mens `--standalone` bevarer den fulde selvstændige `.agents/AGENTS.md` inkl. HUD-protokol og TDD-loop (samt dogfooding-alignment af xGauntlets egen `.agents/AGENTS.md` og `scaffold_engine_test.rs`).
- [ ] **AC4 (Isolerede tests & Living Spec ved aktivering)**: Dedikerede tests i `crates/xgauntlet-core/tests/task_110_plugin_rules_bundle_test.rs` verificerer embedded `rules/AGENTS.md`-indhold (inkl. `Session:` og `🗺️ [Arch]`), installation/opdatering i temp-target-dir, plugin-validering samt slank vs. `--standalone` scaffolding i `xgauntlet init`; ved aktivering af opgaven oprettes/bindes relevant living feature spec jf. ADR 0013.

---

## 🚫 Must NOT

- Må **IKKE** placere altid-aktive HUD-regler udelukkende i `skills/*/SKILL.md` (skills bruger progressive disclosure og loades ikke ved hvert turn).
- Må **IKKE** overskrive en eksisterende projekt-lokal `.agents/AGENTS.md` uden `--force` under `xgauntlet init` (bevar non-destructive scaffold-garantien).
- Må **IKKE** bryde bagudkompatibilitet for teams/harnesses uden global Antigravity-plugin (`--standalone` skal levere den fulde regelpakke).
- Må **IKKE** udføre remote publication (`git push`) eller destruktive git-operationer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-22: Oprettet draft-opgavepakke for bundling af global plugin `rules/AGENTS.md` og slank projekt-lokal `.agents/AGENTS.md` med `--standalone`-option. Living feature spec bindes ved aktivering.

---

## 🧪 Verifikation

- **RED Test-hypoteser**:
  1. `run_plugin_install` skriver i dag ingen `rules/AGENTS.md` til målmappen, og `bundle.rs` eksponerer ingen indlejret `rules/AGENTS.md`.
  2. `run_scaffold` har i dag ingen `standalone`-option og duplikerer fortsat hele HUD- og TDD-protokollen i alle nye projekters `.agents/AGENTS.md`.
- `xgauntlet check-spec -t 110`
- `cargo test -p xgauntlet-core --test task_110_plugin_rules_bundle_test`
- `cargo test -p xgauntlet-core --test plugin_distribution_test`
- `cargo test -p xgauntlet-core --test scaffold_engine_test`
- `cargo run -p xgauntlet-cli -- verify`
