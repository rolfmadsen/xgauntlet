---
type: Task Package
title: "Task 121: Cross-Platform CI Parity (TOML Escapes, Windows Cmd/Worktree, Timing Margin) & Patch Release v0.18.2"
description: "Ret TOML escape-parsing i parse_str_list, Windows cmd.exe/worktree-fejl og timing-skrøbelig 85 %-timeout-test på macOS/Windows samt klargør patch release v0.18.2 med forseglet evidens uden git push."
status: done
intent: bug
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-12-13T16:28:00Z" }
tags: [bugfix, windows, macos, ci, toml, config, release, v0.18.2, changelog, wasm]
scope:
  - "tasks/121-cross-platform-ci-parity-and-release-v0-18-2.md"
  - "tasks/**"
  - "crates/xgauntlet-core/src/features/config/loader.rs"
  - "crates/xgauntlet-core/tests/config_engine_test.rs"
  - "crates/xgauntlet-core/tests/gauntlet_runner_test.rs"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
  - "crates/xgauntlet-core/tests/task_108_human_only_bind_and_fallback_test.rs"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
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
  - "crates/xgauntlet-core/tests/config_engine_test.rs"
  - "crates/xgauntlet-core/tests/release_manifest_parity_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
  - "crates/xgauntlet-core/tests/gauntlet_runner_test.rs"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
  - "crates/xgauntlet-core/tests/task_108_human_only_bind_and_fallback_test.rs"
---

# Task 121: Cross-Platform CI Parity (TOML Escapes, Windows Cmd/Worktree, Timing Margin) & Patch Release v0.18.2

**Status**: `DONE`
**Intent**: `🐛 BUG FIX`
**Oprettet**: `2026-12-13`

---

## 🎯 Formål

Rette alle 5 krydsplatform-CI-fejl afdækket på `v0.18.1` (både observerede fejl på macOS/Windows og latente Windows-fejl i `xgauntlet-core`): manglende TOML escape-håndtering i `parse_str_list`/`serialize_config_toml`, Windows `cmd.exe` `for /L`-præcedens og forward-slash-omdirigering, timing-skrøbelig 85 %-timeout-test på macOS/Windows samt `\\?\`-verbatim-sti i `task_108_human_only_bind_and_fallback_test.rs`, og derefter klargøre patch release **v0.18.2** med forseglet evidens.

---

## 📋 Acceptance Criteria

- [x] **AC1 — RED tests for TOML escapes & manifest-paritet (`RED`)**: `crates/xgauntlet-core/tests/config_engine_test.rs` verificerer `parse_str_list` og `to_toml()` roundtrip for `\"` og `\\` samt verbatim `'...'`-strenge; `crates/xgauntlet-core/tests/release_manifest_parity_test.rs` validerer `0.18.2`. Begge fejler før rettelse.
- [x] **AC2 — Krydsplatform rettelser på tværs af loader og tests (`GREEN`)**: `crates/xgauntlet-core/src/features/config/loader.rs` håndterer `\"` og `\\` korrekt; `cli_args_test.rs`, `rust_build_and_verification_dx_test.rs`, `gauntlet_runner_test.rs` og `task_108_human_only_bind_and_fallback_test.rs` retter `cmd.exe` `for /L`-præcedens, Windows-omdirigeringsstier, 85 %-timeout-margin og `\\?\`-normalisering før `git worktree add`.
- [x] **AC3 — Patch Release `v0.18.2` synkronisering & strict gatekeeper**: `xgauntlet release bump patch` opdaterer alle manifester til `0.18.2`, roterer `CHANGELOG.md` (`[0.18.2] - 2026-12-13`), genopbygger `crates/xgauntlet-core/wasm/gauntlet_policy.wasm` (`0.18.2`), arkiverer `tasks/120-fix-ci-matrix-and-release-v0-18-1.md`, og `xgauntlet check-release --strict`, `cargo test --workspace` samt `checkpoint --phase done` passerer uden `git push`.

---

## 🚫 Must NOT

- Må **IKKE** foretage `git push`, `git tag`, `npm publish` eller destruktive git resets (`git reset --hard`, `git clean -f`) jf. ADR 0003.
- Må **IKKE** ændre `.xgauntlet/active_task` (human-only, ADR 0014) eller svække Sigstore OIDC-attestering / CI-matrix-dækning.

---

## 📝 Revisions

- 2026-12-13: Oprettet bugfix- og release-opgavepakke for krydsplatform CI-paritet og patch release `v0.18.2`.
- 2026-12-13: Rettet `parse_str_list`/`serialize_config_toml` escapes, Windows `cmd.exe`/`\\?\` test-bugs og 85 %-timeout-margin, kørt `release bump patch` (`v0.18.2`) og forseglet evidens.

---

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 121`
- `cargo test -p xgauntlet-core --test config_engine_test`
- `cargo test -p xgauntlet-core --test release_manifest_parity_test`
- `cargo test -p xgauntlet-cli --test cli_args_test`
- `cargo test --workspace`
- `cargo run -p xgauntlet-cli -- check-release --strict`
