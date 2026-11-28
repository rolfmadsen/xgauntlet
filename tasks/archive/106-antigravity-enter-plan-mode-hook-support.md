---
type: Task Package
title: "Task 106: Antigravity enter_plan_mode Hook Whitelist Support"
description: "Klassificer Antigravitys plan-mode kontrolværktøj ('enter_plan_mode') som sikker ikke-muterende handling i AntigravityAdapter::normalize_tool_call og HarnessAdapter::evaluate_invocation (Fast-Track modstykke til Task 086 for exit_plan_mode)."
status: done
intent: bug
generated: { by: process:antigravity-task-init, at: "2026-11-22T15:40:00Z" }
tags: [antigravity, adapter, hooks, bugfix, fast-track]
scope:
  - "crates/xgauntlet-core/src/features/adapters/antigravity/mod.rs"
  - "crates/xgauntlet-core/src/features/adapters/models.rs"
test_refs:
  - "crates/xgauntlet-core/tests/antigravity_adapter_test.rs"
---

# Task 106: Antigravity `enter_plan_mode` Hook Whitelist Support

**Status**: `DONE`
**Intent**: `🐛 BUG FIX`
**Oprettet**: `2026-11-22`

---

## 🎯 Formål

Modstykke til Task 086 (`exit_plan_mode`). Når Google Antigravity kalder `enter_plan_mode`, falder `AntigravityAdapter::normalize_tool_call` (i `crates/xgauntlet-core/src/features/adapters/antigravity/mod.rs`) igennem til `ToolActionType::Other` (`4038`), og `HarnessAdapter::evaluate_invocation` (`is_whitelisted_dialogue` i `crates/xgauntlet-core/src/features/adapters/models.rs`) afviser tom-sti read-kald (`4000`), hvilket blokerer skift tilbage til plan-mode fail-closed i `PreToolUse`.

Med 2 konkrete kildefiler i `scope` (`<= 3`, ingen wildcards) og `intent: bug` kvalificerer opgaven til den accelererede 2-trins Fast-Track Bugfix Lane jf. ADR 0011.

---

## 📋 Acceptance Criteria

- [x] **AC1 — Whitelist `enter_plan_mode` i `AntigravityAdapter` & `HarnessAdapter`:**
  - `AntigravityAdapter::normalize_tool_call` i `crates/xgauntlet-core/src/features/adapters/antigravity/mod.rs` klassificerer `"enter_plan_mode"` som `ToolActionType::ReadFile` med tom `target_resource` (på linje med `"exit_plan_mode"` og `"ask_question"`).
  - `HarnessAdapter::evaluate_invocation` (`is_whitelisted_dialogue`) i `crates/xgauntlet-core/src/features/adapters/models.rs` whitelister `"enter_plan_mode"` for ikke-filsystem kontrolhandlinger uden filsti.
- [x] **AC2 — Regressionstest i `antigravity_adapter_test.rs`:**
  - `crates/xgauntlet-core/tests/antigravity_adapter_test.rs` beviser, at `"enter_plan_mode"` normaliseres til `ToolActionType::ReadFile` og returnerer `decision: "allow"` (exit 0) både under `Task: NONE` og med aktiv task, mens ukendte værktøjer fortsat afvises fail-closed som `ToolActionType::Other` (`4038`).

---

## 🚫 Must NOT

- Må **IKKE** lempe fail-closed politikken for ukendte, muterende eller shell-eksekverende værktøjer (`ToolActionType::Other` → `4038` skal fortsat blokeres).
- Må **IKKE** ændre adapter-kontrakter for øvrige harnesses (`claude_code`, `codex`, `mistral`).
- Må **IKKE** udføre remote publication (`git push`) eller destruktive git-operationer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-22: Oprettet draft-opgavepakke som Fast-Track bugfix modstykke til Task 086 (`exit_plan_mode`).
- 2026-11-22: Aktiveret som ACTIVE (Fast-Track Bugfix Lane jf. ADR 0011).
- 2026-11-22: Implementeret whitelisting af `enter_plan_mode` i `AntigravityAdapter::normalize_tool_call` og `HarnessAdapter::evaluate_invocation` samt regressionstest i `antigravity_adapter_test.rs`.

---

## 🧪 Verifikation

- **RED Test-hypotese**: `AntigravityAdapter::handle_hook` på `PreToolUse`-payload med `toolCall.name == "enter_plan_mode"` afvises i dag med `4038` (`ToolActionType::Other`); efter rettelse tillades den (exit 0, `decision: "allow"`).
- `xgauntlet check-spec -t 106`
- `cargo test -p xgauntlet-core --test antigravity_adapter_test`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
