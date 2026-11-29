---
type: Task Package
title: "Task 115: Prepare Minor Release v0.17.0 (Structural God-File Gate, Verify Tail-Logs & Plugin/Worktree Hardening)"
description: "Klargør minor release v0.17.0 med Tasks 106–114, synkroniserede manifester, CHANGELOG.md, arkivering af afsluttede tasks (105–114), genopbygget WASM-policy (0.17.0) og strict release-verifikation uden git push."
status: done
intent: enhancement
feature: release
spec_ref: "specs/release.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T21:55:00Z" }
tags: [release, v0.17.0, changelog, cargo, npm, wasm, archive]
scope:
  - "tasks/115-prepare-v0-17-0-release.md"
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

# Task 115: Prepare Minor Release v0.17.0 (Structural God-File Gate, Verify Tail-Logs & Plugin/Worktree Hardening)

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-28`

---

## 🎯 Formål

Klargøre minor release **xGauntlet v0.17.0** efter Tasks 106–114 (herunder ADR 0015 polyglot Strukturel God-File Detektion, verify tail-logs/margin-advarsel, bundled global plugin `rules/AGENTS.md`, multi-root workspace-opløsning og human-only `task bind`/`unbind`), inklusiv arkivering af afsluttede Tasks `105`–`114`, synkroniserede manifester, genopbygget `gauntlet_policy.wasm` (`0.17.0`), opdateret `CHANGELOG.md` og frisk forseglet evidens klar til lokal tagging og push af `v0.17.0`.

---

## 📋 Acceptance Criteria

- [x] **AC1 — Manifest-paritetstest opdateret til `0.17.0` (`RED`)**: `test_workspace_manifests_synchronized_to_version_0_17_0` i `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` validerer `0.17.0` (bevist rød før version bump).
- [x] **AC2 — Manifest-, WASM-, Archive- & Changelog-synkronisering til `0.17.0`**: `xgauntlet release bump minor` synkroniserer alle manifests (`Cargo.toml`, `Cargo.lock`, `package.json`, `packages/cli/package.json`, `.agents/plugins/xgauntlet/plugin.json`, `.agents/plugins/xgauntlet/policy.json`), genopbygger `gauntlet_policy.wasm` (`0.17.0`), roterer `CHANGELOG.md` (`[0.17.0] - 2026-11-28`), og arkiverer afsluttede Tasks `105`–`114` til `tasks/archive/`.
- [x] **AC3 — Release Gatekeeper & Gauntlet Grøn uden `git push`**: `cargo run -p xgauntlet-cli -- check-release --strict`, `cargo test --workspace` og `checkpoint --phase done` passerer uden fejl eller drift.

---

## 🚫 Must NOT

- Må **IKKE** foretage `git push`, `npm publish` eller destruktive git resets (ADR 0003).
- Må **IKKE** efterlade usynkroniserede versioner eller uforseglet evidens.

---

## 📝 Revisions

- 2026-11-28: Oprettet minor release-opgavepakke for `v0.17.0` efter Tasks 106–114.
- 2026-11-28: `release prepare 0.17.0` udført, Tasks 105–114 arkiveret, og evidens forseglet som `DONE`.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 115`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test`
- `cargo test -p xgauntlet-core --test release_engine_test`
- `cargo run -p xgauntlet-cli -- check-release --strict`
