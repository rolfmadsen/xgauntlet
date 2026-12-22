---
type: Task Package
title: "Task 132: Read-Only Topology Policy, Provenance Order & Verify --layer Fix"
description: "Åbn read-only xgauntlet topology-kommandoer i WASM policy-motoren, ret kronologisk rækkefølge i merge_task_test_provenance/evidence.md, og lad xgauntlet verify --layer <navn> køre trods uafkrydsede - [ ]-kriterier."
status: active
intent: bug
feature: checkpoint
spec_ref: "specs/checkpoint.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T15:57:00Z" }
tags: [policy, wasm, topology, checkpoint, provenance, verify, bugfix, review]
scope:
  - "tasks/132-readonly-topology-provenance-order-and-verify-layer.md"
  - "crates/gauntlet-policy-engine/src/command_read_only.rs"
  - "crates/gauntlet-policy-engine/src/lib.rs"
  - "crates/xgauntlet-core/wasm/gauntlet_policy.wasm"
  - "crates/xgauntlet-core/src/features/checkpoint/provenance_summary.rs"
  - "crates/xgauntlet-core/src/features/adapters/mod.rs"
  - "crates/xgauntlet-core/src/features/gauntlet/pipeline.rs"
  - "crates/xgauntlet-cli/src/handlers.rs"
  - "specs/checkpoint.md"
  - "specs/gauntlet.md"
  - "specs/topology.md"
  - "crates/xgauntlet-core/tests/post_v0_19_review_fixes_test.rs"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
  - "crates/xgauntlet-core/tests/checkpoint_verify_pipeline_hygiene_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/post_v0_19_review_fixes_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
---

# Task 132: Read-Only Topology Policy, Provenance Order & Verify --layer Fix

**Status**: `ACTIVE`
**Intent**: `🐛 BUG FIX`
**Oprettet**: `2026-12-22`

## 🎯 Formål
Ret de tre konkrete fund fra v0.19.0 post-release review:
1. **Task 131 kontraktbrud:** `xgauntlet topology` blokeres fail-closed (`4033`) i `Task: NONE` (Read-Only), selvom `AGENTS.md`, `spec/SKILL.md` og `diagnose/SKILL.md` instruerer agenter i at bruge `outline`, `find` og `blast-radius` til scope-afdækning og navigation.
2. **Task 124 logikfejl/datatab:** `merge_task_test_provenance` indsætter nye `collected`-poster før gamle `existing`-poster, men `drain(0..drop_count)` fjerner fra starten (de *nyeste*) ved loftet på 50 poster, og `evidence.md` viser `&provenance[omitted..]` som "latest 25" (i praksis de *ældste*).
3. **Task 123 regression:** `xgauntlet verify --layer <navn>` afbrydes hurtigt som `[INCOMPLETE]` uden at køre laget, når opgaven stadig har uafkrydsede `- [ ]`-kriterier, selvom `--layer` allerede slår `save_evidence` fra for målrettet midtvejs-diagnostik.

*Eksplicit uden for scope i denne opgave:* Mindre oprydningspunkter fra reviewet (forældet `Worktree Inverse Proof`-tekst i `README.md`/`packages/cli/README.md`, `doctor`/`migrate`-tjek for `"timeout": 5000` og `#[allow(clippy::too_many_arguments)]` i `rust_parser.rs`).

## 📋 Acceptance Criteria
- [ ] **AC1 (Read-Only `xgauntlet topology` i WASM policy-motoren)**: `is_safe_xgauntlet_invocation` i `crates/gauntlet-policy-engine/src/command_read_only.rs` tillader read-only `topology`-underkommandoer (`outline`, `find`, `blast-radius`, `path`, `ascii`, `neighbors`) for `xgauntlet`, `npx xgauntlet` og `cargo run -p xgauntlet-cli --` i `Task: NONE` (Read-Only), mens skrivende underkommandoer og flag (`export`, `open`, `scan`, `--out`, `-o`, `--save`, `--write`) fortsat afvises fail-closed (`4033`). `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` genkompileres med `wasm32-unknown-unknown`, og denial/recovery-teksten opdateres med read-only `topology`.
- [ ] **AC2 (Kronologisk rækkefølge i `merge_task_test_provenance` & `evidence.md`)**: `merge_task_test_provenance` i `crates/xgauntlet-core/src/features/checkpoint/provenance_summary.rs` placerer eksisterende task-poster før nye `collected`-poster (og ved duplikeret `test_identifier` erstatter/flytter den opdaterede post til nyeste position), så loftet `MAX_REPORT_PROVENANCE_ENTRIES` (`50`) via `drain(0..drop_count)` altid dropper de *ældste* poster og bevarer de *nyeste*, og `evidence.md` (`&provenance[omitted..]`) altid viser de nyeste 25 poster.
- [ ] **AC3 (`xgauntlet verify --layer <navn>` kører laget trods uafkrydsede `- [ ]`):** Når `--layer <navn>` er angivet i `crates/xgauntlet-cli/src/handlers.rs` (hvor `save_evidence` allerede er `false`), kører det valgte lag også når den aktive opgave stadig har uafkrydsede `- [ ]`-kriterier, mens fuld `xgauntlet verify` (uden `--layer` og uden `--allow-incomplete`) fortsat fejler hurtigt som `[INCOMPLETE]` uden at køre lagene.

## 🚫 Must NOT
- Må IKKE tillade skrivende `xgauntlet topology`-kommandoer (`export`, `open`, `scan`, `--out`, `-o`, `--save`, `--write`) eller usikre shell-metategn (`>`, `<`, `$(...)`, wrappers) i `Task: NONE` (Read-Only).
- Må IKKE svække fail-fast `[INCOMPLETE]` for fuld `xgauntlet verify` uden `--layer` og uden `--allow-incomplete`.
- Må IKKE efterlade `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` ude af synk med `crates/gauntlet-policy-engine`.
- Må IKKE overskride `max_file_lines = 800`, `max_production_sloc = 400` eller `max_test_file_lines = 1000`.
- Må IKKE udføre `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).

## 📝 Revisions
- 2026-12-22: Oprettet som DRAFT-opgavepakke på baggrund af v0.19.0 post-release review.
- 2026-12-22: Aktiveret opgavepakke og tilføjet crates/xgauntlet-core/src/features/adapters/mod.rs til scope for 4033 recovery-tekst.

## 🧪 Verifikation
- `cargo run -p xgauntlet-cli -- check-spec -t 132`
- `cargo build -p gauntlet-policy-engine --target wasm32-unknown-unknown --release && cp target/wasm32-unknown-unknown/release/gauntlet_policy_engine.wasm crates/xgauntlet-core/wasm/gauntlet_policy.wasm`
- `cargo test -p gauntlet-policy-engine`
- `cargo test -p xgauntlet-core --test post_v0_19_review_fixes_test --test bounded_evidence_report_test --test checkpoint_verify_pipeline_hygiene_test`
- `cargo test -p xgauntlet-cli --test cli_args_test`
- `cargo run -p xgauntlet-cli -- verify --task 132`
