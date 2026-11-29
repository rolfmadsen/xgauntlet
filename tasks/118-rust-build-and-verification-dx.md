---
type: Task Package
title: "Task 118: Rust Build- og Verifikations-DX: Digest-reuse ved DONE, Single-Binary Scoped Tests & build.rs-guard"
description: "Eliminere unødvendige fulde Cargo-genkompileringer, dobbelte verify-kørsler og uklare 120s-timeout-loops i store Rust-repositories uden at svække xGauntlets manifest-integritet eller Zero-Daemon-invariant."
status: active
intent: enhancement
feature: checkpoint
spec_ref: "specs/checkpoint.md"
generated: { by: process:antigravity-task-init, at: "2026-11-29T15:46:00Z" }
tags: [rust, dx, checkpoint, verify, manifest-reuse, scoped-tests, build-rs, timeouts, okf]
scope:
  - "tasks/118-rust-build-and-verification-dx.md"
  - "crates/xgauntlet-core/src/features/checkpoint/**"
  - "crates/xgauntlet-core/src/features/gauntlet/**"
  - "crates/xgauntlet-core/src/features/diagnostics/**"
  - "crates/xgauntlet-core/src/features/architecture/**"
  - "crates/xgauntlet-core/src/features/evidence/**"
  - "crates/xgauntlet-cli/src/**"
  - "specs/checkpoint.md"
  - "specs/gauntlet.md"
  - "specs/architecture.md"
  - "CONTEXT.md"
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
  - "crates/xgauntlet-core/tests/fast_track_and_scoped_checkpoint_test.rs"
  - "crates/xgauntlet-core/tests/cross_platform_ci_parity_test.rs"
  - "crates/xgauntlet-cli/tests/cli_args_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs"
---

# Task 118: Rust Build- og Verifikations-DX: Digest-reuse ved DONE, Single-Binary Scoped Tests & build.rs-guard

**Status**: `ACTIVE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-11-29`

## 🎯 Formål
Eliminere unødvendige fulde Cargo-genkompileringer, gentagne verifikationsrunder og uklare 120s-timeout-loops i store Rust-repositories uden at reducere formålet med xGauntlet (observeret i Kant under Task 174, hvor `GREEN -> DONE` tog 10–19 min. pga. dobbelt fuld `verify`, 75 separate ~500 MB testbinærer og `build.rs` uden `rerun-if-changed`).

Konkrete kodebase-observationer i xGauntlet:
1. **Dobbelt fuld `verify` ved `checkpoint --phase done` (`checkpoint/preflight.rs`):** `CheckpointPhase::Done` kalder altid `execute_gauntlet_pipeline` fra bunden, selv når en frisk `PASSED` `verification-report.json` allerede matcher nuværende `source_manifest_digest_post`, `config_digest`, `policy_digest`, `task_digest` og fuld-lags `check_definitions_digest`.
2. **Ufuldstændig single-binary test-harness discovery (`checkpoint/preflight.rs`):** `resolve_scoped_test_command` understøtter delvist `tests/<harness>.rs`, men genkender ikke `tests/<harness>/main.rs`, udelader `<modul>::`-stifilter (sender kun filstammen uden `::`), og tjekker harness-filer før eksplicitte `[[test]]`-targets i `Cargo.toml`.
3. **Manglende `build.rs`-guard og uhåndterede arkitekturnoticer (`architecture/checker.rs` & `xgauntlet-cli/src/main.rs`):** `ArchitectureReport` har allerede et `notices`-felt, som ikke renderes i `render_check_architecture_summary`, og der findes ingen detektor for `build.rs` uden `cargo:rerun-if-changed` (hvor xGauntlets egne skrivninger til `evidence.md`, `verification-report.json` og `tasks/*.md` trigger fuld Cargo-genkompilering).
4. **Manglende compile-timeout vs. test-timeout diagnose (`gauntlet/runner.rs` & `diagnostics/parser.rs`):** Når et lag rammer `timeout_seconds` (`exit 124` / `TimedOut`), falder `DiagnosticParser::extract_findings` tilbage til en generisk 3-linjers hovedtekst uden at skelne aktiv kompilering/linking/fil-lås (`Compiling ...`, `Checking ...`, `Linking ...`, `Blocking waiting for file lock`) fra hængende tests (`running N test`).

