---
type: Task Package
title: "Task 133: SHA-256 Hex Encoding Compatibility for sha2 0.11"
description: "Migrér alle 10 sha2 LowerHex-formateringer i xgauntlet-core til eksisterende manifest::hex::encode (og AsRef<[u8]>-baseret hex i integrationstesten), så kodebasen kompilerer rent med både sha2 0.10 og 0.11 (PR #28)."
status: active
intent: refactor
feature: gauntlet
spec_ref: "specs/gauntlet.md"
generated: { by: process:antigravity-task-init, at: "2026-12-23T12:30:00Z" }
tags: [sha2, digest, hex, dependencies, compatibility, refactor]
scope:
  - "tasks/133-sha2-hex-encoding-compatibility.md"
  - "specs/gauntlet.md"
  - "crates/xgauntlet-core/src/features/evidence/mod.rs"
  - "crates/xgauntlet-core/src/features/evidence/attestation.rs"
  - "crates/xgauntlet-core/src/features/gauntlet/pipeline.rs"
  - "crates/xgauntlet-core/src/features/adapters/antigravity/telemetry.rs"
  - "crates/xgauntlet-core/src/features/checkpoint/provenance.rs"
  - "crates/xgauntlet-core/src/features/checkpoint/provenance_summary.rs"
  - "crates/xgauntlet-core/src/features/telemetry/session.rs"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
  - "crates/xgauntlet-core/tests/sha2_hex_encoding_compat_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/sha2_hex_encoding_compat_test.rs"
  - "crates/xgauntlet-core/tests/bounded_evidence_report_test.rs"
---

# Task 133: SHA-256 Hex Encoding Compatibility for sha2 0.11

**Status**: `ACTIVE`
**Intent**: `🔄 REFACTOR`
**Oprettet**: `2026-12-23`

## 🎯 Formål
Migrér alle 10 `format!("{:x}", ...)`-kald på `sha2::Sha256`-digests/finalizers i `xgauntlet-core` (9 i `src/` og 1 i `tests/bounded_evidence_report_test.rs`) til at genbruge den eksisterende `crate::features::evidence::manifest::hex::encode`-hjælper (og `AsRef::<[u8]>` byte-slice formatering i integrationstesten). Dermed bevares identisk 64-tegns lowercase hex-output uden nye afhængigheder og uden ændringer i `Cargo.toml`/`Cargo.lock`, så Dependabot PR #28 (`sha2 0.11`) kan rebaseres og blive grøn.

## 📋 Acceptance Criteria
- [ ] **AC1 (Zero LowerHex på sha2-digests)**: Ingen `.rs`-filer under `crates/xgauntlet-core/src` eller `crates/xgauntlet-core/tests` anvender `"{:x}"`/`"{:X}"` direkte på `Sha256::digest(...)` eller `.finalize()`; de 9 kildefil-steder genbruger `crate::features::evidence::hex::encode` (re-eksporteret `pub(crate)` fra `manifest::hex`), og `crates/xgauntlet-core/tests/bounded_evidence_report_test.rs` formatterer via `AsRef::<[u8]>::as_ref(&Sha256::digest(...))`.
- [ ] **AC2 (Deterministisk SHA-256 hex-paritet)**: Migrerede funktioner (`compute_file_raw_hash`, `compute_check_definitions_digest`, `compact_provenance_entry`, `verify_attestation_file`) producerer fortsat nøjagtige 64-tegns lowercase hex-digests for kendte SHA-256 testvektorer uden nye Cargo-afhængigheder og uden ændringer i `Cargo.toml`/`Cargo.lock`.

## 🚫 Must NOT
- Må IKKE tilføje nye eksterne crates (`hex`, `base16ct` m.fl.) eller ændre `Cargo.toml` / `Cargo.lock` i denne opgave (bevar ren rebase-sti for PR #28).
- Må IKKE ændre det offentlige API-overfladeareal i `xgauntlet-core` (`hex` forbliver `pub(crate)`).
- Må IKKE bryde arkitekturgrænser (`max_file_lines <= 800`, `max_production_sloc <= 400`, `max_internal_imports <= 10`).
- Må IKKE udføre `git push`, `git reset --hard` eller `git clean -f` (ADR 0003).

## 📝 Revisions
- 2026-12-23: Oprettet og aktiveret opgavepakke.

## 🧪 Verifikation
- `cargo run -p xgauntlet-cli -- check-spec -t 133`
- `cargo test -p xgauntlet-core --test sha2_hex_encoding_compat_test --test bounded_evidence_report_test`
- `cargo run -p xgauntlet-cli -- verify --task 133`
