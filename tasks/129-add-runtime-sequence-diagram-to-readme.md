---
type: Task Package
title: "Task 129: Add End-to-End Mermaid Sequence Diagram to README & NPM CLI README"
description: "Tilføj et detaljeret 7-faset Mermaid sequenceDiagram (med ensartet FASE 1–7 visning) i README.md og synkronisér byte-for-byte med packages/cli/README.md."
status: done
intent: enhancement
feature: release
spec_ref: "specs/release.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T12:42:00Z" }
tags: [docs, readme, mermaid, sequence-diagram, npm, parity]
scope:
  - "tasks/129-add-runtime-sequence-diagram-to-readme.md"
  - "README.md"
  - "packages/cli/README.md"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "crates/xgauntlet-core/tests/architecture_scaffold_template_test.rs"
  - "crates/xgauntlet-core/tests/single_agent_governance_test.rs"
---

# Task 129: Add End-to-End Mermaid Sequence Diagram to README & NPM CLI README

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-12-22`

---

## 🎯 Formål

Indsætte det detaljerede 7-fasede Mermaid `sequenceDiagram` over xGauntlets fulde livscyklus (med ensartet full-width `Note over User,CI: FASE N — ...` placering over hver `rect`-blok, så `FASE 1` renderer identisk med `FASE 2`–`FASE 7`) i `README.md` og synkronisere `packages/cli/README.md` byte-for-byte.

---

## 📋 Acceptance Criteria

- [x] **AC1 (RED paritetstest):** `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` kræver, at både `README.md` og `packages/cli/README.md` indeholder et `sequenceDiagram` med eksplicitte fase-overskrifter `FASE 1` til `FASE 7` (`Note over User,CI:`).
- [x] **AC2 (Sekvensdiagram i `README.md` & byte-paritet i `packages/cli/README.md`):** Det fulde 7-fasede Mermaid-sekvensdiagram indsættes i `README.md` under `### 4. Dybdegående Kodediagnostik & Runtime Udfaldsrum` med `Note over User,CI: FASE N — ...` placeret over hver `rect`-blok (så `FASE 1` renderer identisk med `FASE 2`–`FASE 7`), og `packages/cli/README.md` synkroniseres byte-for-byte.

---

## 🚫 Must NOT

- Må IKKE bryde byte-for-byte paritet mellem `README.md` og `packages/cli/README.md`.
- Må IKKE ændre produktionskode under `crates/**/src/`.
- Må IKKE udføre `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).

---

## 📝 Revisions

- 2026-12-22: Oprettet opgavepakke for indsættelse af 7-faset Mermaid-sekvensdiagram i `README.md` og `packages/cli/README.md`.
- 2026-12-22: Tilføjet paritetstest (`RED` `44896c1`), indsat 7-faset `sequenceDiagram` i `README.md` og synkroniseret `packages/cli/README.md` byte-for-byte (`GREEN` `4e9a853`), og afkrydset AC1–AC2 før fuld `verify`.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 129`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test --test architecture_scaffold_template_test --test single_agent_governance_test`
- `diff -q README.md packages/cli/README.md`
- `cargo run -p xgauntlet-cli -- verify --task 129`