## 📋 Acceptance Criteria
- [ ] **AC1 (Manifest-digest-reuse i `checkpoint --phase done` & default `save_evidence`)**: Når `verification-report.json` allerede har verdict `PASSED` eller `PARTIAL` (samtlige obligatoriske lag bestået, nul `unresolved_criteria` og `source_manifest_digest_pre == source_manifest_digest_post`) for den aktive opgave, og streng `verify_workspace_state_match` (`source_manifest_digest_post`, `config_digest`, `policy_digest`, `task_digest` — uden sær-undtagelse for task-filændringer) samt fuld-lags `check_definitions_digest` matcher nuværende working tree og `gauntlet.toml`, genbruger `checkpoint --phase done` det gyldige verifikationsresultat i stedet for at genkøre hele `verify`-pipelinen fra bunden — med `--force-verify` på `checkpoint` til tvungen fuld genkørsel. Desuden respekterer en fuld `xgauntlet verify` (uden `--layer`) `save_evidence = true` fra `gauntlet.toml` som default (med `--no-save` for read-only kørsler og fortsat bagudkompatibilitet for `--save`).
- [ ] **AC2 (Rust single-binary harness i scoped-test-discovery)**: Når en Rust-opgaves `test_refs` peger på `tests/features/<modul>.rs` (eller dybere submoduler), og filen er inkluderet som modul under `tests/features.rs` eller `tests/features/main.rs` (uden separat `[[test]]`-target i `Cargo.toml`), kører xGauntlets scoped test runner (`RED`/`GREEN`/`REFACTOR`) automatisk `cargo test --test features <modul>::`, mens eksplicitte `[[test]]`-targets i `Cargo.toml` prioriteres og fortsat understøttes 100% bagudkompatibelt.
- [ ] **AC3 (Proaktiv `build.rs`-guard for Rust-projekter)**: `xgauntlet check-architecture` (inkl. synlig gengivelse af `notices` i CLI og JSON) samt tidlig `stderr`-advarsel i `verify`-preflight detekterer og advarer tydeligt som en ikke-blokerende advarsel, hvis et Rust-projekt (root eller workspace-crates) har en `build.rs` uden nogen `cargo:rerun-if-changed` / `cargo::rerun-if-changed`-instruktion, med konkret afhjælpning så xGauntlets skrivning til `evidence.md`, `verification-report.json` og `tasks/*.md` ikke udløser fuld Cargo-genkompilering efter hvert checkpoint.
- [ ] **AC4 (Compile-timeout vs. test-timeout diagnose i `verify`)**: Når et lag rammer `timeout_seconds` (`exit 124` / `TimedOut`), mens output viser aktiv kompilering/linking/fil-lås (f.eks. `Compiling ...`, `Checking ...`, `Building ...`, `Linking ...`, `Blocking waiting for file lock`), skelner fejlrapporten tydeligt mellem compile-timeout og hængende tests og foreslår konkret afhjælpning (timeout-justering / precompile / single-binary test harness / `build.rs`-tjek).
- [ ] **AC5 (Verifikation & Spec-paritet)**: Dedikerede accepttests i `crates/xgauntlet-core/tests/rust_build_and_verification_dx_test.rs` samt opdaterede feature-specs (`specs/checkpoint.md`, `specs/gauntlet.md`, `specs/architecture.md`) består `xgauntlet check-spec --context`, `xgauntlet check-architecture` og `cargo test --workspace`.

## ✅ Afklarede Designbeslutninger
- **1A — Fuld `verify` gemmer automatisk ved `save_evidence = true`:** Fuld `xgauntlet verify` (uden `--layer`) respekterer `save_evidence = true` i `gauntlet.toml` som default (med `--no-save` til dry-runs og bevaret `--save`-flag), så AC1-reuse slår igennem uden at glemme `--save`.
- **2A — Streng `task_digest`-match mellem `verify` og `checkpoint --phase done`:** Ingen sær-undtagelse for manuelle ændringer i `tasks/<id>.md` efter `verify` (standardflowet afkrydser `- [x]` før `verify`, og `mark_task_done` sker efter preflight).
- **3A — Genbrug af både `PASSED` og `PARTIAL`:** `checkpoint --phase done` må genbruge både `PASSED` og `PARTIAL` (når alle obligatoriske lag bestod), men afviser altid `FAILED`, `INCOMPLETE` og partielle `--layer`-kørsler.
- **4A — Ikke-blokerende `build.rs`-advarsel:** `build.rs`-guarden rapporteres som ikke-blokerende `notice` i `check-architecture` (synligt i CLI + JSON) og tidlig `stderr`-advarsel i `verify`, så eksisterende Rust-repos ikke blokeres ved opgradering.
- **5A — Samlet opgave:** AC1–AC4 leveres samlet i Task 118.

## 🚫 Must NOT
- Må IKKE svække integriteten af `Source Manifest Digest` eller tillade `checkpoint --phase done` at genbruge et stale, `FAILED`/`INCOMPLETE`, selv-muteret, partielt (`--layer`-kørt) eller uoverensstemmende `verification-report.json` ved ændringer i kode, tests, config eller task-kriterier.
- Må IKKE bryde bagudkompatibilitet for Rust-projekter, der stadig bruger individuelle `[[test]]`-targets i `Cargo.toml` eller hybride layouts.
- Må IKKE indføre baggrundsdaemons eller bryde Zero-Daemon-invarianten.
- Må IKKE svække `RED`-first test provenance (`has_task_red_commit`) eller Self-Mutation Invariant (`source_manifest_digest_pre == source_manifest_digest_post`).

## 📝 Revisions
- 2026-11-29: Oprettet som `DRAFT`-opgavepakke på baggrund af erfaringer fra Kant Task 174 og kodegennemgang af `checkpoint/preflight.rs`, `evidence/manifest.rs`, `gauntlet/runner.rs`, `diagnostics/parser.rs` og `architecture/checker.rs`.
- 2026-11-29: Alle 5 designbeslutninger (`1A–5A`) godkendt og låst i AC1, AC3 og `## ✅ Afklarede Designbeslutninger`; opgavepakke klar til aktivering (`active`) og TDD-eksekvering.
- 2026-11-29: Aktiveret til `ACTIVE` med opdateret test-scope til `SPEC` checkpoint.

## 🧪 Verifikation
- `xgauntlet check-spec -t 118`
- `cargo test -p xgauntlet-core --test rust_build_and_verification_dx_test`
- `cargo run -p xgauntlet-cli -- verify --task 118`
