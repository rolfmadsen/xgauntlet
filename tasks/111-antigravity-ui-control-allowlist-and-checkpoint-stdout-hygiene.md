---
type: Task Package
title: "Task 111: Antigravity UI/Control Tool Allowlist & Checkpoint Stdout Hygiene"
description: "Whitelist Antigravitys ikke-muterende UI- og oprydningsværktøjer (update_focus, update_steps samt manage_task med list/status/kill) i PreToolUse på tværs af faser (behold send_input fail-closed), og fjern ukaptureret 40-tegns git rev-parse SHA-læk i checkpoint stdout."
status: done
intent: enhancement
feature: adapters
spec_ref: "specs/adapters.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T16:45:00Z" }
tags: [antigravity, adapter, hooks, checkpoint, dx]
scope:
  - "tasks/111-antigravity-ui-control-allowlist-and-checkpoint-stdout-hygiene.md"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/mod.rs"
  - "crates/xgauntlet-core/src/features/adapters/models.rs"
  - "crates/xgauntlet-core/src/features/adapters/delegation.rs"
  - "crates/xgauntlet-core/src/features/checkpoint/git.rs"
  - "specs/adapters.md"
  - "specs/checkpoint.md"
test_refs:
  - "crates/xgauntlet-core/tests/antigravity_adapter_test.rs"
  - "crates/xgauntlet-cli/tests/task_111_checkpoint_stdout_test.rs"
---

# Task 111: Antigravity UI/Control Tool Allowlist & Checkpoint Stdout Hygiene

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-28`

---

## 🎯 Formål

Fjern tilbagevendende friktion i Antigravity-sessioner og `xgauntlet checkpoint`:
1. Whitelist Antigravitys ikke-muterende UI- og status-/oprydningsværktøjer (`update_focus`, `update_steps` og `manage_task` med `Action` `list | status | kill`) i `PreToolUse` på tværs af alle faser (`Task: NONE` og aktiv opgave), mens `manage_task` med `send_input` og ukendte værktøjer fortsat afvises fail-closed (`4038`).
2. Fjern den ukapturerede 40-tegns `git rev-parse` commit-SHA på linje 1 i `xgauntlet checkpoint` stdout før `=== xGauntlet Phase Checkpoint Engine ===`.

---

## 📋 Acceptance Criteria

- [x] **AC1 (`update_focus` & `update_steps` i AntigravityAdapter, HarnessAdapter & delegation):** `AntigravityAdapter::normalize_tool_call` klassificerer `"update_focus"` og `"update_steps"` (case-insensitive) som `ToolActionType::ReadFile` med tom `target_resource`, `HarnessAdapter::evaluate_invocation` (`is_whitelisted_dialogue`) tillader tom sti for begge, og `delegation::is_read_only_tool_name` inkluderer dem. Begge tillades (exit 0, `decision: "allow"`) både under `Task: NONE` og med aktiv task.
- [x] **AC2 (`manage_task` med `list | status | kill` tilladt; `send_input` & ukendte actions fortsat fail-closed):** `AntigravityAdapter::normalize_tool_call` tillader `manage_task` med `Action` i `list | status | kill` (case-insensitive) som `ToolActionType::ReadFile` med tom `target_resource` på tværs af faser (`Task: NONE` og aktiv task), mens `send_input`, ukendte/manglende actions og ukendte tools fortsat normaliseres til `ToolActionType::Other` og afvises fail-closed (`4038`).
- [x] **AC3 (Ingen ukaptureret git-SHA i `checkpoint` stdout):** `stage_workspace_changes` og `commit_post_evidence_files` i `crates/xgauntlet-core/src/features/checkpoint/git.rs` bruger `.output()` (fremfor `.status()`) på samtlige interne `git`-kald (især `git rev-parse --verify --quiet HEAD`), så `xgauntlet checkpoint` aldrig udskriver en rå 40-tegns commit-SHA før `=== xGauntlet Phase Checkpoint Engine ===`.
- [x] **AC4 (Isolerede accepttests & opdaterede living specs):** Regressionstests i `crates/xgauntlet-core/tests/antigravity_adapter_test.rs` og `crates/xgauntlet-cli/tests/task_111_checkpoint_stdout_test.rs` dækker AC1–AC3, og `specs/adapters.md` + `specs/checkpoint.md` opdateres med Task 111.

---

## 🚫 Must NOT

- Må **IKKE** lempe fail-closed politikken for `manage_task(send_input)`, ukendte/muterende værktøjer (`ToolActionType::Other` → `4038`) eller andre harnesses.
- Må **IKKE** udføre remote publication (`git push`) eller destruktive git-kommandoer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-28: Oprettet aktiv opgavepakke for Task 111.
- 2026-11-28: Implementeret allowlist for `update_focus`, `update_steps` og `manage_task(list|status|kill)`, rettet rå `git rev-parse` SHA-læk i `checkpoint/git.rs`, opdateret `specs/adapters.md` + `specs/checkpoint.md`, og bestået regressionstests + `fmt` + `clippy`.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec --context`
- `cargo test -p xgauntlet-core --test antigravity_adapter_test`
- `cargo test -p xgauntlet-cli --test task_111_checkpoint_stdout_test`
- `cargo run -p xgauntlet-cli -- verify --task 111 --save`
