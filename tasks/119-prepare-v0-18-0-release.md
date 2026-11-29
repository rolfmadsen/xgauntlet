---
type: Task Package
title: "Task 119: Prepare Minor Release v0.18.0 (Rust Build & Verification DX)"
description: "Klargør minor release v0.18.0 med Task 118, synkroniserede manifester, CHANGELOG.md, arkivering af afsluttede tasks (115, 118), genopbygget WASM-policy (0.18.0), lokal xgauntlet-installation og strict release-verifikation uden git push."
status: active
intent: enhancement
feature: release
spec_ref: "specs/release.md"
generated: { by: process:antigravity-task-init, at: "2026-11-29T17:29:00Z" }
tags: [release, v0.18.0, changelog, cargo, npm, wasm, archive]
scope:
  - "tasks/119-prepare-v0-18-0-release.md"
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

# Task 119: Prepare Minor Release v0.18.0 (Rust Build & Verification DX)

**Status**: `ACTIVE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-29`

---

## 🎯 Formål

Klargøre minor release **xGauntlet v0.18.0** efter Task 118 (Rust Build- og Verifikations-DX: digest-reuse ved `DONE`, default `save_evidence` + `--no-save` / `--force-verify`, single-binary scoped test discovery, proaktiv `build.rs`-guard og compile-timeout vs. test-timeout diagnose), inklusiv arkivering af afsluttede Tasks `115` og `118`, synkroniserede manifester, genopbygget `gauntlet_policy.wasm` (`0.18.0`), opdateret `CHANGELOG.md`, lokal installation af `xgauntlet` `0.18.0` + global plugin-synkronisering, og frisk forseglet evidens klar til lokal tagging (`v0.18.0`).

---

## 📋 Acceptance Criteria

- [x] **AC1 — Manifest-paritetstest opdateret til `0.18.0` (`RED`)**: `test_workspace_manifests_synchronized_to_version_0_18_0` i `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` validerer `0.18.0` (bevist rød før version bump).
- [x] **AC2 — Manifest-, WASM-, Archive- & Changelog-synkronisering til `0.18.0`**: `xgauntlet release bump minor` synkroniserer alle manifests (`Cargo.toml`, `Cargo.lock`, `package.json`, `packages/cli/package.json`, `.agents/plugins/xgauntlet/plugin.json`, `.agents/plugins/xgauntlet/policy.json`) til `0.18.0`, genopbygger `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` (`0.18.0`), roterer `CHANGELOG.md` (`[0.18.0] - 2026-11-29`) med Task 118 noter, og arkiverer afsluttede Tasks `115` og `118` til `tasks/archive/` med opdaterede `specs/*.md`-links.
- [x] **AC3 — Release Gatekeeper, Lokal Installation & Gauntlet Grøn uden `git push`**: `xgauntlet check-release --strict`, `cargo test --workspace` og `checkpoint --phase done` passerer uden fejl eller drift, og lokal `xgauntlet`-binær + global Antigravity-plugin er opdateret til `0.18.0`.

---

## 🚫 Must NOT

- Må **IKKE** foretage `git push`, `npm publish` eller destruktive git resets (ADR 0003).
- Må **IKKE** efterlade usynkroniserede versioner eller uforseglet evidens.

---

## 📝 Revisions

- 2026-11-29: Oprettet minor release-opgavepakke for `v0.18.0` efter Task 118.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 119`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test`
- `cargo test -p xgauntlet-core --test release_engine_test`
- `cargo run -p xgauntlet-cli -- check-release --strict`
