---
type: Task Package
title: "Task 126: Cross-Platform Test Probe & CRLF Parity"
description: "Indfør fælles cross-platform Node test-probe (test_probe.mjs) og delt git-init helper (common/mod.rs med core.autocrlf=false), migrér alle 18 cmd /C-testkommandoer på tværs af 6 testfiler, forbyd cmd /C mekanisk i cross_platform_ci_parity_test.rs og dokumentér invarianten i CODING_STANDARDS.md."
status: done
intent: refactor
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T10:55:00Z" }
tags: [windows, ci, parity, tests, refactor, crlf]
scope:
  - "tasks/126-cross-platform-test-probe-and-crlf-parity.md"
  - "CODING_STANDARDS.md"
  - "crates/xgauntlet-core/tests/fixtures/test_probe.mjs"
  - "crates/xgauntlet-core/tests/common/mod.rs"
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
  - "crates/xgauntlet-core/tests/checkpoint_verify_pipeline_hygiene_test.rs"
  - "crates/xgauntlet-core/tests/gauntlet_execution_test.rs"
  - "crates/xgauntlet-core/tests/gauntlet_runner_test.rs"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
  - "crates/xgauntlet-core/tests/checkpoint_verify_pipeline_hygiene_test.rs"
  - "crates/xgauntlet-core/tests/gauntlet_execution_test.rs"
  - "crates/xgauntlet-core/tests/gauntlet_runner_test.rs"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
---

# Task 126: Cross-Platform Test Probe & CRLF Parity

**Status**: `DONE`
**Intent**: `🔄 REFACTOR`
**Oprettet**: `2026-12-22`

## 🎯 Formål
Eliminere tilbagevendende Windows-kun CI-fejl forårsaget af ueksekverede `if cfg!(windows) { cmd /C ... }`-grene i integrationstests samt uensartet `core.autocrlf`-håndtering ved at indføre én fælles cross-platform Node.js test-probe (`crates/xgauntlet-core/tests/fixtures/test_probe.mjs`) og delt test-helper (`crates/xgauntlet-core/tests/common/mod.rs`).

## 📋 Acceptance Criteria
- [x] **AC1 — RED mekanisk `cmd /C`-forbud & `core.autocrlf`-paritetstest:** `cross_platform_ci_parity_test.rs` afviser enhver `cmd /C`-invokation i integrationstests (`test_no_windows_cmd_c_shell_commands_in_integration_tests`) og verificerer `common/mod.rs` samt `core.autocrlf=true`-resiliens (`test_windows_autocrlf_parity_and_shared_git_init_helper`).
- [x] **AC2 — Fælles probe & delt helper:** `crates/xgauntlet-core/tests/fixtures/test_probe.mjs` (zero dependencies) og `crates/xgauntlet-core/tests/common/mod.rs` (`test_probe_path`, `probe_cmd`, `probe_cmd_toml`, `init_git_repo` med `core.autocrlf=false`, `git_commit_all`) er oprettet og verificeret.
- [x] **AC3 — Migrering af alle 6 integrationstestfiler:** Alle 18 `if cfg!(windows)` / `cmd /C` lag-kommandoer i `cli_args_test.rs`, `bounded_evidence_report_test.rs`, `checkpoint_verify_pipeline_hygiene_test.rs`, `gauntlet_execution_test.rs`, `gauntlet_runner_test.rs` og `rust_build_and_verification_dx_test.rs` er migreret til `test_probe.mjs`.
- [x] **AC4 — Kodestandard & fuld verifikation:** `CODING_STANDARDS.md` dokumenterer invarianten om cross-platform test-probe, og `xgauntlet verify --task 126` består alle obligatoriske lag.

## 🚫 Must NOT
- Må **IKKE** foretage `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).
- Må **IKKE** ændre `.xgauntlet/active_task` (human-only, ADR 0014).
- Må **IKKE** introducere eksterne npm-afhængigheder i `test_probe.mjs`.

## 📝 Revisions
- 2026-12-22: Oprettet opgavepakke for Task 126 (Cross-Platform Test Probe & CRLF Parity).
- 2026-12-22: Tilføjet mekanisk `cmd /C`-forbud og `core.autocrlf=true` paritetstest (`RED` `bcddb74`), oprettet `test_probe.mjs` og `common/mod.rs`, migreret alle 6 integrationstestfiler og opdateret `CODING_STANDARDS.md` (`GREEN` `d780cf6`). Afkrydset AC1–AC4 før fuld `verify`.

## 🧪 Verifikation
- `cargo test -p xgauntlet-core --test cross_platform_ci_parity_test`
- `cargo test -p xgauntlet-cli --test cli_args_test`
- `cargo test -p xgauntlet-core --test bounded_evidence_report_test`
- `cargo test -p xgauntlet-core --test checkpoint_verify_pipeline_hygiene_test`
- `cargo test -p xgauntlet-core --test gauntlet_execution_test`
- `cargo test -p xgauntlet-core --test gauntlet_runner_test`
- `cargo test -p xgauntlet-core --test rust_build_and_verification_dx_test`
- `cargo run -p xgauntlet-cli -- verify --task 126`
