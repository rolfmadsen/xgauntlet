---
type: Task Package
title: "Task 128: Sync Public README, NPM CLI README, TDD Skill & CHANGELOG"
description: "Opdater README.md, packages/cli/README.md (byte-paritet), CHANGELOG.md [Unreleased], tdd/SKILL.md og spec.md for ændringerne i Tasks 116 og 123–127 samt ADR 0015."
status: done
intent: enhancement
feature: release
spec_ref: "specs/release.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T12:35:00Z" }
tags: [docs, readme, changelog, npm, skill, parity]
scope:
  - "tasks/128-sync-public-docs-and-changelog.md"
  - "README.md"
  - "packages/cli/README.md"
  - "CHANGELOG.md"
  - ".agents/plugins/xgauntlet/skills/tdd/SKILL.md"
  - "spec.md"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "crates/xgauntlet-core/tests/architecture_scaffold_template_test.rs"
  - "crates/xgauntlet-core/tests/single_agent_governance_test.rs"
---

# Task 128: Sync Public README, NPM CLI README, TDD Skill & CHANGELOG

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-12-22`

---

## 🎯 Formål

Opdatere de brugervendte og procesorienterede dokumenter (`README.md`, `packages/cli/README.md`, `CHANGELOG.md`, `.agents/plugins/xgauntlet/skills/tdd/SKILL.md` og `spec.md`), så de afspejler ændringerne fra Tasks 116 og 123–127 samt `ADR 0015`, samtidig med at byte-for-byte paritet mellem `README.md` og `packages/cli/README.md` bevares og forankres i en regressions-test.

---

## 📋 Acceptance Criteria

- [x] **AC1 (RED regressions-test):** `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` afviser forældet `--diagnostics-json` i `README.md`/`packages/cli/README.md` og kræver dokumentation for `--allow-incomplete`, `XGAUNTLET_VERIFY_ACTIVE=1`, `ADR 0015` samt `CHANGELOG.md`-dækning af Tasks 116, 123, 124, 126 og 127.
- [x] **AC2 (`README.md` & `packages/cli/README.md` byte-paritet):** `README.md` opdateres for Tasks 123–124 (CLI-flag, fail-fast `[INCOMPLETE]`, `XGAUNTLET_VERIFY_ACTIVE=1`, atomisk pre-stage scope-tjek, shift-left `check-architecture`, afgrænset evidens og Antigravity fast-path) samt `ADR 0015`, og `packages/cli/README.md` synkroniseres byte-for-byte.
- [x] **AC3 (`CHANGELOG.md` `[Unreleased]`, `tdd/SKILL.md` & `spec.md`):** `CHANGELOG.md` dokumenterer Tasks 116 og 123–127 under `## [Unreleased]` uden versionsbump eller ændring i frigivne sektioner; `.agents/plugins/xgauntlet/skills/tdd/SKILL.md` og `spec.md` opdateres konsistent.

---

## 🚫 Must NOT

- Må IKKE bryde byte-for-byte paritet mellem `README.md` og `packages/cli/README.md`.
- Må IKKE bumpe versionsnumre eller ændre frigivne sektioner (`[0.18.3]` og ældre) i `CHANGELOG.md`.
- Må IKKE ændre produktionskode under `crates/**/src/`.
- Må IKKE udføre `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).

---

## 📝 Revisions

- 2026-12-22: Oprettet opgavepakke for dokumentations- og changelog-synkronisering (Tasks 116, 123–127 og ADR 0015).
- 2026-12-22: Tilføjet regressions-test (`RED` `169750f`), opdateret `README.md`, `packages/cli/README.md`, `CHANGELOG.md`, `tdd/SKILL.md` og `spec.md` (`GREEN` `3c35102`), og afkrydset AC1–AC3 før fuld `verify`.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 128`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test --test architecture_scaffold_template_test --test single_agent_governance_test`
- `diff -q README.md packages/cli/README.md`
- `cargo run -p xgauntlet-cli -- verify --task 128`
