---
type: Task Package
title: "Task 105: Prepare Patch Release v0.16.3 (Ergonomic Read-Only Policy & CI Storage/Compute Optimization)"
description: "Klargør patch release v0.16.3 med Task 103 (CI artifact cleanup, release profile, rust-cache) og Task 104 (ergonomisk komponerbar read-only policy for subagenter og Task: NONE), synkroniserede manifester, CHANGELOG.md, arkivering af afsluttede tasks, WASM-policy, lokal tag v0.16.3 og lokal binær installation."
status: active
intent: enhancement
feature: release
spec_ref: "specs/release.md"
generated: { by: process:antigravity-task-init, at: "2026-11-21T18:22:00Z" }
tags: [release, v0.16.3, changelog, cargo, npm, wasm, hooks]
scope:
  - "tasks/105-prepare-v0-16-3-release.md"
  - "tasks/**"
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
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "crates/xgauntlet-core/tests/release_engine_test.rs"
---

# Task 105: Prepare Patch Release v0.16.3 (Ergonomic Read-Only Policy & CI Storage/Compute Optimization)

**Status**: `ACTIVE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-21`

## 🎯 Formål
Klargøre patch release **xGauntlet v0.16.3** efter Task 103 (GitHub Actions storage/compute-optimering) og Task 104 (ergonomisk, komponerbar read-only policy for subagenter og `Task: NONE` i Antigravity `PreToolUse`-hook), inkl. lokal annoteret tag `v0.16.3` og lokal aktivering af release-binæren i `~/.local/bin/xgauntlet` uden `git push` eller `npm publish`.

## 📋 Acceptance Criteria
- [ ] **AC1 — Manifest-paritetstest opdateret til `0.16.3` (`RED`)**: `test_workspace_manifests_synchronized_to_version_0_16_3` i `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` validerer `0.16.3` (bevist rød før version bump).
- [ ] **AC2 — Manifest-, WASM- & Changelog-synkronisering til `0.16.3`**: Alle manifests (`Cargo.toml`, `Cargo.lock`, `package.json`, `packages/cli/package.json`, `.agents/plugins/xgauntlet/plugin.json`, `.agents/plugins/xgauntlet/policy.json`), `gauntlet_policy.wasm` og `CHANGELOG.md` (`[0.16.3] - 2026-11-21` med Task 103 og Task 104) er synkroniserede, og afsluttede Tasks `101`–`104` er arkiveret i `tasks/archive/`.
- [ ] **AC3 — Release Gatekeeper & Gauntlet Grøn**: `cargo test --workspace`, `cargo run -p xgauntlet-cli -- check-release --strict` og `checkpoint --phase done` passerer uden fejl eller drift.
- [ ] **AC4 — Lokal Tag & Lokal Aktivering uden Remote Push**: Lokal annoteret tag `v0.16.3` oprettet på clean `main`, og release-binæren `xgauntlet 0.16.3` er installeret/linket lokalt i `~/.local/bin/xgauntlet` uden `git push` eller `npm publish`.

## 🚫 Must NOT
- Foretag IKKE `git push`, `npm publish` eller destruktive git resets (ADR 0003).

## 📝 Revisions
- 2026-11-21: Oprettet patch release-opgavepakke for `v0.16.3` efter Task 103 og Task 104.

## 🧪 Verifikation
- `cargo run -p xgauntlet-cli -- check-spec -t 105`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test`
- `cargo test -p xgauntlet-core --test release_engine_test`
- `cargo run -p xgauntlet-cli -- check-release --strict`
