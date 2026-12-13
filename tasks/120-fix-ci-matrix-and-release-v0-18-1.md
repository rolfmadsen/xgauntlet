---
type: Task Package
title: "Task 120: Fix GitHub Actions CI Matrix Expression & Prepare Patch Release v0.18.1"
description: "Ret ugyldig matrix-reference i job-niveau if: i .github/workflows/ci.yml via fromJSON() i strategy.matrix.os, tilføj regressionstest og klargør patch release v0.18.1 med synkroniserede manifester, CHANGELOG.md, WASM-policy, arkivering af Task 119 og forseglet evidens uden git push."
status: done
intent: bug
feature: release
spec_ref: "specs/release.md"
generated: { by: process:antigravity-task-init, at: "2026-12-13T16:05:00Z" }
tags: [bugfix, ci, github-actions, release, v0.18.1, changelog, cargo, npm, wasm, archive]
scope:
  - "tasks/120-fix-ci-matrix-and-release-v0-18-1.md"
  - "tasks/**"
  - ".github/workflows/ci.yml"
  - "packages/cli/test/workflow_billing.test.js"
  - "Cargo.toml"
  - "Cargo.lock"
  - "package.json"
  - "packages/**"
  - ".agents/plugins/xgauntlet/plugin.json"
  - ".agents/plugins/xgauntlet/policy.json"
  - "CHANGELOG.md"
  - "crates/xgauntlet-core/wasm/gauntlet_policy.wasm"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "specs/**"
  - "architecture.mermaid"
  - "architecture.md"
  - "docs/architecture/**"
  - "verification-report.json"
  - "evidence.md"
test_refs:
  - "packages/cli/test/workflow_billing.test.js"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "crates/xgauntlet-core/tests/release_engine_test.rs"
---

# Task 120: Fix GitHub Actions CI Matrix Expression & Prepare Patch Release v0.18.1

**Status**: `DONE`
**Intent**: `🐛 BUG FIX`
**Oprettet**: `2026-12-13`

---

## 🎯 Formål

Rette en ugyldig GitHub Actions-betingelse i `.github/workflows/ci.yml` (hvor job-niveau `jobs.test.if` refererede til `matrix.os`, hvilket gav `Invalid workflow file` / `Unrecognized named-value: 'matrix'` på både `CI` og `Release & Distribution Pipeline`), låse rettelsen med en regressionstest i `packages/cli/test/workflow_billing.test.js` og klargøre patch release **v0.18.1** med synkroniserede manifester, `CHANGELOG.md`, genopbygget `gauntlet_policy.wasm`, arkivering af `Task 119` og forseglet evidens.

---

## 📋 Acceptance Criteria

- [x] **AC1 — Regressionstest & manifest-paritetstest rød (`RED`)**: `packages/cli/test/workflow_billing.test.js` forbyder `matrix.` i job-niveau `if:` og kræver gyldig `fromJSON(...)`-ekspression i `strategy.matrix.os`; `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` validerer `0.18.1`. Begge fejler før rettelse.
- [x] **AC2 — Gyldig GitHub Actions CI-matrix (`GREEN`)**: `.github/workflows/ci.yml` fjerner ugyldig job-niveau `if:` og anvender `fromJSON(github.event_name == 'pull_request' && '["ubuntu-latest", "ubuntu-24.04-arm"]' || '["ubuntu-latest", "ubuntu-24.04-arm", "macos-latest", "windows-latest"]')` i `strategy.matrix.os`.
- [x] **AC3 — Patch Release `v0.18.1` synkronisering & strict gatekeeper**: `xgauntlet release bump patch` opdaterer alle manifester til `0.18.1`, roterer `CHANGELOG.md` (`[0.18.1] - 2026-12-13`), genopbygger `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` (`0.18.1`), arkiverer `tasks/119-prepare-v0-18-0-release.md`, og `xgauntlet check-release --strict`, `cargo test --workspace`, `npm test --workspaces` samt `checkpoint --phase done` passerer uden `git push`.

---

## 🚫 Must NOT

- Må **IKKE** foretage `git push`, `git tag`, `npm publish` eller destruktive git resets (`git reset --hard`, `git clean -f`) jf. ADR 0003.
- Må **IKKE** ændre `.xgauntlet/active_task` (human-only, ADR 0014) eller svække Sigstore OIDC-attestering / 5-platform release-targets i `.github/workflows/release.yml`.

---

## 📝 Revisions

- 2026-12-13: Oprettet bugfix- og release-opgavepakke for `.github/workflows/ci.yml` og patch release `v0.18.1`.
- 2026-12-13: Rettet `.github/workflows/ci.yml` (`fromJSON` i `strategy.matrix.os`), tilføjet regressionstest, kørt `release bump patch` (`v0.18.1`) og forseglet evidens.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 120`
- `npm test --workspaces`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test`
- `cargo test --workspace`
- `cargo run -p xgauntlet-cli -- check-release --strict`
