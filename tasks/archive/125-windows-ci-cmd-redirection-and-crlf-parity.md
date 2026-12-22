---
type: Task Package
title: "Task 125: Fix Windows CI cmd /C Quoted Redirection & CRLF Parity"
description: "Erstat embedded-quote cmd /C omdirigering i cli_args_test.rs og checkpoint_verify_pipeline_hygiene_test.rs med sidecar .cmd-scripts, udvid cross_platform_ci_parity_test.rs til at fange alle embedded-quote cmd /C kald, og sæt core.autocrlf=false i bounded_evidence_report_test.rs."
status: done
intent: bug
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T10:45:00Z" }
tags: [bugfix, windows, ci, cmd, crlf, parity]
scope:
  - "tasks/125-windows-ci-cmd-redirection-and-crlf-parity.md"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
  - "crates/xgauntlet-core/tests/checkpoint_verify_pipeline_hygiene_test.rs"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
  - "crates/xgauntlet-core/tests/checkpoint_verify_pipeline_hygiene_test.rs"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
---

# Task 125: Fix Windows CI cmd /C Quoted Redirection & CRLF Parity

**Status**: `DONE`
**Intent**: `🐛 BUG FIX`
**Oprettet**: `2026-12-22`

## 🎯 Formål
Rette Windows CI-fejlen i `cli_args_test.rs` efter Task 123, hvor `cmd /C` med indlejrede anførselstegn (`\"`) fejler under Rusts Windows `Command::args`-escaping (`The filename, directory name, or volume label syntax is incorrect.`), samt lukke to proaktive Windows paritetshuller: samme mønster i `checkpoint_verify_pipeline_hygiene_test.rs`, og `core.autocrlf=true` CRLF-omdannelse i `bounded_evidence_report_test.rs`.

## 📋 Acceptance Criteria
- [x] **AC1 — RED regressions-audit:** `cross_platform_ci_parity_test.rs` udvides til at fange enhver embedded-quote `cmd /C`-invokation i testfiler (ikke kun `echo x>>"`), og fejler lokalt på både `cli_args_test.rs:677` og `checkpoint_verify_pipeline_hygiene_test.rs:278`.
- [x] **AC2 — Sidecar `.cmd` scripts i Windows testgrene:** `cli_args_test.rs` (`probe.cmd` med ledende omdirigering og `echo.%XGAUNTLET_VERIFY_ACTIVE%`) og `checkpoint_verify_pipeline_hygiene_test.rs` (`touch.cmd`) kalder sidecar-scripts via `['cmd', '/C', 'call', '<script>']`.
- [x] **AC3 — CRLF-paritet for Task 124 inverse preflight:** `bounded_evidence_report_test.rs` sætter `git config core.autocrlf false` i `init_git_repo`, så SHA-256 digest af `fail_script.txt` forbliver identisk på Windows CI.

## 🚫 Must NOT
- Må **IKKE** foretage `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).
- Må **IKKE** ændre `.xgauntlet/active_task` (human-only, ADR 0014).

## 📝 Revisions
- 2026-12-22: Oprettet opgavepakke for Windows CI `cmd /C` quoted redirection & CRLF parity fix.
- 2026-12-22: Udvidet `cross_platform_ci_parity_test.rs` (`RED` `f909458`), erstattet embedded-quote `cmd /C` med sidecar `.cmd`-scripts i `cli_args_test.rs` og `checkpoint_verify_pipeline_hygiene_test.rs`, sat `core.autocrlf=false` i `bounded_evidence_report_test.rs` (`GREEN` `004cf91`), og afkrydset AC1–AC3 før fuld `verify`.

## 🧪 Verifikation
- `cargo test -p xgauntlet-core --test cross_platform_ci_parity_test`
- `cargo test -p xgauntlet-cli --test cli_args_test`
- `cargo test -p xgauntlet-core --test checkpoint_verify_pipeline_hygiene_test`
- `cargo test -p xgauntlet-core --test bounded_evidence_report_test`
- `cargo run -p xgauntlet-cli -- verify --task 125`
