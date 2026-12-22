---
type: Task Package
title: "Task 127: Upgrade GitHub Actions to Node 24 Runtime"
description: "Opgradér actions/checkout@v4 -> v6, actions/setup-node@v4 -> v6 (node-version: 22) og SHA-pinned Swatinem/rust-cache v2.8.0 -> v2.9.3 i ci.yml og release.yml for at fjerne GitHub Actions Node.js 20 deprecation warnings, låst med regressionstests."
status: done
intent: enhancement
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T11:22:00Z" }
tags: [ci, github-actions, node24, maintenance]
scope:
  - "tasks/127-upgrade-github-actions-to-node24-runtime.md"
  - ".github/workflows/ci.yml"
  - ".github/workflows/release.yml"
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "packages/cli/test/workflow_billing.test.js"
test_refs:
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "packages/cli/test/workflow_billing.test.js"
---

# Task 127: Upgrade GitHub Actions to Node 24 Runtime

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-12-22`

## 🎯 Formål
Fjerne GitHub Actions `Node.js 20 is deprecated`-advarsler i `.github/workflows/ci.yml` og `.github/workflows/release.yml` ved at opgradere `actions/checkout`, `actions/setup-node` og SHA-pinned `Swatinem/rust-cache` til Node 24-native versioner uden at røre `upload-artifact`, `download-artifact` eller `attest`.

## 📋 Acceptance Criteria
- [x] **AC1 — RED regressions-tjek:** `cross_platform_ci_parity_test.rs` (`test_github_workflows_avoid_deprecated_node20_actions`) og `packages/cli/test/workflow_billing.test.js` (`AC5`) afviser `actions/checkout@v4`, `actions/setup-node@v4` og `Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0`.
- [x] **AC2 — Node 24-native workflow-opgradering:** `ci.yml` og `release.yml` opgraderes til `actions/checkout@v6`, `actions/setup-node@v6` (`node-version: 22`) og SHA-pinned `Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3`, mens `upload-artifact`, `download-artifact`, `attest` og `softprops/action-gh-release` forbliver urørte.
- [x] **AC3 — Fuld verifikation:** `cargo test -p xgauntlet-core --test cross_platform_ci_parity_test`, `npm test --workspaces` og `xgauntlet verify --task 127` består alle obligatoriske lag.

## 🚫 Must NOT
- Må **IKKE** foretage `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).
- Må **IKKE** fjerne 40-tegns SHA-pinning på `Swatinem/rust-cache`.
- Må **IKKE** ændre `actions/upload-artifact`, `actions/download-artifact` eller `actions/attest` i `release.yml`.

## 📝 Revisions
- 2026-12-22: Oprettet opgavepakke for Task 127 (Upgrade GitHub Actions to Node 24 Runtime).
- 2026-12-22: Tilføjet regressionstests i `cross_platform_ci_parity_test.rs` og `workflow_billing.test.js` (`RED` `ab1ea9a`), opgraderet `ci.yml` og `release.yml` til Node 24-native actions (`GREEN` `a0e5ac4`), og afkrydset AC1–AC3 før fuld `verify`.

## 🧪 Verifikation
- `cargo test -p xgauntlet-core --test cross_platform_ci_parity_test`
- `npm test --workspaces`
- `cargo run -p xgauntlet-cli -- verify --task 127`
