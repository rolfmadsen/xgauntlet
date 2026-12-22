---
type: Task Package
title: "Task 124: Bounded Evidence Reports & PreToolUse Matcher Hygiene"
description: "Afgræns test_provenance i verification-report.json og evidence.md til aktuel task uden rå compiler-logs, begræns lineage-visning i evidence.md, og optimér PreToolUse hook-matcher for read-only/UI-tools."
status: done
intent: enhancement
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T09:40:00Z" }
tags: [evidence, report, provenance, lineage, hooks, performance, hygiene]
scope:
  - "tasks/124-bounded-evidence-reports-and-pretooluse-matcher-hygiene.md"
  - "crates/xgauntlet-core/src/features/evidence/**"
  - "crates/xgauntlet-core/src/features/checkpoint/**"
  - "crates/xgauntlet-core/src/features/gauntlet/pipeline.rs"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/mod.rs"
  - ".agents/plugins/xgauntlet/hooks.json"
  - ".agents/hooks.json"
  - "specs/gauntlet.md"
  - "specs/adapters.md"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
---

# Task 124: Bounded Evidence Reports & PreToolUse Matcher Hygiene

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-12-22`

## 🎯 Formål
Forhindre ubegrænset vækst i `verification-report.json` og `evidence.md` (observeret i Kant: 5.709 linjer / 333 KB JSON + 797 linjer / 96 KB Markdown inkl. rå 400-linjers `cargo`-logs) samt reducere unødvendige `PreToolUse` process-spawns på rene read-only/UI-tools.

## 📋 Acceptance Criteria
- [x] **AC1 (Afgrænset `test_provenance` uden rå compiler-logs):** `verification-report.json` og `evidence.md` viser kun `test_provenance` for den aktuelle task (eller seneste N) og erstatter store rå `cargo`-logs i `failure_output` med kort 1-linjes summary + `failure_digest`.
- [x] **AC2 (Kompakt `evidence.md` & begrænset lineage-visning):** `evidence.md` renderer kun de seneste N lineage-entries (mens kryptografisk kædeintegritet bevares i JSON eller via anchor), så `evidence.md` forbliver kompakt (<150 linjer) i langlivede repos.
- [x] **AC3 (PreToolUse hook-effektivitet & workspace-hygiejne):** Indsnævr `PreToolUse`-matcher i `.agents/plugins/xgauntlet/hooks.json` (hvis harness understøtter det) eller indfør dokumenteret fast-path for read-only/UI-tools.

## 🚫 Must NOT
- Må IKKE bryde kryptografisk hash-kædeintegritet for `SessionLineageTrail`.
- Må IKKE tillade muterende tools at omgå `PreToolUse` WASM policy-kontrollen (fail-closed).
- Må IKKE udføre `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).
- Må IKKE overskride `max_file_lines = 800` eller `max_production_sloc = 400` (eller `max_test_file_lines = 1000`).

## 📝 Revisions
- 2026-12-22: Oprettet som `DRAFT`-opgavepakke på baggrund af audit af Kant-repoets `verification-report.json` (333 KB) / `evidence.md` (96 KB) og `hooks.json`.
- 2026-12-22: Aktiveret som `ACTIVE` og udvidet `scope` til at dække `gauntlet/pipeline.rs`, `adapters/antigravity/mod.rs`, `.agents/hooks.json`, `specs/gauntlet.md` og `specs/adapters.md`.
- 2026-12-22: Implementeret AC1–AC3 (`SPEC` `76a8899`, `RED` `1d54a69`, `GREEN` `b05b8a2`), opdateret `specs/gauntlet.md` og `specs/adapters.md`, og afkrydset alle 3 acceptkriterier før fuld `verify`.

## 🧪 Verifikation
- `cargo run -p xgauntlet-cli -- check-spec -t 124`
- `cargo test -p xgauntlet-core --test bounded_evidence_report_test`
- `cargo run -p xgauntlet-cli -- verify --task 124`
