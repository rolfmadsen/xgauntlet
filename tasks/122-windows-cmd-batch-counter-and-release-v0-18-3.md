---
type: Task Package
title: "Task 122: Fix Windows cmd /C Quoted Redirection & Prepare Patch Release v0.18.3"
description: "Erstat embedded-quote cmd /C echo x>>\"...\" i Windows-tests med en sidecar bump.cmd-fil kaldt via ['cmd', '/C', 'call', '<script>'], tilføj lokal regressions-audit i cross_platform_ci_parity_test.rs og klargør patch release v0.18.3 uden git push."
status: done
intent: bug
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-12-13T16:46:00Z" }
tags: [bugfix, windows, ci, cmd, release, v0.18.3, changelog, wasm]
scope:
  - "tasks/122-windows-cmd-batch-counter-and-release-v0-18-3.md"
  - "tasks/**"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "Cargo.toml"
  - "Cargo.lock"
  - "package.json"
  - "packages/**"
  - ".agents/plugins/xgauntlet/plugin.json"
  - ".agents/plugins/xgauntlet/policy.json"
  - "CHANGELOG.md"
  - "crates/xgauntlet-core/wasm/gauntlet_policy.wasm"
  - "specs/**"
  - "architecture.mermaid"
  - "architecture.md"
  - "docs/architecture/**"
  - "verification-report.json"
  - "evidence.md"
test_refs:
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
---

# Task 122: Fix Windows cmd /C Quoted Redirection & Prepare Patch Release v0.18.3

**Status**: `DONE`
**Intent**: `🐛 BUG FIX`
**Oprettet**: `2026-12-13`

---

## 🎯 Formål

Erstatte embedded-quote `cmd /C echo x>>"..."` Windows-testkommandoer i `cli_args_test.rs` og `rust_build_and_verification_dx_test.rs` (hvor Rusts Windows `Command::args` escaper indlejrede `"` med `\"`, hvilket får `cmd.exe` til at afvise omdirigeringen) med en sidecar `bump.cmd`-fil (`@echo x>>"%~dp0runs.txt"`) kaldt via `["cmd", "/C", "call", "<script>"]`, låse fejlen med en lokal regressions-audit i `cross_platform_ci_parity_test.rs` og klargøre patch release **v0.18.3**.

---

## 📋 Acceptance Criteria

- [x] **AC1 — RED regressions-audit & manifest-paritetstest (`RED`)**: `crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs` afviser embedded-quote `echo x>>"` i testfiler; `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` validerer `0.18.3`. Begge fejler før rettelse.
- [x] **AC2 — Sidecar `bump.cmd` & fuld stdout-diagnostik (`GREEN`)**: Alle 3 Windows counter-kald i `cli_args_test.rs` og `rust_build_and_verification_dx_test.rs` benytter en sidecar `bump.cmd`-fil kaldt via `["cmd", "/C", "call", "<script>"]`, og `test_checkpoint_done_force_verify_flag_forces_rerun` inkluderer `stdout` ved fejl.
- [x] **AC3 — Patch Release `v0.18.3` synkronisering & strict gatekeeper**: `xgauntlet release bump patch` opdaterer alle manifester til `0.18.3`, roterer `CHANGELOG.md` (`[0.18.3] - 2026-12-13`), genopbygger `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` (`0.18.3`), arkiverer `tasks/121-cross-platform-ci-parity-and-release-v0-18-2.md`, og `xgauntlet check-release --strict`, `cargo test --workspace` samt `checkpoint --phase done` passerer uden `git push`.

---

## 🚫 Must NOT

- Må **IKKE** foretage `git push`, `git tag`, `npm publish` eller destruktive git resets (`git reset --hard`, `git clean -f`) jf. ADR 0003.
- Må **IKKE** ændre `.xgauntlet/active_task` (human-only, ADR 0014).

---

## 📝 Revisions

- 2026-12-13: Oprettet bugfix- og release-opgavepakke for Windows `cmd /C` quoted redirection og patch release `v0.18.3`.
- 2026-12-13: Skiftet Windows counter-kald til sidecar `bump.cmd`, tilføjet mekanisk audit-test i `cross_platform_ci_parity_test.rs`, kørt `release bump patch` (`v0.18.3`) og forseglet evidens.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 122`
- `cargo test -p xgauntlet-core --test cross_platform_ci_parity_test`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test`
- `cargo test -p xgauntlet-cli --test cli_args_test`
- `cargo test --workspace`
- `cargo run -p xgauntlet-cli -- check-release --strict`
