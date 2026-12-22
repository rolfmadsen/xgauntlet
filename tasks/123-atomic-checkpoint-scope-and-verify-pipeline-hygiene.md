---
type: Task Package
title: "Task 123: Atomic Checkpoint Scope Check & Verify Pipeline Hygiene"
description: "Valider scope før git add i checkpoint, synkroniser diagrammer før manifest_pre i verify, gør verify fail-fast på uafkrydsede AC'er med XGAUNTLET_VERIFY_ACTIVE=1, og shift-left check-architecture til GREEN preflight."
status: done
intent: enhancement
feature: checkpoint
spec_ref: "specs/checkpoint.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T09:40:00Z" }
tags: [checkpoint, gauntlet, verify, scope, pipeline, architecture, dx]
scope:
  - "tasks/123-atomic-checkpoint-scope-and-verify-pipeline-hygiene.md"
  - "crates/xgauntlet-core/src/features/checkpoint/**"
  - "crates/xgauntlet-core/src/features/gauntlet/**"
  - "crates/xgauntlet-cli/src/**"
  - "specs/checkpoint.md"
  - "specs/gauntlet.md"
  - "gauntlet.toml"
  - "crates/xgauntlet-core/tests/checkpoint_verify_pipeline_hygiene_test.rs"
  - "crates/xgauntlet-core/tests/fast_track_and_scoped_checkpoint_test.rs"
  - "crates/xgauntlet-core/tests/gauntlet_execution_test.rs"
  - "crates/xgauntlet-core/tests/mermaid_auto_sync_test.rs"
  - "crates/xgauntlet-core/tests/mermaid_dx_and_feature_scope_test.rs"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
  - "crates/xgauntlet-core/tests/security_hardening_test.rs"
  - "crates/xgauntlet-core/tests/session_lineage_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/checkpoint_verify_pipeline_hygiene_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
---

# Task 123: Atomic Checkpoint Scope Check & Verify Pipeline Hygiene

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-12-22`

## 🎯 Formål
Eliminere observerede spild-loops i `xgauntlet checkpoint` og `xgauntlet verify` (fra audit af Kant-sessioner Tasks 209–214):
1. `checkpoint` snavser `.git/index` ved `ScopeViolation`, fordi `git add -A` køres før `validate_staged_files_scope`.
2. `verify` kører `sync_workspace_diagrams` efter `manifest_post`, hvilket gør sin egen evidens stale og tvinger `verify -> refactor -> verify`.
3. `verify` kører fuld 6-lags pipeline selv når tasken har uafkrydsede `- [ ]`-kriterier og spawner dobbelte `xgauntlet check-*`-kald via nested integrationstests.
4. `StructuralGodFileDetected`-overtrædelser opdages for sent i `verify` i stedet for i `checkpoint --phase green`.

## 📋 Acceptance Criteria
- [x] **AC1 (Atomisk Scope-check før staging):** `checkpoint/engine.rs` validerer working tree scope *før* `git add` (eller ruller `.git/index` rent tilbage ved `ScopeViolation`) så `.git/index` aldrig efterlades snavset.
- [x] **AC2 (Diagram-sync før `manifest_pre` i `verify`):** `gauntlet/pipeline.rs` synkroniserer `architecture.mermaid`/`architecture.md`/`docs/architecture/*.md` før `manifest_pre` (eller uden at mutere træet efter `manifest_post`), så `verify` aldrig gør sin egen evidens stale eller tvinger `verify -> refactor -> verify`.
- [x] **AC3 (Fail-fast på uafkrydsede `- [ ]` i `verify` + `XGAUNTLET_VERIFY_ACTIVE=1`):** `verify` fejler hurtigt (`[INCOMPLETE]`) uden at køre dyre build/test-lag når `unresolved_criteria` ikke er tom (med opt-in `--allow-incomplete` hvis man vil køre lagene alligevel), og eksponerer `XGAUNTLET_VERIFY_ACTIVE=1` til lag-kommandoer så nested integrationstests kan undgå dobbelt-spawning.
- [x] **AC4 (Shift-left `check-architecture` i `checkpoint --phase green`):** Kør hurtig arkitekturkontrol i `GREEN` preflight (eller overflade-advarsel) så `StructuralGodFileDetected` (`production_sloc > 400`, `fan-out > 10`) fanges før fuld `verify`.

## 🚫 Must NOT
- Må IKKE udføre `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).
- Må IKKE efterlade modificeret `.git/index` ved afvist checkpoint.
- Må IKKE svække Self-Mutation Invarianten i `verify`.
- Må IKKE overskride `max_file_lines = 800` eller `max_production_sloc = 400` (eller `max_test_file_lines = 1000`).

## 📝 Revisions
- 2026-12-22: Oprettet som `DRAFT`-opgavepakke på baggrund af telemetry- og loop-analyse af Kant-sessionerne (Tasks 209–214).
- 2026-12-22: Aktiveret som `ACTIVE` og udvidet `scope`/`test_refs` til at dække `gauntlet.toml`, eksisterende `GauntletOptions`-testkald og `crates/xgauntlet-cli/tests/cli_args_test.rs`.
- 2026-12-22: Implementeret AC1–AC4 (`SPEC` `4cffac1`, `RED` `3fb1fb7`, `GREEN` `13313c3`), opdateret `specs/checkpoint.md` og `specs/gauntlet.md`, og afkrydset alle 4 acceptkriterier før fuld `verify`.

## 🧪 Verifikation
- `cargo run -p xgauntlet-cli -- check-spec -t 123`
- `cargo test -p xgauntlet-core --test checkpoint_verify_pipeline_hygiene_test`
- `cargo run -p xgauntlet-cli -- verify --task 123`
